package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.WindowInfo
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.host.HostModel
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import com.rrgmc.karaokemachine.remotenative.stage.Stage
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test

/** Which layout a window has: tabs, a rail or a sidebar. The device draws each size smaller where it must. */
class LayoutTest {
    @get:Rule val compose = createComposeRule()

    private var size by mutableStateOf(tablet)
    private var fontScale by mutableFloatStateOf(1f)
    private lateinit var store: RemoteStore

    private fun open() {
        val words = Words.forLanguages(listOf("en"))
        store = RemoteStore(Dispatchers.Main.immediate) { Wording(words) }
        compose.setContent {
            LaunchedEffect(Unit) { Stage.Evening.open(store, FakeSession(words)) }
            InWindow(size, fontScale) { RemoteTheme { RootView(store) } }
        }
        compose.waitUntil("the evening is there", 10_000) { store.host != null && store.tab == AppTab.Host }
    }

    private fun count(what: SemanticsMatcher) = compose.onAllNodes(what).fetchSemanticsNodes().size

    private val artists = hasText("Artists") and isSelectable()
    private val player = hasClickAction() and hasContentDescription("Show the player")
    private val now = hasText("Now") and isSelectable()

    private fun assertSidebar(isThere: Boolean, why: String) {
        compose.waitForIdle()
        assertEquals("$why: the lists are entries", if (isThere) 1 else 0, count(artists))
        assertEquals("$why: the player bar", if (isThere) 1 else 0, count(player))
        assertEquals("$why: the way to what plays", 1, count(now))
    }

    @Test
    fun onlyATabletsWindowHasTheSidebar() {
        open()
        assertSidebar(true, "a tablet")
        size = DpSize(700.dp, 1000.dp)
        assertSidebar(true, "a tablet upright")
        size = DpSize(923.dp, 411.dp)
        assertSidebar(false, "a phone on its side")
        size = DpSize(411.dp, 923.dp)
        assertSidebar(false, "a phone")
        size = tablet
        fontScale = 2f
        assertSidebar(false, "the largest text")
    }

    @Test
    fun aWindowThatChangesKeepsWhatIsOnTheScreen() {
        open()
        store.hosting.part = HostModel.Part.Singers
        store.hosting.name = "Otto"
        compose.waitForIdle()
        size = DpSize(411.dp, 923.dp)
        compose.waitForIdle()
        assertEquals(AppTab.Host, store.tab)
        assertEquals(1, count(hasSetTextAction() and hasText("Otto")))
    }

    /** The bar's button would open the card that is on the screen already. */
    @Test
    fun whatPlaysHasAnEntryOfItsOwn() {
        size = DpSize(411.dp, 923.dp)
        open()
        compose.onAllNodes(now).onFirst().performClick()
        size = tablet
        compose.waitFor("Music volume")
        assertEquals(1, count(now and isSelected()))
        assertEquals("no button on the screen with the card", 0, count(player))
        compose.onAllNodes(artists).onFirst().performClick()
        compose.waitForNo("Music volume")
        assertEquals("and one on every other screen", 1, count(player))
    }

    /** The bar is on every screen, so nothing on it ends a song. The transport is on two screens alone. */
    @Test
    fun onlyTheQueueAndTheHostHaveTheTransport() {
        open()
        transport.forEach { assertEquals("a host has $it open", 1, count(hasContentDescription(it))) }
        compose.onAllNodes(hasText("Songs") and isSelectable()).onFirst().performClick()
        compose.waitForIdle()
        transport.forEach { assertEquals("$it over the songs", 0, count(hasContentDescription(it))) }
        val queue = compose.onAllNodes(hasText("Queue") and isSelectable()).onFirst()
        queue.performClick()
        compose.waitForIdle()
        transport.forEach { assertEquals("$it is folded away", 0, count(hasContentDescription(it))) }
        compose.onNode(hasContentDescription("Show controls")).performClick()
        transport.forEach { assertEquals("$it over the queue", 1, count(hasContentDescription(it))) }
        compose.onAllNodes(hasText("Setup") and isSelectable()).onFirst().performClick()
        queue.performClick()
        compose.waitForIdle()
        transport.forEach { assertEquals("$it went with the screen", 0, count(hasContentDescription(it))) }
    }

    /** The chosen tab names the screen for the eye, and this for TalkBack. */
    @Test
    fun aTabSaysItsNameWithoutATitleBar() {
        size = DpSize(411.dp, 923.dp)
        open()
        for (tab in listOf("Now", "Queue", "Host", "Setup")) {
            compose.onAllNodes(hasText(tab) and isSelectable()).onFirst().performClick()
            compose.waitForIdle()
            assertEquals(tab, 1, count(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, tab)))
            assertEquals("$tab stands on its tab alone", 1, count(hasText(tab)))
        }
    }

    /** It says so once over the list, and after that on the tab that can do something about it. */
    @Test
    fun aMachineThatGoesAwayMovesNothingOnAPhone() {
        size = DpSize(411.dp, 923.dp)
        open()
        compose.runOnUiThread { store.show(AppTab.Songs) }
        compose.waitForIdle()
        fun box() = compose.onAllNodes(hasSetTextAction()).onFirst().fetchSemanticsNode().boundsInRoot
        val before = box()
        goAway()
        compose.waitFor("Try again")
        assertEquals(before, box())
        val marks = compose.onAllNodes(hasText("!"), useUnmergedTree = true).fetchSemanticsNodes()
        assertEquals("the mark on the tab", 1, marks.size)
        compose.onAllNodes(now).onFirst().performClick()
        compose.waitFor("retrying Living Room")
        compose.runOnUiThread { store.take(Update.Connection(Made.home)) }
        compose.waitForNo("Try again")
    }

    @Test
    fun aMachineThatGoesAwayIsSaidInThePlayersPlaceOnATablet() {
        open()
        compose.runOnUiThread { store.show(AppTab.Songs) }
        goAway()
        compose.waitFor("retrying Living Room")
        assertEquals("no snackbar says it a second time", 0, count(hasText("Try again")))
    }

    private fun goAway() {
        compose.runOnUiThread { store.take(Update.Connection(Made.gone)) }
        compose.waitUntil("it is away", 10_000) { store.awayReason != null }
    }

    @Test
    fun thePlayerBarOpensTheWholeCard() {
        open()
        compose.onAllNodes(player).onFirst().performClick()
        compose.waitFor("Music volume")
        compose.onAllNodes(hasClickAction() and hasContentDescription("Close")).onFirst().performClick()
        compose.waitForNo("Music volume")
    }

    private companion object {
        val tablet = DpSize(1280.dp, 800.dp)
        val transport = listOf("Pause", "Start this song again", "Skip to the next song", "Stop")
    }
}

/** A window of this size, drawn as large as the device's own allows. */
@Composable
fun InWindow(
    size: DpSize,
    fontScale: Float,
    content: @Composable () -> Unit,
) = BoxWithConstraints(Modifier.fillMaxSize()) {
    val density = minOf(constraints.maxWidth / size.width.value, constraints.maxHeight / size.height.value)
    val real = LocalWindowInfo.current
    val window = object : WindowInfo by real {
        override val containerDpSize = size
    }
    CompositionLocalProvider(LocalDensity provides Density(density, fontScale), LocalWindowInfo provides window) {
        Box(Modifier.size(size)) { content() }
    }
}
