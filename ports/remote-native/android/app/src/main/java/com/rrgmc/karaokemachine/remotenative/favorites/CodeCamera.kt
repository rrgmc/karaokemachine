package com.rrgmc.karaokemachine.remotenative.favorites

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.util.Size
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.camera.compose.CameraXViewfinder
import androidx.camera.core.CameraSelector
import androidx.camera.core.CameraState
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.SurfaceRequest
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.lifecycle.awaitInstance
import androidx.camera.viewfinder.core.ImplementationMode
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.asFlow
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.LoadingState
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.theme.palette
import java.util.concurrent.Executors
import kotlin.coroutines.cancellation.CancellationException

/** What the camera that reads a folder's code does now. */
enum class CameraPhase {
    Starting,
    Running,

    /** The person did not allow it. */
    Refused,

    /** The device has none. */
    Missing,
    Failed,
}

/** A camera on the screen: what it does, and what it sees. */
class CameraFeed(val phase: CameraPhase, val picture: @Composable (Modifier) -> Unit = {})

/** Says what each code in front of it holds. The same code again is not said twice. */
typealias CodeCamera = @Composable (found: (String) -> Unit) -> CameraFeed

val DeviceCamera: CodeCamera = { found -> deviceCamera(found) }

/** The camera that a folder's code is read with. A debug build may put something else in its place. */
val LocalCodeCamera = staticCompositionLocalOf { DeviceCamera }

/**
 * The device's own camera. **It is on only while this is on the screen**, and it keeps no picture. The
 * person is asked the first time. A change in the system's settings counts when the app comes back.
 */
@Composable
private fun deviceCamera(found: (String) -> Unit): CameraFeed {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val say by rememberUpdatedState(found)
    val lens = remember { CameraLens(context.applicationContext) }
    // Android turns the screen while its question is on it, and the question is then still open.
    var hasAsked by rememberSaveable { mutableStateOf(false) }
    var answer by rememberSaveable { mutableStateOf<Boolean?>(null) }
    val question = rememberLauncherForActivityResult(RequestPermission()) { answer = it }
    LaunchedEffect(owner, lens, answer) {
        if (!context.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) {
            lens.phase = CameraPhase.Missing
            return@LaunchedEffect
        }
        owner.repeatOnLifecycle(Lifecycle.State.STARTED) {
            if (context.checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
                lens.run(owner) { say(it) }
            } else if (!hasAsked) {
                hasAsked = true
                question.launch(Manifest.permission.CAMERA)
            } else if (answer == false) {
                lens.phase = CameraPhase.Refused
            }
        }
    }
    return CameraFeed(lens.phase) { modifier ->
        lens.request?.let {
            // Drawn with the rest of the page, so that its corners are round and it moves with it.
            CameraXViewfinder(
                it, modifier, ImplementationMode.EMBEDDED, contentScale = ContentScale.Crop,
            )
        }
    }
}

/** The capture itself. */
@Stable
private class CameraLens(private val context: Context) {
    var phase by mutableStateOf(CameraPhase.Starting)

    /** Where the next pictures go. */
    var request by mutableStateOf<SurfaceRequest?>(null)
        private set

    /** Reads codes until it is cancelled, and then turns the camera off. */
    suspend fun run(owner: LifecycleOwner, found: (String) -> Unit) {
        phase = CameraPhase.Starting
        val provider = try {
            ProcessCameraProvider.awaitInstance(context)
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (_: Exception) {
            phase = CameraPhase.Failed
            return
        }
        // The one at the back, or the only one.
        val selector = CameraSelector.DEFAULT_BACK_CAMERA.takeIf(provider::hasCamera)
            ?: provider.availableCameraInfos.firstOrNull()?.cameraSelector
        if (selector == null) {
            phase = CameraPhase.Missing
            return
        }
        val preview = Preview.Builder().build().apply { setSurfaceProvider { request = it } }
        val analysis = ImageAnalysis.Builder().setResolutionSelector(sharpEnough).build()
        val worker = Executors.newSingleThreadExecutor()
        val main = ContextCompat.getMainExecutor(context)
        analysis.setAnalyzer(worker, CodeAnalyzer { text -> main.execute { found(text) } })
        try {
            val camera = provider.bindToLifecycle(owner, selector, preview, analysis)
            camera.cameraInfo.cameraState.asFlow().collect { state ->
                phase = when {
                    state.error?.type == CameraState.ErrorType.CRITICAL -> CameraPhase.Failed
                    state.type == CameraState.Type.OPEN -> CameraPhase.Running
                    else -> phase
                }
            }
        } catch (_: IllegalArgumentException) {
            // A camera that cannot give both pictures at once.
            phase = CameraPhase.Failed
        } finally {
            provider.unbind(preview, analysis)
            analysis.clearAnalyzer()
            worker.shutdown()
            request = null
        }
    }

    private companion object {
        /** A full folder's code has 177 squares on a side. */
        val sharpEnough: ResolutionSelector = ResolutionSelector.Builder()
            .setResolutionStrategy(
                ResolutionStrategy(Size(1920, 1080), ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER),
            )
            .build()
    }
}

/** Looks for a code in each picture, on a thread of its own. A picture that comes meanwhile is dropped. */
private class CodeAnalyzer(private val found: (String) -> Unit) : ImageAnalysis.Analyzer {
    private var last = ""

    override fun analyze(image: ImageProxy) = image.use {
        // The first plane is the brightness, and a code needs no color.
        val plane = it.planes[0]
        val brightness = ByteArray(plane.buffer.remaining()).also(plane.buffer::get)
        val text = CodeReader.read(brightness, plane.rowStride, it.width, it.height)
        // The camera sees the same code many times a second.
        if (text != null && text != last) {
            last = text
            found(text)
        }
    }
}

class CameraLabels(
    val starting: String,
    val refused: String,
    val missing: String,
    val failed: String,
    val openSettings: String,
)

/** The camera's picture, at most as high as [height], or why there is none. */
@Composable
fun CameraPanel(feed: CameraFeed, labels: CameraLabels, openSettings: () -> Unit, height: Dp = 420.dp) {
    when (feed.phase) {
        CameraPhase.Starting, CameraPhase.Running -> Box(Modifier.fillMaxWidth(), Alignment.Center) {
            Box(
                Modifier
                    .widthIn(max = height.coerceAtMost(420.dp))
                    .aspectRatio(1f)
                    .clip(MaterialTheme.shapes.large)
                    .background(Color.Black),
            ) {
                // There from the start: a camera counts as open only once its picture has a place to go.
                feed.picture(Modifier.matchParentSize().clearAndSetSemantics {})
                if (feed.phase == CameraPhase.Starting) {
                    Box(Modifier.matchParentSize().background(palette.surface), Alignment.Center) {
                        LoadingState(labels.starting)
                    }
                }
            }
        }
        CameraPhase.Refused ->
            EmptyState(R.drawable.icon_close, labels.refused, offer = Offer(labels.openSettings, openSettings))
        CameraPhase.Missing -> EmptyState(R.drawable.icon_close, labels.missing)
        CameraPhase.Failed -> EmptyState(R.drawable.icon_close, labels.failed)
    }
}
