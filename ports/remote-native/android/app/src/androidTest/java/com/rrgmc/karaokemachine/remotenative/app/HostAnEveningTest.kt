package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isPopup
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlin.random.Random
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * The host's evening in the real app: a code opens the Host tab, a guest on another phone asks for songs,
 * and the host lets one into the queue, declines one, and adds one for somebody with no phone.
 */
@RunWith(AndroidJUnit4::class)
class HostAnEveningTest {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    private val machine by lazy { bench.machine }

    @After fun endTheEvening() = machine.endTheEvening()

    @Test
    fun aRequestFromAnotherPhoneIsAccepted() {
        machine.takeHostCode()
        machine.call("DELETE", "/queue")
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        assertFalse("a room never reaches the host's level", AppTab.Host in store.tabs)
        becomeTheHost(store)
        compose.waitFor("Nothing is waiting.")

        // The first of a guest's songs has its turn at once, and the others wait for theirs.
        val nina = machine.guest("Nina ${Random.nextInt(100, 1000)}")
        listOf("1021", "1022", "1023").forEach { machine.ask(nina, it) }
        compose.waitUntil("the requests arrive by themselves", 10_000) { store.waitingTitles == songs(1022, 1023) }

        press("Add to the end of the queue, Song 1022")
        compose.waitUntil("it is in the queue, and waits no more", 10_000) {
            store.queue.any { it.title == "Song 1022" } && store.waitingTitles == songs(1023)
        }
        assertTrue("on the machine as well", "Song 1022" in machine.call("GET", "/queue").toString())
        press("Decline, Song 1023")
        compose.waitFor("Nothing is waiting.")

        // A slip of paper for somebody with no phone.
        openTab("Singers")
        type("For", "Otto")
        type("Song", "Song 1031")
        compose.waitFor("Add for this singer")
        press("Add for this singer")
        compose.waitFor("Queued Song 1031 for Otto.")
        assertEquals("the name stays for the next slip", "Otto", store.hosting.name)
        assertEquals("", store.hosting.text)

        // A new evening takes two presses.
        press("Start a new evening")
        compose.waitFor("Clear everything")
        dialog("Clear everything")
        compose.waitFor("Nobody has asked for a song.")
    }

    /** The host closes the requests, moves one singer to another phone, merges two and removes the last. */
    @Test
    fun theHostKeepsTheSingersInOrder() {
        machine.takeHostCode()
        val names = listOf("Lia", "Theo").map { "$it ${Random.nextInt(100, 1000)}" }
        names.forEach { name ->
            val guest = machine.guest(name)
            listOf("1031", "1032").forEach { machine.ask(guest, it) }
        }
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        becomeTheHost(store)
        openTab("Singers")

        press("Stop accepting requests")
        compose.waitFor("Requests are closed.")
        val late = machine.guest("Late ${Random.nextInt(100, 1000)}")
        assertTrue("a phone cannot ask", runCatching { machine.ask(late, "1033") }.isFailure)
        press("Accept requests again")
        compose.waitFor("Phones can ask for songs.")

        choose("Move to another phone", names[0])
        compose.waitFor("Enter “${names[0]}” on the other phone.")
        choose("Merge into", names[0])
        menu(names[1])
        compose.waitUntil("one singer is left of the two", 10_000) { store.singerNames.none { it == names[0] } }
        choose("Remove", names[1])
        compose.waitFor("Remove ${names[1]} and their songs?")
        dialog("Remove")
        compose.waitUntil("and then none", 10_000) { store.singerNames.none { it == names[1] } }
    }

    /** Opens Setup, enters the code that opens the Host tab, and opens that. */
    private fun becomeTheHost(store: RemoteStore) {
        openTab("Setup")
        compose.waitFor("Machine address")
        compose.onNode(hasClickAction() and hasText("Enter a code")).performScrollTo().performClick()
        compose.waitFor("Access code")
        val code = compose.onNode(hasSetTextAction() and hasText("Access code"))
        code.performScrollTo().performTextInput(Machine.HOST_CODE)
        code.performImeAction()
        compose.waitUntil("the code is taken", 10_000) { AppTab.Host in store.tabs }
        compose.waitFor("Forget the code")
        openTab("Host")
        compose.waitUntil("the evening is there", 10_000) { store.host != null }
    }

    private val RemoteStore.waitingTitles get() = host?.waiting.orEmpty().map { it.title }
    private val RemoteStore.singerNames get() = host?.singers.orEmpty().map { it.label }

    private fun songs(vararg numbers: Int) = numbers.map { "Song $it" }

    private fun openTab(title: String) {
        compose.onAllNodes(hasText(title) and isSelectable()).onFirst().performClick()
        compose.waitForIdle()
    }

    /** Ends with the keyboard's own key: the page moves for the keyboard, and what is pressed next with it. */
    private fun type(box: String, text: String) {
        val field = bring(hasSetTextAction() and hasText(box))
        field.performTextInput(text)
        field.performImeAction()
    }

    /** Presses what says exactly this, wherever it is in the list. */
    private fun press(words: String) {
        bring(hasClickAction() and (hasText(words) or hasContentDescription(words))).performClick()
    }

    private fun dialog(words: String) {
        compose.onAllNodes(hasClickAction() and hasText(words) and hasAnyAncestor(isDialog())).onFirst().performClick()
    }

    private fun choose(action: String, singer: String) {
        press("Show more controls, $singer")
        compose.waitFor(action)
        menu(action)
    }

    private fun menu(entry: String) {
        compose.onAllNodes(hasClickAction() and hasText(entry) and hasAnyAncestor(isPopup())).onFirst().performClick()
        compose.waitForIdle()
    }

    /** One of the lists of the screen holds it. A wide window has two. */
    private fun bring(what: SemanticsMatcher): SemanticsNodeInteraction {
        val there = compose.onAllNodes(what)
        if (there.fetchSemanticsNodes().isEmpty()) {
            val lists = compose.onAllNodes(hasScrollToNodeAction())
            for (index in lists.fetchSemanticsNodes().indices) {
                if (runCatching { lists[index].performScrollToNode(what) }.isSuccess) break
            }
        }
        return there.onFirst()
    }
}
