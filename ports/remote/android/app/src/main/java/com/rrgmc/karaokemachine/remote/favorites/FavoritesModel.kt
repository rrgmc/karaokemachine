package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import kotlinx.coroutines.launch

/** What a song's row opens about the favorites, and the backup. The store holds it, so a rotation loses nothing. */
@Stable
class FavoritesModel(private val store: RemoteStore) {
    /** A song that somebody wants to take out of the folder that lists it, until the question is answered. */
    class Unfiling(val song: Int, val folder: Long, val question: String)

    /** The folders for one song, while they are open. */
    var filing by mutableStateOf<FilingModel?>(null)
        private set
    var unfiling by mutableStateOf<Unfiling?>(null)
        private set
    val backup = BackupModel(store)

    /** The star was pressed. */
    fun file(song: SongRecord) {
        val model = FilingModel(song.number, store)
        filing = model
        store.scope.launch { model.open() }
    }

    fun closeFiling() {
        filing?.closed()
        filing = null
    }

    fun askToRemove(song: SongRecord, folder: Long) {
        val question = store.session?.removeFavoriteQuestion(song.title) ?: return
        unfiling = Unfiling(song.number, folder, question)
    }

    fun keep() {
        unfiling = null
    }

    suspend fun remove() {
        val asked = unfiling ?: return
        unfiling = null
        val answer = store.ask { it.removeFavorite(asked.folder, asked.song) } ?: return
        store.say(answer.said)
        if (answer.done) store.songsChanged()
    }
}
