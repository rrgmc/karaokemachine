package com.rrgmc.karaokemachine.remotenative.gallery

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.tryPerformAccessibilityChecks
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.Parameterized

/**
 * Android's own accessibility checks over every page of the gallery: contrast, labels and touch
 * targets. The part of a page below the screen is not drawn, so the last test asks each control itself.
 */
@RunWith(Parameterized::class)
class GalleryAccessibilityTest(private val page: String, private val dark: Boolean, private val fontScale: Float) {
    @get:Rule
    val compose = createComposeRule()

    private fun show() {
        compose.setContent {
            CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale)) {
                RemoteTheme(dark) {
                    GalleryPage.valueOf(page).Samples(
                        Modifier.fillMaxWidth().verticalScroll(rememberScrollState()),
                    )
                }
            }
        }
    }

    @Test
    fun passesAndroidsChecks() {
        compose.enableAccessibilityChecks()
        show()
        compose.onRoot().tryPerformAccessibilityChecks()
        eachControl { compose.onRoot().tryPerformAccessibilityChecks() }
    }

    /** One after the other on the screen: what is outside it has no size, and Android skips it. */
    private fun eachControl(check: (SemanticsNode) -> Unit) {
        val controls = compose.onAllNodes(hasClickAction())
        repeat(controls.fetchSemanticsNodes().size) { index ->
            controls[index].performScrollTo()
            check(controls[index].fetchSemanticsNode())
        }
    }

    @Test
    fun everyControlIsLargeEnoughAndHasWords() {
        show()
        val faults = mutableListOf<String>()
        eachControl { node ->
            val size = with(compose.density) { node.touchBoundsInRoot.size.toDpSize() }
            when {
                size.width < 47.9.dp || size.height < 47.9.dp -> faults += "${node.words}: $size"
                node.words.isEmpty() -> faults += "no words at ${node.boundsInRoot}"
            }
        }
        assertEquals(emptyList<String>(), faults)
    }

    private val SemanticsNode.words: String
        get() = config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty() +
            config.getOrNull(SemanticsProperties.Text)?.joinToString { it.text }.orEmpty()

    companion object {
        @JvmStatic
        @Parameterized.Parameters(name = "{0} dark={1} text={2}")
        fun looks() = GalleryPage.entries.filterNot { it == GalleryPage.Screen }.flatMap { page ->
            listOf(
                arrayOf<Any>(page.name, false, 1f),
                arrayOf<Any>(page.name, true, 1f),
                arrayOf<Any>(page.name, false, 2f),
            )
        }
    }
}
