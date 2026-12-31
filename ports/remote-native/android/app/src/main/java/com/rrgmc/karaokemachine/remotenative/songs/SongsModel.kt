package com.rrgmc.karaokemachine.remotenative.songs

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.BrowseRequest
import com.rrgmc.karaokemachine.remotenative.core.FolderRow
import com.rrgmc.karaokemachine.remotenative.core.ListPlace
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.favorites.ShareModel
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.drop

/**
 * The Songs tab: the list of songs, artists or folders, what is open over it, and the place to return to.
 */
@Stable
class SongsModel(private val store: RemoteStore) {
    val list = list(BrowseMode.SONGS)

    /** The songs of the artist or the folder that is open. */
    var opened by mutableStateOf<BrowseList?>(null)
        private set

    /** Handing the open folder to another device, or taking one in. */
    var share by mutableStateOf<ShareModel?>(null)
        private set

    /** Set until the place was read, so that the empty list of a new screen does not overwrite it. */
    private var isStarting = true
    private var songsRead = 0

    /** Goes back to where somebody was in the last two hours, or starts at the top. */
    fun start() {
        if (!isStarting) {
            songsChanged()
            return
        }
        songsRead = store.songsVersion
        store.session?.place()?.let { place ->
            val request = place.request
            if (request.artist != null || request.folder != null) {
                list.show(request.mode)
                opened = list(request.mode, request.artist, request.folder).also { it.restore(place) }
            } else {
                list.restore(place)
            }
        }
        list.start()
        isStarting = false
    }

    fun openArtist(name: String) {
        opened = list(BrowseMode.ARTISTS, name).also(BrowseList::start)
    }

    fun openFolder(folder: FolderRow) {
        opened = list(BrowseMode.FAVORITES, folder = folder.id).also(BrowseList::start)
    }

    fun close() {
        opened = null
        share = null
    }

    /** Shows one of the three lists, with nothing open over it. */
    fun show(mode: BrowseMode) {
        close()
        // Somebody asked for this list, so the place that was kept is not wanted.
        if (isStarting) songsRead = store.songsVersion
        isStarting = false
        list.show(mode)
        list.start()
    }

    // -- The share of a folder -------------------------------------------------------------------

    fun openShare() {
        val folder = opened?.folder ?: return
        share = ShareModel(folder, opened?.page?.folderName.orEmpty(), store)
    }

    fun shareBack() {
        if (share?.back() == false) share = null
    }

    fun closeShare() {
        share = null
    }

    /** The Songs tab was pressed while it was on the screen. */
    fun home() {
        when {
            share != null -> closeShare()
            opened != null -> close()
            else -> list.scroll.requestScrollToItem(0)
        }
    }

    /** Reads the lists again, when the songs on this device changed since they were read. */
    fun songsChanged() {
        if (isStarting || songsRead == store.songsVersion) return
        songsRead = store.songsVersion
        list.again()
        opened?.again()
    }

    private val place: ListPlace get() = (opened ?: list).let { ListPlace(it.request, it.row) }

    /**
     * Keeps the place a moment after the last change of it, for as long as the screen is there. A list
     * that is being scrolled changes it with every row.
     */
    suspend fun followPlace() = snapshotFlow { place }.drop(1).collectLatest {
        delay(400.milliseconds)
        keepPlace()
    }

    suspend fun keepPlace() {
        if (isStarting) return
        val shown = place
        // Not `ask`: a place that could not be kept is not worth a snackbar.
        try {
            store.session?.keepPlace(shown.request, shown.row)
        } catch (_: SessionException) {
        }
    }

    private fun list(mode: BrowseMode, artist: String? = null, folder: Long? = null) = BrowseList(
        mode,
        artist,
        folder,
        store.scope,
        sentence = { store.sentence(it).text },
        // The tabs are drawn only while there is a session.
        read = { request: BrowseRequest -> checkNotNull(store.session).browse(request) },
    )
}
