package com.rrgmc.karaokemachine.remotenative.songs

import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.core.Browse
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.BrowseRequest
import com.rrgmc.karaokemachine.remotenative.core.ListPlace
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.yield
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A list of songs, and the place in it that the Songs tab returns to. */
class ListTest {
    /** Holds each question until the test answers it. */
    private class Desk {
        val asked = mutableListOf<BrowseRequest>()
        private val waiting = ArrayDeque<CompletableDeferred<Browse>>()

        suspend fun read(request: BrowseRequest): Browse {
            asked += request
            return CompletableDeferred<Browse>().also(waiting::add).await()
        }

        suspend fun answer(vararg titles: String, more: Boolean = false) {
            waiting.removeFirst().complete(page(*titles, more = more))
            settle()
        }

        suspend fun fail() {
            waiting.removeFirst().completeExceptionally(IllegalStateException("Broken."))
            settle()
        }

        suspend fun questions(count: Int) {
            eventually("$count questions") { asked.size >= count }
            settle()
            assertEquals(count, asked.size)
        }

        /** Everything that can run now has run. */
        private suspend fun settle() = repeat(10) { yield() }
    }

    private val desk = Desk()

    private fun CoroutineScope.list() =
        BrowseList(BrowseMode.SONGS, scope = this, sentence = { it.message.orEmpty() }, read = desk::read)

    @Test
    fun anOlderAnswerNeverReplacesANewerOne() = onMain {
        val list = list()
        list.narrow { it.copy(text = "l") }
        desk.questions(1)
        list.narrow { it.copy(text = "la") }
        list.narrow { it.copy(text = "lan") }
        desk.questions(1)
        desk.answer("Lighthouse")
        desk.questions(2)
        assertTrue("the answer to an old question is dropped", list.songs.isEmpty())
        assertEquals("and what was typed in between is never asked", "lan", desk.asked[1].text)
        desk.answer("Paper Lanterns")
        assertEquals(listOf("Paper Lanterns"), list.songs.map { it.title })
    }

    @Test
    fun theRowsStayUntilTheAnswerComes() = onMain {
        val list = list()
        list.start()
        desk.questions(1)
        desk.answer("One", "Two")
        list.narrow { it.copy(language = "pt") }
        desk.questions(2)
        assertEquals(2, list.count)
        desk.answer()
        assertEquals(0, list.count)
    }

    @Test
    fun theNextPageIsAddedOnce() = onMain {
        val list = list()
        list.start()
        desk.questions(1)
        desk.answer("One", "Two", more = true)
        list.more()
        list.more()
        desk.questions(2)
        assertEquals(2, desk.asked[1].offset)
        desk.answer("Three")
        assertEquals(listOf("One", "Two", "Three"), list.songs.map { it.title })
        list.more()
        desk.questions(2)
    }

    @Test
    fun aPageOfAnOldListIsDropped() = onMain {
        val list = list()
        list.start()
        desk.questions(1)
        desk.answer("One", more = true)
        list.more()
        desk.questions(2)
        list.narrow { it.copy(tags = listOf("samba")) }
        desk.questions(3)
        desk.answer("Two")
        desk.answer("Rua Sem Fim")
        assertEquals(listOf("Rua Sem Fim"), list.songs.map { it.title })
    }

    @Test
    fun aFailureKeepsTheRowsAndSaysWhy() = onMain {
        val list = list()
        list.start()
        desk.questions(1)
        desk.answer("One", more = true)
        list.more()
        desk.questions(2)
        desk.fail()
        assertEquals("Broken.", list.failure)
        assertEquals(1, list.count)
        list.more()
        desk.questions(3)
        desk.answer("Two")
        assertNull(list.failure)
        assertEquals(2, list.count)
    }

    @Test
    fun songsReadAgainReachAsFarAsBefore() = onMain {
        val list = list()
        list.start()
        desk.questions(1)
        desk.answer("One", "Two", "Three")
        list.scroll.requestScrollToItem(3)
        list.again()
        desk.questions(2)
        assertEquals(3, desk.asked[1].count)
        desk.answer("One", "Two")
        assertEquals("the row is gone, so the list is at its top", 0, list.scroll.firstVisibleItemIndex)
    }

    @Test
    fun anotherModeKeepsTheSearchAndDropsTheLetter() = onMain {
        val list = list()
        list.narrow { it.copy(text = "sol", initial = "S") }
        list.show(BrowseMode.ARTISTS)
        assertEquals(BrowseRequest(BrowseMode.ARTISTS, "sol"), list.request)
        desk.questions(1)
        desk.answer()
    }

    // -- The place -------------------------------------------------------------------------------

    @Test
    fun theTabOpensWhereItWasLeft() = onMain {
        val session = FakeSession(Keys)
        session.startingPlace = ListPlace(BrowseRequest(BrowseMode.SONGS, "lan", "en", count = 100), 70)
        val rows = (1..100).map { Made.song(it, "Song $it") }
        session.reader = { Made.browse(rows.take(it.count)) }
        val model = SongsModel(opened(session))
        model.start()
        eventually("the rows down to it") { model.list.count == 100 }
        assertEquals("lan", model.list.filters.text)
        assertEquals(70, model.list.row)
    }

    @Test
    fun anOpenArtistIsAPlaceToo() = onMain {
        val session = FakeSession(Keys)
        session.startingPlace = ListPlace(BrowseRequest(BrowseMode.ARTISTS, artist = "Copper Lake", count = 50), 0)
        val model = SongsModel(opened(session))
        model.start()
        assertEquals("Copper Lake", model.artist?.artist)
        assertEquals("the way back leads to the artists", BrowseMode.ARTISTS, model.list.mode)
        model.keepPlace()
        assertEquals("Copper Lake", session.places.last().request.artist)
        model.close()
        model.list.scroll.requestScrollToItem(4)
        model.keepPlace()
        assertNull(session.places.last().request.artist)
        assertEquals(3, session.places.last().row)
    }

    private companion object {
        fun page(vararg titles: String, more: Boolean) =
            Made.browse(titles.mapIndexed { index, title -> Made.song(index + 1, title) }, more)
    }
}
