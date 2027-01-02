package com.rrgmc.karaokemachine.remotenative.favorites

import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.LuminanceSource
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader

/** Finds a QR code in a picture. It knows no other kind of code. */
object CodeReader {
    private val hints = mapOf(DecodeHintType.TRY_HARDER to true)

    /** The brightness of a camera's picture, one byte for each dot, [stride] bytes from line to line. */
    fun read(brightness: ByteArray, stride: Int, width: Int, height: Int): String? =
        read(PlanarYUVLuminanceSource(brightness, stride, height, 0, 0, width, height, false))

    fun read(picture: LuminanceSource): String? = try {
        QRCodeReader().decode(BinaryBitmap(HybridBinarizer(picture)), hints).text
    } catch (_: ReaderException) {
        // Most pictures hold none.
        null
    }
}
