package com.rrgmc.karaokemachine.remotenative.songs

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.core.ArtistRow
import com.rrgmc.karaokemachine.remotenative.core.Browse
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.BrowseRequest
import com.rrgmc.karaokemachine.remotenative.core.FolderRow
import com.rrgmc.karaokemachine.remotenative.core.ListPlace
import com.rrgmc.karaokemachine.remotenative.core.Rows
import com.rrgmc.karaokemachine.remotenative.pieces.TopScroll
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/**
 * One list of songs, artists or folders: its filters, the rows read so far, and the row at the top.
 *
 * **A newer request always wins.** One question is out at a time. When its answer comes and the filters
 * have changed since, the answer is dropped and the newest question is asked. So a list never shows an
 * older answer over a newer one, and a fast typist never builds up a line of questions.
 */
@Stable
class BrowseList(
    mode: BrowseMode,
    val artist: String? = null,
    val folder: Long? = null,
    private val scope: CoroutineScope,
    private val sentence: (Throwable) -> String,
    private val read: suspend (BrowseRequest) -> Browse,
) {
    data class Filters(
        val text: String = "",
        val language: String? = null,
        val tags: List<String> = emptyList(),
        val initial: String? = null,
    )

    var mode by mutableStateOf(mode)
        private set
    var filters by mutableStateOf(Filters())
        private set
    var songs by mutableStateOf<List<SongRecord>>(emptyList())
        private set
    var artists by mutableStateOf<List<ArtistRow>>(emptyList())
        private set

    var folders by mutableStateOf<List<FolderRow>>(emptyList())
        private set

    /** The newest answer, for what stands around the rows: the choices, the count and the empty text. */
    var page by mutableStateOf<Browse?>(null)
        private set

    /** Why the last question failed. The rows read before it are still there. */
    var failure by mutableStateOf<String?>(null)
        private set

    /** Where the list is scrolled to. What is said above the first row is one item, so row 0 is item 1. */
    val scroll = LazyListState()

    /** How much of what stands above the list is scrolled away, in a window with no room for it. */
    val top = TopScroll()

    /** Counts the questions, so that an answer knows whether it is still wanted. */
    private var turn = 0
    private var wanted: Question? = null
    private var isReading = false
    private var isReadingOn = false

    /** How many rows to ask for, and the row to go to when they are there. */
    private class Question(val rows: Int, val row: Int?)

    val count: Int get() = songs.size + artists.size + folders.size

    /** Whether the rows are songs, and not artists or folders. */
    val isOfSongs: Boolean get() = mode == BrowseMode.SONGS || artist != null || folder != null

    /** Whether the folder that this lists is gone. The core then answers with every folder. */
    val isGone: Boolean get() = folder != null && page != null && page?.folderName == null

    /** The row to return to: the first one on the screen. */
    val row: Int get() = (scroll.firstVisibleItemIndex - 1).coerceAtLeast(0)

    /** The question for the first rows of the list as it is narrowed now. */
    val request: BrowseRequest
        get() = BrowseRequest(
            mode = mode,
            text = filters.text,
            language = filters.language,
            tags = filters.tags,
            initial = filters.initial,
            artist = artist,
            folder = folder,
        )

    /** Goes to the first row, with everything that stands above it. */
    fun toTop() {
        top.show()
        scroll.requestScrollToItem(0)
    }

    // -- Changing the list -----------------------------------------------------------------------

    fun narrow(change: (Filters) -> Filters) {
        val changed = change(filters)
        if (changed == filters) return
        filters = changed
        toTop()
        ask()
    }

    /** Shows songs, artists or folders. The letter goes, and the rest of the filters stay. */
    fun show(mode: BrowseMode) {
        if (mode == this.mode) return
        this.mode = mode
        filters = filters.copy(initial = null)
        toTop()
        ask()
    }

    /** Reads the first rows, if nothing was read yet. */
    fun start() {
        if (page == null && !isReading) ask()
    }

    /** Reads the rows again that are there now, because the songs changed. */
    fun again() = ask(count)

    /** Goes back to where somebody was. The rows down to it are read at once. */
    fun restore(place: ListPlace) {
        mode = place.request.mode
        filters = with(place.request) { Filters(text, language, tags, initial) }
        ask(place.request.count, place.row)
    }

    // -- Reading ---------------------------------------------------------------------------------

    private fun ask(rows: Int = 0, row: Int? = null) {
        turn += 1
        wanted = Question(rows, row)
        if (isReading) return
        isReading = true
        scope.launch {
            try {
                answerNewest()
            } finally {
                isReading = false
            }
        }
    }

    private suspend fun answerNewest() {
        while (true) {
            val question = wanted ?: return
            wanted = null
            val mine = turn
            try {
                val answer = read(request.copy(count = question.rows))
                if (mine != turn) continue
                failure = null
                songs = emptyList()
                artists = emptyList()
                folders = emptyList()
                take(answer)
                when {
                    // The first row is the top of the list, with everything above it.
                    question.row != null && question.row in 1..<count -> scroll.requestScrollToItem(question.row + 1)
                    row >= count -> scroll.requestScrollToItem(0)
                }
            } catch (stopped: CancellationException) {
                throw stopped
            } catch (error: Exception) {
                if (mine == turn) failure = sentence(error)
            }
        }
    }

    /** Reads the next page, when the rows near the end appear. */
    fun more() {
        if (page?.more != true || isReadingOn || isReading) return
        isReadingOn = true
        val mine = turn
        scope.launch {
            try {
                val answer = read(request.copy(offset = count))
                if (mine == turn) {
                    failure = null
                    take(answer)
                }
            } catch (stopped: CancellationException) {
                throw stopped
            } catch (error: Exception) {
                if (mine == turn) failure = sentence(error)
            } finally {
                isReadingOn = false
            }
        }
    }

    private fun take(answer: Browse) {
        page = answer
        when (val rows = answer.rows) {
            is Rows.Songs -> songs += rows.songs
            is Rows.Artists -> artists += rows.artists
            is Rows.Folders -> folders += rows.folders
        }
    }
}
