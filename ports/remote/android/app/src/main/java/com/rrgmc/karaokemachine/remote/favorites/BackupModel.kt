package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.BackupContents
import com.rrgmc.karaokemachine.remotenative.core.BackupFile
import com.rrgmc.karaokemachine.remotenative.core.RestoreAnswer
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.Tone
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withContext

/** The favorites as one file: saving it, and reading one back. */
@Stable
class BackupModel(private val store: RemoteStore) {
    enum class Step { Choices, Restore, Done }

    /** What Android's own screen for files is asked. */
    sealed interface Question {
        /** Where a file with this name goes. */
        data class WhereTo(val name: String) : Question
        data object WhichOne : Question
    }

    /** [notes] say what was not added, and what would bring it, a sentence to a line. */
    data class Restored(val added: String, val detail: String, val notes: List<String>)

    /** The way to the step on the screen, inside Setup. */
    var steps by mutableStateOf(emptyList<Step>())
        private set
    var contents by mutableStateOf<BackupContents?>(null)
        private set
    var question by mutableStateOf<Question?>(null)
        private set
    var restored by mutableStateOf<Restored?>(null)
        private set

    /** Why the last file was refused. */
    var problem by mutableStateOf<String?>(null)
        private set

    /** Whether the box for a pasted backup is open, and what is in it. */
    var isPasting by mutableStateOf(false)
    var pasted by mutableStateOf("")
    private var isWorking = false

    fun open(step: Step) = go(steps + step)

    fun back() = go(steps.dropLast(1))

    fun close() = go(emptyList())

    private fun go(way: List<Step>) {
        steps = way
        problem = null
        isPasting = false
        pasted = ""
    }

    /** Reads what a backup would hold now. */
    suspend fun look() {
        contents = store.ask { it.backupContents() }
    }

    /** Asks where the file goes. Its name has the day in it. */
    suspend fun askWhereTo() {
        question = write()?.let { Question.WhereTo(it.name) }
    }

    fun askWhichOne() {
        question = Question.WhichOne
    }

    /** Android's screen is open now. */
    fun asked() {
        question = null
    }

    /** The file's name and text, from what the favorites are now. */
    suspend fun write(): BackupFile? = store.ask { it.writeBackup() }

    /** Writes the file where somebody chose. */
    suspend fun save(open: () -> OutputStream?) {
        waitForSession()
        val text = write()?.text ?: return
        val isWritten = withContext(Dispatchers.IO) {
            reaching { open()?.use { it.write(text.encodeToByteArray()) } } != null
        }
        val words = store.words
        store.say(
            if (isWritten) Said(Tone.GOOD, words("native-backup-saved")) else Said(Tone.BAD, words("error-failed")),
        )
    }

    /** Reads a file that somebody chose, wherever it is. */
    suspend fun restoreFrom(open: () -> InputStream?) {
        waitForSession()
        // A little more than the core takes. A film chosen by mistake is then refused and not read.
        val text = withContext(Dispatchers.IO) { reaching { open()?.use { it.readNBytesOrLess(4 shl 20) } } }
        // Android may have ended the app in the meantime, and the answer belongs to this step.
        if (steps.lastOrNull() != Step.Restore) go(listOf(Step.Choices, Step.Restore))
        // Empty for a file that cannot be read, and the core has a sentence for that.
        restore(text?.decodeToString().orEmpty())
    }

    suspend fun restore(text: String) {
        val session = store.session ?: return
        if (isWorking) return
        isWorking = true
        problem = null
        try {
            when (val answer = session.restoreBackup(text)) {
                is RestoreAnswer.Restored -> {
                    val notes = listOfNotNull(answer.leftOut) + answer.unplaced +
                        listOfNotNull(answer.unreadable, answer.formatNote)
                    restored = Restored(answer.added, answer.detail, notes)
                    go(listOf(Step.Choices, Step.Done))
                    store.songsChanged()
                }
                is RestoreAnswer.Refused -> problem = answer.why
            }
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (error: Exception) {
            problem = store.sentence(error).text
        } finally {
            isWorking = false
        }
    }

    /** Android may end the app while its own screen is open. It then starts the app again with the answer. */
    private suspend fun waitForSession() {
        snapshotFlow { store.phase }.first { it != RemoteStore.Phase.Opening }
    }

    /** Null for a place that is gone, or that another app does not let this one reach. */
    private fun <Answer> reaching(work: () -> Answer?): Answer? = try {
        work()
    } catch (_: IOException) {
        null
    } catch (_: SecurityException) {
        null
    }
}

/** `InputStream.readNBytes` came with Android 13. */
private fun InputStream.readNBytesOrLess(most: Int): ByteArray {
    val bytes = ByteArray(most)
    var count = 0
    while (count < most) {
        val read = read(bytes, count, most - count)
        if (read < 0) break
        count += read
    }
    return bytes.copyOf(count)
}
