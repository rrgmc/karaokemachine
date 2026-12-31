package com.rrgmc.karaokemachine.remotenative.gallery

import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.graphics.rememberGraphicsLayer
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** The looks of a picture, named as in the Apple project. */
private enum class Look(val dark: Boolean, val fontScale: Float) {
    Light(false, 1f),
    Dark(true, 1f),
    Largest(false, 2f),
}

/**
 * Saves a picture of each gallery page in each look, one after the other. Each picture is as tall as
 * its page, so nothing has to be scrolled to be seen.
 *
 * They go to `files/pictures`, with a file `done` at the end.
 * `tools/port/remote-native/android/gallery.sh` starts this and fetches them.
 */
@Composable
internal fun GalleryPictures(onDone: () -> Unit) {
    val shots = remember { GalleryPage.entries.flatMap { page -> Look.entries.map { page to it } } }
    val context = LocalContext.current
    val folder = remember { File(context.filesDir, "pictures").apply { deleteRecursively(); mkdirs() } }
    var index by remember { mutableIntStateOf(0) }

    val (page, look) = shots.getOrNull(index) ?: run {
        LaunchedEffect(Unit) {
            File(folder, "done").createNewFile()
            onDone()
        }
        return
    }
    key(index) {
        val name = "${page.name.lowercase()}-${look.name.lowercase()}.png"
        Shot(page, look, onDrawn = { picture ->
            withContext(Dispatchers.IO) {
                File(folder, name).outputStream().use { picture.compress(Bitmap.CompressFormat.PNG, 100, it) }
            }
            index += 1
        })
    }
}

@Composable
private fun Shot(page: GalleryPage, look: Look, onDrawn: suspend (Bitmap) -> Unit) {
    // Through a context, because Android enlarges a large text by less than a small one.
    val context = LocalContext.current
    val device = LocalConfiguration.current
    val configuration = remember(look, device) {
        Configuration(device).apply { fontScale = look.fontScale }
    }
    val density = remember(configuration) { Density(context.createConfigurationContext(configuration)) }
    CompositionLocalProvider(LocalDensity provides density, LocalConfiguration provides configuration) {
        RemoteTheme(dark = look.dark) {
            val layer = rememberGraphicsLayer()
            Box(
                Modifier
                    .fillMaxWidth()
                    .wrapContentHeight(Alignment.Top, unbounded = true)
                    .consumeWindowInsets(WindowInsets.safeDrawing)
                    .drawWithContent {
                        layer.record { this@drawWithContent.drawContent() }
                        drawLayer(layer)
                    },
            ) {
                page.Samples(Modifier.fillMaxWidth())
            }
            LaunchedEffect(Unit) {
                // A ripple, a snackbar and a progress bar settle after their first frame.
                delay(700)
                onDrawn(layer.toImageBitmap().asAndroidBitmap())
            }
        }
    }
}
