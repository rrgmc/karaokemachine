package com.rrgmc.karaokemachine.remotenative.host

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.core.Tone
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * The Host tab: which half is on the screen, and the form with a singer's name and a song that is searched
 * for. [wait] is how long the song's box is quiet before a search.
 */
@Stable
class HostModel(private val store: RemoteStore, private val wait: Duration = 250.milliseconds) {
    /** The two halves of the tab. One screen with both held too much to read at a glance. */
    enum class Part { Queue, Singers }

    /** The boxes of the form. */
    enum class Box { Name, Song }

    var part by mutableStateOf(Part.Queue)

    /** The name stays between two songs, so a pile of slips for one singer is typed once. */
    var name by mutableStateOf("")

    var text by mutableStateOf("")
        private set

    /** The songs that match, or none before anything was searched for. */
    var found by mutableStateOf<List<SongRecord>?>(null)
        private set
    var isAdding by mutableStateOf(false)
        private set

    /** The box that somebody types in next, until the form has put the keyboard there. */
    var next by mutableStateOf<Box?>(null)

    private var searching: Job? = null

    /** A name that somebody touched. Its song is what follows. */
    fun pick(singer: String) {
        name = singer
        next = Box.Song
    }

    /** Takes a song from the Songs tab. It is the song itself: a search for its title could find another. */
    fun take(song: SongRecord) {
        searching?.cancel()
        part = Part.Singers
        text = song.title
        found = listOf(song)
    }

    fun type(changed: String) {
        if (changed == text) return
        text = changed
        searching?.cancel()
        val wanted = changed.trim()
        if (wanted.isEmpty()) {
            found = null
            return
        }
        searching = store.scope.launch {
            delay(wait)
            store.ask { it.hostSongs(wanted) }?.let { found = it }
        }
    }

    /** Adds a song for the name in the box, which the next song then needs. */
    suspend fun add(number: Int) {
        if (isAdding) return
        isAdding = true
        try {
            val singer = name
            val said = store.ask { it.hostAdd(number, singer) } ?: return
            store.say(said)
            if (said.tone == Tone.GOOD || said.tone == Tone.INFO) {
                type("")
                next = Box.Song
            } else if (singer.isBlank()) {
                next = Box.Name
            }
        } finally {
            isAdding = false
        }
    }
}
