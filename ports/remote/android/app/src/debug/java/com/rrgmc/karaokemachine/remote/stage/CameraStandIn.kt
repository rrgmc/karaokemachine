package com.rrgmc.karaokemachine.remotenative.stage

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.asImageBitmap
import com.google.zxing.RGBLuminanceSource
import com.rrgmc.karaokemachine.remotenative.favorites.CameraFeed
import com.rrgmc.karaokemachine.remotenative.favorites.CameraPhase
import com.rrgmc.karaokemachine.remotenative.favorites.CodeCamera
import com.rrgmc.karaokemachine.remotenative.favorites.CodeReader
import java.io.File
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.delay

/**
 * Stands in for a camera, which an emulator cannot hold in front of a code. [asked] is a [CameraPhase],
 * such as `Refused`, or a file with a picture of a code, which is then read.
 */
fun cameraStandIn(asked: String): CodeCamera {
    CameraPhase.entries.find { it.name.equals(asked, ignoreCase = true) }?.let { phase -> return { CameraFeed(phase) } }
    return { found ->
        val picture = remember { BitmapFactory.decodeFile(File(asked).path) }
        LaunchedEffect(picture) {
            // Long enough to see the picture.
            delay(2.seconds)
            picture?.readCode()?.let(found)
        }
        CameraFeed(if (picture == null) CameraPhase.Failed else CameraPhase.Running) { modifier ->
            picture?.let { Image(it.asImageBitmap(), contentDescription = null, modifier) }
        }
    }
}

/** What a picture of a code holds. */
fun Bitmap.readCode(): String? {
    val dots = IntArray(width * height)
    getPixels(dots, 0, width, 0, 0, width, height)
    return CodeReader.read(RGBLuminanceSource(width, height, dots))
}
