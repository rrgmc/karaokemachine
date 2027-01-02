package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/** The first start, the search and the list, against the machine that `app-test.sh` starts. */
@RunWith(AndroidJUnit4::class)
class FindASongTest {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    // The double's songs are called by their numbers, from 1001.

    @Test
    fun fromTheFirstStartToAFoundSongWithTheMachineOff() {
        // The address that it was given is wrong, so it asks for another.
        bench.open("127.0.0.1:1")
        compose.waitFor("Machine address")
        val box = compose.onNode(hasSetTextAction()).performScrollTo()
        box.performTextInput(bench.road.address)
        // By the keyboard's own key: the page still moves out of the keyboard's way, and *Save* with it.
        box.performImeAction()

        compose.waitFor("Song 1001")
        compose.onNode(hasSetTextAction()).performTextInput("Song 1042")
        compose.waitForNo("Song 1001")
        compose.waitFor("Song 1042, ")

        bench.road.cut()
        compose.waitUntil("the machine is away", 40_000) { saysAway() }
        compose.onNode(hasSetTextAction()).performTextReplacement("Song 1047")
        compose.waitFor("Song 1047, ")

        bench.road.mend()
        compose.waitUntil("the machine is back", 40_000) { !saysAway() }
    }

    /** By the sentence in the player's place beside a sidebar, and by the mark on the *Now* tab of a phone. */
    private fun saysAway(): Boolean {
        // A tab speaks its name alone, so the mark is only in the unmerged tree.
        val mark = compose.onAllNodes(hasText("!"), useUnmergedTree = true)
        return (compose.onAllNodes(says("retrying")).fetchSemanticsNodes() + mark.fetchSemanticsNodes()).isNotEmpty()
    }

    /** The list goes on by itself, and opens again at the same row, with the machine off. */
    @Test
    fun theListGoesOnAndIsThereAgain() {
        val folder = bench.newFolder()
        val first = bench.open(bench.road.address, folder)
        compose.waitFor("Song 1001")
        val list = compose.onNode(hasScrollToIndexAction())
        // Fifty rows are one page.
        list.performScrollToIndex(45)
        compose.waitUntil(20_000) { first.songs.list.count > 50 }
        list.performScrollToIndex(80)
        compose.waitUntil(20_000) { first.songs.list.count > 100 }
        val row = first.songs.list.row
        // The place is kept a moment after the last move.
        compose.pass(1000)

        bench.end()
        bench.road.cut()
        val second = bench.open(bench.road.address, folder)
        compose.waitUntil(20_000) { second.songs.list.count > row }
        compose.waitForIdle()
        assertEquals(row, second.songs.list.row)
        compose.waitForNo("Song 1001,")
    }

    /** The ⋯ over the songs is off on a new phone, and stays as somebody left it. */
    @Test
    fun theSwitchIsRemembered() {
        val folder = bench.newFolder()
        val first = bench.open(bench.road.address, folder)
        compose.waitFor("Song 1001")
        compose.waitUntil("this phone may interrupt", 20_000) { first.offers.interrupt }
        val switch = hasContentDescription("Show more controls")
        compose.onNode(switch).assertIsOff()
        compose.waitForNo("Play now")
        compose.onNode(switch).performClick()
        compose.waitFor("Play now")
        // It is written after the press.
        compose.pass(1000)

        bench.end()
        bench.open(bench.road.address, folder)
        compose.waitFor("Play now")
        compose.onNode(switch).assertIsOn()
    }
}
