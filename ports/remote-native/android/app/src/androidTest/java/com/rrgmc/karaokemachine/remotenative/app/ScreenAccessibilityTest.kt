package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.test.tryPerformAccessibilityChecks
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.toSize
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.License
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.enableAndroidsChecks
import com.rrgmc.karaokemachine.remotenative.host.HostModel
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Stage
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.Parameterized

/**
 * Android's own accessibility checks over every screen of a host's phone, from the top to the end. A phone
 * has the tabs and a tablet has the sidebar and the player bar, so it is run on both.
 */
@RunWith(Parameterized::class)
class ScreenAccessibilityTest(
    private val screen: Screen,
    private val dark: Boolean,
    private val fontScale: Float,
    private val language: String,
) {
    enum class Screen(val open: (RemoteStore) -> Unit) {
        Songs({ it.show(BrowseMode.SONGS) }),
        SongsWithEveryButton({
            it.showExtras(true)
            it.show(BrowseMode.SONGS)
        }),
        Now({ it.show(AppTab.Now) }),
        Queue({ it.show(AppTab.Queue) }),
        Host({ it.hosting.part = HostModel.Part.Queue }),
        Singers({ it.hosting.part = HostModel.Part.Singers }),
        Setup({ it.show(AppTab.Setup) }),
        Licenses({
            it.show(AppTab.Setup)
            it.licenses.open()
        }),
        License({
            it.show(AppTab.Setup)
            it.licenses.open(License("JNA", null, "A text.\n\nAnother paragraph of it."))
        }),
    }

    @get:Rule val compose = createComposeRule()

    private fun show() {
        val words = Words.forLanguages(listOf(language))
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(words) }
        compose.setContent {
            LaunchedEffect(Unit) { Stage.Evening.open(store, FakeSession(words)) }
            CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale)) {
                RemoteTheme(dark) { Surface(Modifier.fillMaxSize()) { RootView(store) } }
            }
        }
        compose.waitUntil("the evening is there", 10_000) { store.host != null && store.tab == AppTab.Host }
        compose.runOnUiThread { screen.open(store) }
        compose.waitForIdle()
    }

    /** One page after the other: what is outside the window is not drawn, and Android skips it. */
    private fun eachPage(check: () -> Unit) {
        check()
        var before = emptyList<String>()
        repeat(12) {
            val lists = compose.onAllNodes(hasScrollAction() and !hasSetTextAction())
            for (index in lists.fetchSemanticsNodes().indices) {
                lists[index].performTouchInput { swipeUp(durationMillis = 400) }
            }
            compose.waitForIdle()
            val now = controls().map { "${it.words} ${it.boundsInRoot}" }
            if (now == before) return
            before = now
            check()
        }
    }

    private fun controls() = compose.onAllNodes(hasClickAction()).fetchSemanticsNodes()

    @Test
    fun passesAndroidsChecks() {
        compose.enableAndroidsChecks()
        show()
        eachPage { compose.onAllNodes(isRoot()).onFirst().tryPerformAccessibilityChecks() }
    }

    @Test
    fun everyControlIsLargeEnoughAndHasWords() {
        show()
        val faults = mutableSetOf<String>()
        eachPage {
            // One that the edge of the list cuts is whole on another page.
            controls().filter { it.boundsInRoot.size == it.size.toSize() }.forEach { node ->
                val size = with(compose.density) { node.touchBoundsInRoot.size.toDpSize() }
                when {
                    size.width < 47.9.dp || size.height < 47.9.dp -> faults += "${node.words}: $size"
                    node.words.isEmpty() -> faults += "no words at ${node.boundsInRoot}"
                }
            }
        }
        assertEquals(emptySet<String>(), faults)
    }

    private val SemanticsNode.words: String
        get() = config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty() +
            config.getOrNull(SemanticsProperties.Text)?.joinToString { it.text }.orEmpty()

    companion object {
        @JvmStatic
        @Parameterized.Parameters(name = "{0} dark={1} text={2} {3}")
        fun looks() = Screen.entries.flatMap { screen ->
            listOf(
                arrayOf<Any>(screen, false, 1f, "en"),
                arrayOf<Any>(screen, true, 1f, "pt-BR"),
                arrayOf<Any>(screen, false, 2f, "pt-BR"),
            )
        }
    }
}
