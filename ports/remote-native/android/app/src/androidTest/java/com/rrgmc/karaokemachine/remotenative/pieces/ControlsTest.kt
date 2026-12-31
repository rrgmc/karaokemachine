package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.requiredWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.CompletableDeferred
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/** What the pieces do, where Material does not do it for them. */
class ControlsTest {
    @get:Rule
    val compose = createComposeRule()

    private val now = NowPlaying("Paper Lanterns")
    private val position = Position(0f, "0:00", "3:43", "How much has played")

    @Test
    fun theSliderKeepsItsPlaceUntilTheMachineAnswers() {
        var machine by mutableIntStateOf(80)
        val asked = mutableListOf<PlayerAction>()
        val answer = CompletableDeferred<Unit>()
        compose.setContent {
            RemoteTheme {
                PlayerCard(Player(now, position, volume = Player.Volume("Music", machine)), act = {
                    asked += it
                    answer.await()
                    machine = 40
                })
            }
        }
        val slider = compose.onNodeWithContentDescription("Music")
        slider.performSemanticsAction(SemanticsActions.SetProgress) { set -> assertTrue(set(41f)) }
        compose.waitForIdle()
        assertEquals(listOf<PlayerAction>(PlayerAction.Volume(40)), asked)
        // An update that the machine sent before it heard of the change.
        machine = 75
        slider.assert(says("40%"))
        answer.complete(Unit)
        slider.assert(says("40%"))
        machine = 55
        slider.assert(says("55%"))
    }

    @Test
    fun theSwitchTurnsAtOnceAndFollowsTheMachineAfterItsAnswer() {
        val answer = CompletableDeferred<Unit>()
        compose.setContent {
            RemoteTheme {
                PlayerCard(
                    Player(now, position, melody = Player.Melody("Guide melody", isOn = false)),
                    act = { answer.await() },
                )
            }
        }
        // The words are part of the switch.
        compose.onNodeWithText("Guide melody").performClick()
        compose.onNode(isToggleable()).assertIsOn()
        // The machine did not take it.
        answer.complete(Unit)
        compose.onNode(isToggleable()).assertIsOff()
    }

    @Test
    fun aRefusedControlStaysAndSaysWhy() {
        compose.setContent {
            RemoteTheme {
                PlayerCard(
                    Player(now, position, melody = Player.Melody("Guide melody", false, "There is none.")),
                    act = {},
                )
            }
        }
        compose.onNode(isToggleable()).assertIsNotEnabled()
        compose.onNodeWithText("There is none.").assertExists()
    }

    @Test
    fun aRowsButtonsNameTheirSongForTalkBack() {
        var moved = false
        compose.setContent {
            RemoteTheme {
                QueueRow(
                    QueueEntry("Harbor", 3),
                    actions = listOf(
                        RowAction("Move up", R.drawable.icon_up) { moved = true },
                        RowAction("Move down", R.drawable.icon_down, isEnabled = false) {},
                        RowAction("Remove", R.drawable.icon_close, unavailable = "It plays already.") {},
                    ),
                )
            }
        }
        compose.onNodeWithContentDescription("3, Harbor").assertExists()
        compose.onNodeWithContentDescription("Move down, Harbor").assertIsNotEnabled()
        compose.onNodeWithContentDescription("Remove, Harbor").assertIsNotEnabled().assert(says("It plays already."))
        compose.onNodeWithContentDescription("Move up, Harbor").performClick()
        assertTrue(moved)
    }

    // -- The transport over the queue of a wide window ---------------------------------------------

    private var isOpen by mutableStateOf(false)
    private var isHeard by mutableStateOf(false)
    private var title by mutableStateOf("Paper Lanterns")

    private fun showTransport() {
        compose.mainClock.autoAdvance = false
        val word = { short: String -> Transport.Words(short, short) }
        val transport = Transport(true, word("Play"), word("Pause"), word("Restart"), word("Skip"), word("Stop"))
        compose.setContent {
            RemoteTheme {
                Column(Modifier.requiredWidth(720.dp)) {
                    WideMiniTransport(
                        NowPlaying(title, "The Tin Sparrows"), transport, "Show", "Hide", isOpen, { isOpen = it }, {},
                        isHeard = isHeard,
                    )
                    Text("Under it")
                }
            }
        }
        compose.mainClock.advanceTimeBy(100)
    }

    private fun press(label: String) {
        compose.onNodeWithContentDescription(label).performClick()
        compose.mainClock.advanceTimeBy(100)
    }

    private fun buttons() = listOf("Pause", "Restart", "Skip", "Stop").map { label ->
        compose.onAllNodes(hasContentDescription(label)).fetchSemanticsNodes().size
    }

    @Test
    fun theTransportFoldsAwayByItselfAfterTheLastPress() {
        showTransport()
        assertEquals(listOf(0, 0, 0, 0), buttons())
        press("Show")
        assertEquals(listOf(1, 1, 1, 1), buttons())
        compose.mainClock.advanceTimeBy(4_000)
        press("Skip")
        // A new song is no press.
        title = "Glass Harbor"
        compose.mainClock.advanceTimeBy(4_000)
        assertEquals("the press started the time again", listOf(1, 1, 1, 1), buttons())
        compose.mainClock.advanceTimeBy(1_500)
        assertEquals(listOf(0, 0, 0, 0), buttons())
    }

    @Test
    fun theTransportStaysForAScreenReader() {
        isHeard = true
        showTransport()
        press("Show")
        compose.mainClock.advanceTimeBy(60_000)
        assertEquals(listOf(1, 1, 1, 1), buttons())
        press("Hide")
        assertEquals(listOf(0, 0, 0, 0), buttons())
    }

    @Test
    fun theTransportMovesNothing() {
        showTransport()
        val under = { compose.onNodeWithText("Under it").fetchSemanticsNode().boundsInRoot }
        val chevron = { label: String -> compose.onNodeWithContentDescription(label).fetchSemanticsNode().boundsInRoot }
        val before = under() to chevron("Show")
        press("Show")
        assertEquals("so a second press on the chevron only folds it", before, under() to chevron("Hide"))
    }

    @Test
    fun aFilterSaysWhatItIsAboutAndWhatIsChosen() {
        var choice by mutableStateOf<String?>(null)
        compose.setContent {
            RemoteTheme {
                FilterMenu("Language", "All", listOf(FilterOption("en", "English (58)")), choice, { choice = it })
            }
        }
        val filter = compose.onNodeWithContentDescription("Language")
        filter.assert(says("All")).performClick()
        compose.onNodeWithText("English (58)").performClick()
        assertEquals("en", choice)
        filter.assert(says("English (58)"))
    }

    private fun says(state: String) = SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, state)
}
