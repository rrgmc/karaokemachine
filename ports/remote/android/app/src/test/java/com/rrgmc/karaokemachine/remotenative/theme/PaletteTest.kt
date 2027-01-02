package com.rrgmc.karaokemachine.remotenative.theme

import androidx.compose.ui.graphics.toArgb
import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Test

class PaletteTest {
    /** Android draws the first ground from a resource, and Compose every later one from the palette. */
    @Test
    fun `the first frame has the color of the screen`() {
        for ((folder, palette) in listOf("values" to LightPalette, "values-night" to DarkPalette)) {
            val screen = "#%08X".format(palette.screen.toArgb())
            assertTrue(folder, """<color name="screen">$screen</color>""" in File("src/main/res/$folder/colors.xml").readText())
        }
    }
}
