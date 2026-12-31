package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import androidx.compose.ui.test.swipeLeft
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.core.AccessLevel
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import com.rrgmc.karaokemachine.remotenative.stage.access
import com.rrgmc.karaokemachine.remotenative.stage.now
import com.rrgmc.karaokemachine.remotenative.stage.queue
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * The ⋯ over the songs and the one over the queue: without them, no press on a row changes whose turn it is. And
 * the top of the songs, which stays while they scroll.
 */
class SwitchesTest {
    @get:Rule val compose = createComposeRule()

    private var size by mutableStateOf(phone)
    private var fontScale by mutableFloatStateOf(1f)
    private val words = Words.forLanguages(listOf("en"))
    private val session = FakeSession(words)
    private lateinit var store: RemoteStore

    private fun open(level: AccessLevel = AccessLevel.CONTROL) {
        session.isCopied = true
        session.reader = { Made.browse(List(60) { Made.song(1001 + it, "Song ${1001 + it}") }) }
        store = RemoteStore(Dispatchers.Main.immediate) { Wording(words) }
        compose.setContent {
            LaunchedEffect(Unit) {
                store.open { session }
                session.tell(Update.Connection(Made.home))
                session.tell(Update.Access(Made.access(level)))
                session.tell(Update.Now(Made.now()))
                session.tell(Update.Queue(Made.queue("Glass Harbor", "Slow Train to Nowhere", "Copper Lake")))
            }
            InWindow(size, fontScale) { RemoteTheme { RootView(store) } }
        }
        compose.waitUntil("the songs are there", 10_000) { store.songs.list.count > 0 && store.queue.isNotEmpty() }
        compose.waitForIdle()
    }

    private fun count(what: SemanticsMatcher) = compose.onAllNodes(what).fetchSemanticsNodes().size
    private fun count(words: String) = count(hasContentDescription(words))
    private fun place(what: SemanticsMatcher): Rect = compose.onNode(what).fetchSemanticsNode().boundsInRoot
    private fun openTab(title: String) {
        compose.onNode(hasText(title) and isSelectable()).performClick()
        compose.waitForIdle()
    }

    private val songsSwitch = hasContentDescription("Show more controls")
    private val queueSwitch = hasContentDescription("Show the controls for each song")
    private val searchBox = hasSetTextAction()
    private val firstSong = hasContentDescription("Song 1001, ", substring = true)
    private val offersActions = SemanticsMatcher("offers more to TalkBack") { node ->
        !node.config.getOrNull(SemanticsActions.CustomActions).isNullOrEmpty()
    }

    @Test
    fun nothingOnASongSkipsTheLineWithTheSwitchOff() {
        open()
        compose.onNode(songsSwitch).assertIsOff()
        assertTrue("a song can be asked for", count("Add to queue") > 0)
        compose.onNode(firstSong).performTouchInput { longClick() }
        compose.waitForIdle()
        assertEquals("a long press opens nothing", 0, count(isPopup()))
        assertEquals("nor has TalkBack another way", 0, count(offersActions))
        skipping.forEach { assertEquals(it, 0, count(it)) }
    }

    @Test
    fun theSwitchShowsTheButtonsOfEveryRowAndKeepsThePlace() {
        open()
        val list = compose.onNode(hasScrollToIndexAction())
        list.performTouchInput { swipeUp() }
        compose.waitForIdle()
        val row = store.songs.list.row
        assertNotEquals("the list moved", 0, row)
        compose.onNode(songsSwitch).performClick()
        compose.onNode(songsSwitch).assertIsOn()
        skipping.forEach { assertTrue(it, count(it) > 1) }
        assertEquals("and stands where it did", row, store.songs.list.row)
        assertTrue("the phone remembers it", session.showsExtras)
        compose.onNode(songsSwitch).performClick()
        skipping.forEach { assertEquals(it, 0, count(it)) }
        assertEquals(false, session.showsExtras)
    }

    @Test
    fun aPhoneThatMayOnlyAskHasNoSwitch() {
        session.showsExtras = true
        open(AccessLevel.REQUEST)
        assertTrue(count("Add to queue") > 0)
        assertEquals(0, count(songsSwitch))
        skipping.forEach { assertEquals(it, 0, count(it)) }
        openTab("Queue")
        assertEquals(0, count(queueSwitch))
    }

    /** The user of a phone at home, with the machine off, sees what a song can do. */
    @Test
    fun theButtonsAreGrayWhileTheMachineIsAway() {
        session.showsExtras = true
        open()
        val add = compose.onAllNodes(hasContentDescription("Add to queue")).onFirst()
        val now = compose.onAllNodes(hasContentDescription("Play now")).onFirst()
        val star = compose.onAllNodes(hasContentDescription("Add to favorites")).onFirst()
        add.assertIsEnabled()
        fun height() = place(hasContentDescription("Song 1003, ", substring = true)).top - place(firstSong).top
        val before = height()
        openTab("Setup")
        assertEquals("a machine that is there takes a code", 1, count(hasText("Enter a code")))
        openTab("Songs")

        tell(isOnline = false)
        compose.waitUntil("the strip comes", 10_000) { store.awayReason != null }
        compose.waitForIdle()
        add.assertIsNotEnabled()
        now.assertIsNotEnabled()
        assertTrue(add.fetchSemanticsNode().config[SemanticsProperties.StateDescription].isNotEmpty())
        star.assertIsEnabled()
        compose.onNode(songsSwitch).assertIsOn()
        assertEquals("no row changes its height", before, height())
        openTab("Setup")
        assertEquals("no code is asked for", 0, count(hasText("Enter a code")))
        openTab("Songs")

        tell(isOnline = true)
        compose.waitUntil("it is back", 10_000) { store.awayReason == null }
        compose.waitForIdle()
        add.assertIsEnabled()
        now.assertIsEnabled()
    }

    private fun tell(isOnline: Boolean) = compose.runOnUiThread {
        store.take(Update.Connection(Made.home.copy(online = isOnline)))
        store.take(Update.Access(Made.access(AccessLevel.CONTROL).copy(remembered = !isOnline)))
        store.take(Update.Now(Made.now().copy(online = isOnline)))
    }

    @Test
    fun theQueueIsChangedOnlyWhileItsSwitchIsOn() {
        open()
        openTab("Queue")
        val row = hasContentDescription("2, Slow Train to Nowhere", substring = true)
        assertEquals(0, count("Move up, Slow Train to Nowhere"))
        assertEquals("TalkBack has no other way", 0, count(offersActions))
        val before = place(row)
        compose.onNode(row).performTouchInput { swipeLeft() }
        compose.waitForIdle()
        assertEquals("a swipe moves no row", before, place(row))
        compose.onNode(queueSwitch).assertIsOff().performClick()
        listOf("Move up", "Move down", "Remove").forEach {
            assertEquals(it, 1, count("$it, Slow Train to Nowhere"))
        }
        openTab("Setup")
        openTab("Queue")
        compose.onNode(queueSwitch).assertIsOff()
        assertEquals("it closed with the tab", 0, count("Move up, Slow Train to Nowhere"))
    }

    @Test
    fun theTopStaysWhileTheSongsScroll() {
        open()
        val before = listOf(searchBox, songsSwitch).map(::place)
        compose.onNode(hasScrollToIndexAction()).performTouchInput { swipeUp() }
        compose.waitForIdle()
        assertEquals("the songs moved", 0, count(firstSong))
        assertEquals("and the search with the ⋯ did not", before, listOf(searchBox, songsSwitch).map(::place))
    }

    /** A phone on its side with the largest text. */
    @Test
    fun theTopMakesRoomInAWindowThatIsTooLow() {
        size = DpSize(800.dp, 330.dp)
        fontScale = 2f
        open()
        val before = place(searchBox)
        val list = compose.onNode(hasScrollToIndexAction())
        // The finger starts on the top itself, because hardly a row is under it.
        repeat(3) {
            compose.onAllNodes(isRoot()).onFirst().performTouchInput {
                swipe(before.center, before.center.copy(y = 0f))
            }
        }
        compose.waitForIdle()
        assertEquals("it is above the window now", 0f, place(searchBox).height)
        assertTrue("rows are in its place", list.fetchSemanticsNode().boundsInRoot.top < before.bottom)
        compose.runOnUiThread { store.songs.list.top.show() }
        compose.waitForIdle()
        assertEquals("and it comes back whole", before, place(searchBox))
    }

    private companion object {
        val phone = DpSize(411.dp, 923.dp)
        val skipping = listOf("Play next", "Play now", "Add without a singer")
    }
}
