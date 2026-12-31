package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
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
    fun aLongPressOpensTheMenuOfTheRow() {
        var moved = false
        compose.setContent {
            RemoteTheme {
                SongRow(
                    Song("Harbor", number = "#12"),
                    SongRowLabels("", "", "", "More actions"),
                    actions = listOf(RowAction("Play next", R.drawable.icon_up) { moved = true }),
                )
            }
        }
        compose.onNodeWithContentDescription("Harbor, #12").performTouchInput { longClick() }
        compose.onNodeWithText("Play next").performClick()
        compose.onNodeWithText("Play next").assertDoesNotExist()
        assertTrue(moved)
    }

    @Test
    fun aRowOffersItsMenuToTalkBackWithoutWhatIsRefused() {
        compose.setContent {
            RemoteTheme {
                QueueRow(
                    QueueEntry("Harbor", 3),
                    "More actions",
                    actions = listOf(
                        RowAction("Move up", R.drawable.icon_up) {},
                        RowAction("Move down", R.drawable.icon_down, isEnabled = false) {},
                        RowAction("Remove", R.drawable.icon_close, unavailable = "It plays already.") {},
                    ),
                )
            }
        }
        compose.onNodeWithContentDescription("3, Harbor").assert(
            SemanticsMatcher("offers to move up alone") { node ->
                node.config.getOrNull(SemanticsActions.CustomActions)?.map { it.label } == listOf("Move up")
            },
        )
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
