package com.rrgmc.karaokemachine.remotenative.sing

import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.Held
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.app.Wording
import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.core.AccessLevel
import com.rrgmc.karaokemachine.remotenative.core.CodeAnswer
import com.rrgmc.karaokemachine.remotenative.core.Control
import com.rrgmc.karaokemachine.remotenative.core.ControlAnswer
import com.rrgmc.karaokemachine.remotenative.core.FaultKind
import com.rrgmc.karaokemachine.remotenative.core.NamingAnswer
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.core.QueueAnswer
import com.rrgmc.karaokemachine.remotenative.core.QueueMove
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.core.SongAction
import com.rrgmc.karaokemachine.remotenative.core.SongAnswer
import com.rrgmc.karaokemachine.remotenative.core.SongMark
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowAnswer
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import com.rrgmc.karaokemachine.remotenative.stage.access
import com.rrgmc.karaokemachine.remotenative.stage.now
import com.rrgmc.karaokemachine.remotenative.stage.offers
import com.rrgmc.karaokemachine.remotenative.stage.queue
import com.rrgmc.karaokemachine.remotenative.stage.singers
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Singing: what the store does with a press, and what the player card draws. */
class SingTest {
    private val session = FakeSession(Keys)
    private val waits = RemoteStore.Waits(
        trying = 20.milliseconds, badge = 40.milliseconds, settling = 30.milliseconds,
    )
    private val offline = SessionException.Failed(FaultKind.OFFLINE, Said(Tone.BAD, "Not reachable."))

    private suspend fun singing() = opened(session, waits).also {
        session.tell(Update.Connection(Made.home))
        session.tell(Update.Access(Made.access(AccessLevel.CONTROL)))
        session.tell(Update.Now(Made.now()))
        session.tell(Update.Queue(Made.queue("One", "Two", "Three")))
    }

    private val RemoteStore.titles get() = queue.map { it.title }

    // -- Holding still ---------------------------------------------------------------------------

    @Test
    fun nothingToldDuringAPressIsShownUntilItIsOver() {
        val held = Held(1)
        held.hear(2)
        assertEquals(2, held.shown)
        held.press()
        held.hear(3)
        assertEquals(2, held.shown)
        held.answer(5)
        held.hear(4)
        assertEquals("an old value does not come back over the answer", 5, held.shown)
        held.release()
        assertEquals("and the newest told is right in the end", 4, held.shown)
    }

    @Test
    fun twoPressesHoldUntilTheSecondIsOver() {
        val held = Held(0)
        held.press(1)
        assertEquals(1, held.shown)
        held.press(2)
        held.hear(0)
        held.release()
        assertEquals(2, held.shown)
        held.release()
        assertEquals(0, held.shown)
    }

    @Test
    fun anOldUpdateDoesNotTakeAKeyBack() = onMain {
        val store = singing()
        session.pressed = { control ->
            assertEquals(Control.KeyUp, control)
            // This one left the machine before the press.
            session.tell(Update.Now(Made.now(key = "0")))
            ControlAnswer(Made.now(key = "+1"), null)
        }
        store.press(PlayerAction.KeyUp)
        assertEquals("+1", store.now?.key)
        session.tell(Update.Now(Made.now(key = "+1", tempo = 105)))
        assertEquals("still held", 100, store.now?.tempoPercent)
        eventually("the newest, after the press") { store.now?.tempoPercent == 105 }
    }

    @Test
    fun aPressWithNoAnswerKeepsTheCardAndSaysSo() = onMain {
        val store = singing()
        session.pressed = { throw offline }
        store.press(PlayerAction.KeyUp)
        assertEquals("0", store.now?.key)
        assertEquals("Not reachable.", store.notice?.text)
    }

    @Test
    fun theMelodyIsSwitchedOnlyWhenItIsNotSoYet() = onMain {
        val store = singing()
        var presses = 0
        session.pressed = {
            presses += 1
            ControlAnswer(Made.now(melody = false), null)
        }
        store.press(PlayerAction.Melody(true))
        assertEquals(0, presses)
        store.press(PlayerAction.Melody(false))
        assertEquals(1, presses)
        assertEquals(false, store.now?.melodyOn)
    }

    // -- Adding a song ---------------------------------------------------------------------------

    @Test
    fun aSongThatIsAddedSaysSoOnItsRow() = onMain {
        val store = singing()
        session.added = { number, action, sure ->
            assertEquals(7, number)
            assertEquals(SongAction.NEXT, action)
            assertFalse(sure)
            SongAnswer.Added(SongMark.QUEUED, "queued", Said(Tone.GOOD, "Added."))
        }
        store.add(7, SongAction.NEXT)
        assertEquals(RowAnswer("queued", RowAnswer.Level.Good), store.badges[7])
        assertEquals("Added.", store.notice?.text)
        eventually("the badge goes") { store.badges.isEmpty() }
    }

    @Test
    fun aSongThatIsOnlySentIsNotCalledQueued() = onMain {
        val store = singing()
        session.added = { _, _, _ -> SongAnswer.Added(SongMark.SENT, "sent", Said(Tone.INFO, "Sent.")) }
        store.add(7)
        assertEquals(RowAnswer.Level.Plain, store.badges[7]?.level)
    }

    @Test
    fun theQuestionStaysOnItsRowUntilItIsAnswered() = onMain {
        val store = singing()
        var sures = 0
        session.added = { _, action, sure ->
            assertEquals(SongAction.ASK, action)
            if (sure) {
                sures += 1
                SongAnswer.Added(SongMark.QUEUED, "queued", Said(Tone.GOOD, "Added."))
            } else {
                SongAnswer.AskAgain("Already in the queue.")
            }
        }
        store.add(7)
        assertEquals("Already in the queue.", store.questions[7])
        assertTrue(store.badges.isEmpty())
        store.answerQuestion(7, false)
        assertTrue(store.questions.isEmpty())
        store.add(7)
        store.answerQuestion(7, true)
        eventually("asked again, for sure") { sures == 1 && store.badges[7] != null }
        assertTrue(store.questions.isEmpty())
    }

    @Test
    fun aSecondTapOnARowAddsNothingTwice() = onMain {
        val store = singing()
        var calls = 0
        session.added = { _, _, _ ->
            calls += 1
            delay(20)
            SongAnswer.Refused(Said(Tone.BAD, "The queue is full."))
        }
        val first = launch { store.add(7) }
        val second = launch { store.add(7) }
        first.join()
        second.join()
        assertEquals(1, calls)
        assertEquals("The queue is full.", store.notice?.text)
        assertTrue(store.adding.isEmpty())
    }

    // -- The queue -------------------------------------------------------------------------------

    @Test
    fun aDraggedSongIsInItsNewPlaceAtOnce() = onMain {
        val store = singing()
        session.moved = { entry, change ->
            assertEquals(10L, entry)
            assertEquals(QueueMove.To(3), change)
            delay(20)
            QueueAnswer(Made.queue("Two", "Three", "One"), null)
        }
        store.dragQueue(0, 2)
        eventually("moved before the machine answers") { store.titles == listOf("Two", "Three", "One") }
        assertEquals(listOf(1, 2, 3), store.queue.map { it.place })
        session.tell(Update.Queue(Made.queue("One", "Two", "Three")))
        assertEquals("an old queue does not take it back", listOf("Two", "Three", "One"), store.titles)
    }

    @Test
    fun aRowThatIsPutBackMovesNothing() = onMain {
        val store = singing()
        session.moved = { _, _ -> throw AssertionError("nothing moved") }
        store.dragQueue(1, 1)
        store.dragQueue(1, 3)
        delay(20)
        assertEquals(listOf("One", "Two", "Three"), store.titles)
        assertNull(store.notice)
    }

    @Test
    fun aDragThatFailsGoesBack() = onMain {
        val store = singing()
        session.moved = { _, _ -> throw offline }
        store.dragQueue(2, 0)
        eventually("said") { store.notice != null }
        assertEquals(listOf("One", "Two", "Three"), store.titles)
    }

    // -- Who sings, and what the phone may do ----------------------------------------------------

    @Test
    fun aNameThatIsTakenClosesTheBox() = onMain {
        val store = singing()
        session.named = { name ->
            val said = if (name == "Ana") Said(Tone.GOOD, "Hello.") else Said(Tone.BAD, "Too long.")
            NamingAnswer(Made.singers("Ana"), said)
        }
        assertTrue(store.nameSinger("Ana"))
        assertEquals("Ana", store.singers?.singingAs)
        assertFalse("the box stays open, with what was typed", store.addSinger("A name with no end"))
    }

    @Test
    fun anotherSingerIsChosen() = onMain {
        val store = singing()
        session.chosen = { Made.singers("Ana", "Beto", current = it) }
        store.chooseSinger(2)
        assertEquals("Beto", store.singers?.singers?.first { it.current }?.label)
    }

    @Test
    fun aCodeThatIsRefusedSaysSoAndChangesNothing() = onMain {
        val store = singing()
        session.coded = { code ->
            if (code == "right") {
                CodeAnswer(Made.access(AccessLevel.HOST), null)
            } else {
                CodeAnswer(Made.access(AccessLevel.CONTROL), Said(Tone.BAD, "Not that code."))
            }
        }
        assertFalse(store.enterCode("wrong"))
        assertEquals("Not that code.", store.notice?.text)
        assertFalse(store.offers.runTheNight)
        assertTrue(store.enterCode("right"))
        assertTrue(store.offers.runTheNight)
    }

    @Test
    fun anotherTabAsksWhatThisPhoneMayDo() = onMain {
        val store = singing()
        store.show(AppTab.Queue)
        store.show(AppTab.Queue)
        assertEquals(1, session.opens)
    }

    // -- The machine is gone ---------------------------------------------------------------------

    @Test
    fun nowAndQueueSayWhenThereIsNothingTrueToShow() = onMain {
        val store = singing()
        assertEquals(Reach.Here, store.reach)
        session.tell(Update.Connection(Made.gone))
        assertEquals("a short silence changes nothing", Reach.Here, store.reach)
        eventually("lost with the strip") { store.reach == Reach.Lost && store.strip != null }
        store.leave()
        store.resume()
        assertEquals("an old song is not shown while it is tried again", Reach.Trying, store.reach)
        session.tell(Update.Connection(Made.home))
        assertEquals(Reach.Here, store.reach)
    }

    @Test
    fun aPhoneThatNeverHeardFromAMachineIsStillTrying() = onMain {
        assertEquals(Reach.Trying, opened().reach)
    }

    // -- The player card, by access level --------------------------------------------------------

    private fun card(now: NowCard, level: AccessLevel) =
        now.player(now.position, Made.offers(level), Wording(Keys))

    @Test
    fun aPhoneThatMayNotAdjustSeesTheSongAlone() {
        for (level in listOf(AccessLevel.VIEW, AccessLevel.REQUEST)) {
            val card = card(Made.now(), level)
            assertEquals("Paper Lanterns", card.now.title)
            assertEquals("now-singer-for Ana", card.now.singer)
            assertNull(card.key)
            assertNull(card.tempo)
            assertNull(card.volume)
            assertNull(card.melody)
            assertNull(card.demo)
        }
        assertNull(Made.now().transport(Made.offers(AccessLevel.QUEUE), Wording(Keys)))
    }

    @Test
    fun eachControlSaysWhyItIsRefused() {
        val card = card(Made.now(hint = "This song has none."), AccessLevel.QUEUE)
        assertEquals("This song has none.", card.key?.unavailable)
        assertEquals("This song has none.", card.tempo?.unavailable)
        assertEquals("This song has none.", card.melody?.unavailable)
        assertEquals("the volume is the machine's, and always works", 80, card.volume?.value)
        assertNull(card.noSong)
    }

    @Test
    fun theDemoIsOfferedWhenNothingPlays() {
        assertNull(card(Made.now(), AccessLevel.CONTROL).demo)
        assertNull("a phone that may not use the transport", card(Made.now(""), AccessLevel.QUEUE).demo)
        assertNotNull(card(Made.now(""), AccessLevel.CONTROL).demo?.unavailable)
        assertNotNull(card(Made.now("", canStartDemo = true), AccessLevel.CONTROL).demo)
        assertNull(card(Made.now("", canStartDemo = true), AccessLevel.CONTROL).demo?.unavailable)
    }
}
