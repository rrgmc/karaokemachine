package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * The main path of an evening: from the first start to a song in the queue, and through a machine that
 * goes away and comes back.
 */
@RunWith(AndroidJUnit4::class)
class SingASongTest {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    @Test
    fun aSongIsQueuedMovedAndRemoved() {
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")

        // The first of them plays, or stands at the head of the queue, and the other three wait.
        val songs = listOf("Song 1011", "Song 1012", "Song 1013", "Song 1014")
        songs.forEach { add(it) }

        openTab("Queue")
        compose.waitUntil("the last song waits", 10_000) { store.queue.any { it.title == songs[3] } }
        assertStands(store, songs[2], songs[3])

        // The last answer is over the end of the list until its time is up.
        compose.waitUntil("no answer is shown", 10_000) { store.notice == null }

        // Up by its button.
        compose.onNode(hasContentDescription("Show the controls for each song")).performClick()
        button(store, "Move up", songs[3]).performClick()
        compose.waitUntil("the button moved it up", 10_000) { store.stands(songs[3], songs[2]) }

        // Up again by dragging, once the press before has settled.
        compose.pass(1_000)
        val top = { song: String -> row(store, song).fetchSemanticsNode().positionInRoot.y }
        val oneRow = top(songs[3]) - top(songs[2])
        row(store, songs[3]).performTouchInput {
            down(center)
            advanceEventTime(viewConfiguration.longPressTimeoutMillis + 100)
            repeat(12) {
                moveBy(Offset(0f, -abs(oneRow) * 1.1f / 12))
                advanceEventTime(16)
            }
            up()
        }
        compose.waitUntil("the drag moved it up", 10_000) { store.stands(songs[3], songs[1]) }

        // Out of the queue: the swipe shows the button, and removes nothing by itself.
        compose.pass(1_000)
        val end = button(store, "Remove", songs[3]).fetchSemanticsNode().boundsInRoot.center
        row(store, songs[3]).performTouchInput { swipeLeft() }
        compose.waitForIdle()
        assertEquals(true, store.queue.any { it.title == songs[3] })
        // TalkBack has the row's own button for this, and does not hear of the one under the row.
        compose.onAllNodes(isRoot()).onFirst().performTouchInput { click(end) }
        compose.waitUntil("it is gone", 10_000) { store.queue.none { it.title == songs[3] } }
        assertEquals("and only that one", true, store.queue.any { it.title == songs[2] })
    }

    /** What the screen shows after the machine was away is the machine's present, with no tap. */
    @Test
    fun theMachineGoesAwayAndComesBack() {
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        openTab("Queue")
        compose.waitUntil("the queue is there", 10_000) { store.reach == RemoteStore.Reach.Here }

        bench.road.cut()
        compose.waitFor("The queue and the controls come back", seconds = 40)
        bench.road.mend()
        compose.waitUntil("it is back by itself", 40_000) { store.reach == RemoteStore.Reach.Here }
        compose.waitForNo("The queue and the controls come back")

        openTab("Songs")
        add("Song 1021")
        openTab("Queue")
        compose.waitUntil("the song is in the queue", 10_000) {
            store.queue.any { it.title == "Song 1021" } || store.now?.playing?.title == "Song 1021"
        }
    }

    private fun add(song: String) {
        val search = compose.onNode(hasSetTextAction())
        search.performTextInput(song)
        compose.waitFor("$song, ")
        val add = hasContentDescription("Add to queue")
        compose.waitUntil("one song is found", 10_000) {
            compose.onAllNodes(add).fetchSemanticsNodes().size == 1
        }
        compose.onNode(add).performClick()
        // In the queue already, from the test before.
        compose.waitUntil("$song is answered", 10_000) {
            compose.onAllNodes(says("queued") or hasText("Ask anyway")).fetchSemanticsNodes().isNotEmpty()
        }
        if (compose.onAllNodes(hasText("Ask anyway")).fetchSemanticsNodes().isNotEmpty()) {
            compose.onNodeWithText("Ask anyway").performClick()
        }
        compose.onNode(hasContentDescription("Clear search")).performClick()
    }

    private fun openTab(title: String) {
        compose.onAllNodes(hasText(title) and isSelectable()).onFirst().performClick()
        compose.waitForIdle()
    }

    private fun RemoteStore.stands(upper: String, lower: String): Boolean {
        val titles = queue.map { it.title }
        return upper in titles && lower in titles && titles.indexOf(upper) < titles.indexOf(lower)
    }

    private fun assertStands(store: RemoteStore, upper: String, lower: String) =
        assertEquals("$upper is above $lower", true, store.stands(upper, lower))

    /** The row in the queue starts with its place. This phone's own songs, above it, have none. */
    private fun shown(store: RemoteStore, song: String): SemanticsMatcher {
        val place = store.queue.first { it.title == song }.place
        return hasContentDescription("$place, $song", substring = true)
    }

    private fun row(store: RemoteStore, song: String): SemanticsNodeInteraction {
        val shown = shown(store, song)
        compose.onNode(hasScrollToNodeAction()).performScrollToNode(shown)
        return compose.onNode(shown)
    }

    private fun button(store: RemoteStore, words: String, song: String): SemanticsNodeInteraction {
        row(store, song)
        return compose.onNode(hasContentDescription("$words, $song"))
    }
}
