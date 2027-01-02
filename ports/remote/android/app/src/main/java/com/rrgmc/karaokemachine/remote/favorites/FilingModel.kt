package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.FolderPickerRecord
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.FilingAnswer
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import kotlin.coroutines.cancellation.CancellationException

/** Filing one song: its folders, and what a tap on one does. */
@Stable
class FilingModel(private val number: Int, private val store: RemoteStore) {
    var picker by mutableStateOf<FolderPickerRecord?>(null)
        private set

    /** Why the last step did nothing. */
    var problem by mutableStateOf<String?>(null)
        private set

    /** Whether the list stays open after a tap. */
    var isMany by mutableStateOf(false)

    /** The name of a new folder, as it is typed. */
    var name by mutableStateOf("")

    /** The song is filed, and the list may go. */
    var isDone by mutableStateOf(false)
        private set
    private var isWorking = false
    private var hasChanged = false

    suspend fun open() {
        val session = store.session ?: return
        try {
            picker = session.foldersFor(number)
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (error: Exception) {
            problem = store.sentence(error).text
        }
    }

    suspend fun toggle(folder: Long) = file { it.toggleFavorite(folder, number) }

    /** Makes a folder with the song in it. A name that is refused stays in the box. */
    suspend fun make() = file { session ->
        session.fileInNewFolder(name, number).also { if (it.done) name = "" }
    }

    /**
     * The list is gone. **The rows are read again now and not at each tap**, because a song that leaves
     * the folder on the screen would move the rows under the open list.
     */
    fun closed() {
        if (hasChanged) store.songsChanged()
        hasChanged = false
    }

    private suspend fun file(work: suspend (SessionInterface) -> FilingAnswer) {
        // A second tap on the same folder would take the song out again.
        if (isWorking || isDone) return
        val session = store.session ?: return
        isWorking = true
        try {
            // Not `ask`: the snackbar is behind this list.
            val answer = work(session)
            picker = answer.picker
            problem = if (answer.done) null else answer.said.text
            if (answer.done) {
                hasChanged = true
                store.say(answer.said)
                isDone = !isMany
            }
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (error: Exception) {
            problem = store.sentence(error).text
        } finally {
            isWorking = false
        }
    }
}
