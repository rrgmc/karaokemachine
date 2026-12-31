package com.rrgmc.karaokemachine.remotenative.machine

import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.FoundMachine
import com.rrgmc.karaokemachine.remotenative.core.MachineAnswer
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.delay
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Choosing a machine, on the first start and on the Setup screen. */
class MachineTest {
    private val garage = FoundMachine("http://192.168.1.6:8177", "Garage")
    private val attic = FoundMachine("http://192.168.1.7:8177", null)
    private val session = FakeSession(Keys)

    private fun answers(said: Said, vararg others: FoundMachine) {
        session.machineAnswer = { MachineAnswer(session.card, others.toList(), said) }
    }

    @Test
    fun severalMachinesAreOfferedAndNoneIsTaken() = onMain {
        val model = opened(session).machine
        session.inSight = listOf(garage)
        model.lookAround()
        assertTrue("the session takes an only machine by itself", model.others.isEmpty())
        session.inSight = listOf(garage, attic)
        model.lookAround()
        assertEquals(listOf(garage, attic), model.others)
    }

    @Test
    fun aStepShowsItsSentenceAndTheOthers() = onMain {
        session.packageList = listOf(Made.volumeOne)
        answers(Said(Tone.GOOD, "Found Garage."), attic)
        val store = opened(session)
        store.machine.search()
        eventually("the others") { store.machine.others == listOf(attic) }
        assertEquals("Found Garage.", store.notice?.text)
        assertNull(store.machine.work)
    }

    @Test
    fun aFirstCopyThatFailedIsTriedWhenTheMachineAnswers() = onMain {
        var copies = 0
        session.machineAnswer = {
            copies += 1
            MachineAnswer(session.card, emptyList(), Said(Tone.GOOD, "Copied."))
        }
        opened(session)
        session.tell(Update.Copying(CopyProgress.Failed(Said(Tone.BAD, "Not reachable."))))
        session.tell(Update.Connection(Made.gone))
        assertEquals(0, copies)
        session.tell(Update.Connection(Made.home))
        eventually("copied") { copies == 1 }
        // One that fails while the machine is there waits for the person.
        session.tell(Update.Copying(CopyProgress.Failed(Said(Tone.BAD, "Not now."))))
        session.tell(Update.Connection(Made.home))
        delay(20)
        assertEquals(1, copies)
    }

    @Test
    fun anAddressThatNobodyAnswersStaysInItsBox() = onMain {
        answers(Said(Tone.INFO, "Not yet."))
        val store = opened(session)
        val model = store.machine
        model.address = "192.168.1.9"
        model.connect()
        eventually("an answer") { model.card != null && model.work == null }
        assertEquals("192.168.1.9", model.address)
        assertNull("the first start says it itself", store.notice)
        session.held = Made.home
        model.connect()
        eventually("the box is empty") { model.address == "" }
    }

    @Test
    fun anAddressThatIsAskedForDuringASearchComesAfterIt() = onMain {
        val steps = mutableListOf<String>()
        val found = CompletableDeferred<Unit>()
        val busy = object : FakeSession(Keys) {
            override suspend fun search(): MachineAnswer {
                found.await()
                steps += "searched"
                return answer
            }
            override suspend fun connect(address: String): MachineAnswer {
                steps += address
                return answer
            }
            private val answer get() = MachineAnswer(card, emptyList(), Said(Tone.INFO, "Not yet."))
        }
        val model = opened(busy).machine
        model.search()
        eventually("the search runs") { model.work == MachineModel.Work.Searching }
        model.address = "192.168.1.8"
        model.connect()
        assertTrue("the button turns at once", model.isConnecting)
        // Pressed again, with a better address.
        model.address = "192.168.1.9"
        model.connect()
        found.complete(Unit)
        eventually("both are done") { !model.isConnecting && model.work == null }
        assertEquals(listOf("searched", "192.168.1.9"), steps)
    }
}
