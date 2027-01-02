package com.rrgmc.karaokemachine.remotenative.host

import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.HostAnswer
import com.rrgmc.karaokemachine.remotenative.core.RequestChange
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.HostPress
import com.rrgmc.karaokemachine.remotenative.stage.Made
import com.rrgmc.karaokemachine.remotenative.stage.evening
import com.rrgmc.karaokemachine.remotenative.stage.tellAnEvening
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The host's presses, and the form that adds a song for a singer. */
class HostTest {
    private val session = FakeSession(Keys)
    private val waits = RemoteStore.Waits(trying = 20.milliseconds, settling = 30.milliseconds)

    private suspend fun hosting() = opened(session, waits).also { session.tellAnEvening() }

    private val RemoteStore.requests get() = host?.waiting.orEmpty().map { it.id }

    @Test
    fun aDeclinedRequestLeavesAtOnceAndDoesNotComeBack() = onMain {
        val store = hosting()
        val after = Made.evening(waiting = listOf(2))
        session.hosted = { press ->
            assertEquals(HostPress.Request(1, RequestChange.DECLINE), press)
            delay(50)
            HostAnswer(after, null)
        }
        val press = launch { store.decide(1, RequestChange.DECLINE) }
        eventually("it is gone before the machine answers") { store.requests == listOf(2L) }
        // This left the machine before the press.
        session.tell(Update.Host(Made.evening()))
        assertEquals(listOf(2L), store.requests)
        press.join()
        assertEquals(listOf(2L), store.requests)
        session.tell(Update.Host(after))
        eventually("the newest told is right in the end") { store.requests == listOf(2L) }
    }

    @Test
    fun aRefusedPressPutsTheRequestBackAndSaysWhy() = onMain {
        val store = hosting()
        session.hosted = { HostAnswer(Made.evening(), Said(Tone.BAD, "The queue is full.")) }
        store.decide(1, RequestChange.ACCEPT)
        assertEquals(listOf(1L, 2L), store.requests)
        assertEquals("The queue is full.", store.notice?.text)
    }

    @Test
    fun aMachineThatFailsLeavesTheEveningAsItWas() = onMain {
        val store = hosting()
        store.acceptRequests(false)
        assertEquals(true, store.host?.accepting)
    }

    @Test
    fun aMoveToAnotherPhoneSaysWhatTheGuestDoes() = onMain {
        val store = hosting()
        session.hosted = { HostAnswer(Made.evening(), null) }
        store.moveToAnotherPhone(Made.evening().singers.first())
        assertEquals("native-singer-moved", store.notice?.text)
    }

    @Test
    fun theFormKeepsTheNameAndEmptiesTheSong() = onMain {
        val store = hosting()
        val searches = mutableListOf<String>()
        session.hostFound = { text ->
            searches += text
            listOf(Made.song(7, "Found for $text"))
        }
        session.hostAdded = { number, singer -> Said(Tone.GOOD, "Queued $number for $singer.") }
        val form = HostModel(store, wait = 5.milliseconds)
        form.pick("Otto")
        form.type("lan")
        form.type("lantern")
        eventually("found") { form.found != null }
        assertEquals("one search, for the whole of the text", listOf("lantern"), searches)
        form.add(7)
        assertEquals("Queued 7 for Otto.", store.notice?.text)
        assertEquals("Otto", form.name)
        assertEquals("", form.text)
        assertNull(form.found)
        assertEquals(HostModel.Box.Song, form.next)
    }

    @Test
    fun aRefusedAddKeepsTheSongAndAsksForTheName() = onMain {
        val store = hosting()
        session.hostFound = { listOf(Made.song(7, "Lantern")) }
        session.hostAdded = { _, _ -> Said(Tone.WARN, "Type the singer's name first.") }
        val form = HostModel(store, wait = 5.milliseconds)
        form.type("lantern")
        eventually("found") { form.found != null }
        form.add(7)
        assertEquals("lantern", form.text)
        assertEquals(1, form.found?.size)
        assertEquals(HostModel.Box.Name, form.next)
    }

    @Test
    fun aSongFromTheSongsTabIsNotSearchedForAgain() = onMain {
        val store = hosting()
        session.hostFound = { emptyList() }
        store.addForSinger(Made.song(9, "Lantern"))
        val form = store.hosting
        assertEquals(AppTab.Host, store.tab)
        assertEquals(HostModel.Part.Singers, form.part)
        delay(300)
        assertEquals(listOf(9), form.found?.map(SongRecord::number))
        form.type("Lanter")
        eventually("another text is searched for") { form.found?.isEmpty() == true }
    }
}
