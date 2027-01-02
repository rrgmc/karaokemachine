package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.CodePicture
import com.rrgmc.karaokemachine.remotenative.core.CodeReading
import com.rrgmc.karaokemachine.remotenative.core.FolderCode
import com.rrgmc.karaokemachine.remotenative.core.MergeAnswer
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import com.rrgmc.karaokemachine.remotenative.pieces.QrCode
import kotlin.coroutines.cancellation.CancellationException

/**
 * Handing one folder to another device as a code, or taking one in.
 *
 * The folder is settled before this opens, so no step asks for it. The merge only adds songs, and reading
 * a code twice changes nothing. So nothing here can be undone, and nothing needs to be.
 */
@Stable
class ShareModel(val folder: Long, val name: String, private val store: RemoteStore) {
    enum class Step { Start, Send, Receive, Confirm, Done }

    /** A code that was read, and what it holds. */
    data class Reading(val code: String, val name: String?, val count: String, val mismatch: String?)

    data class Merged(val outcome: String, val leftOut: String?)

    /** The way to the step on the screen, which is the last one. */
    var steps by mutableStateOf(listOf(Step.Start))
        private set
    var code by mutableStateOf<FolderCode?>(null)
        private set
    var reading by mutableStateOf<Reading?>(null)
        private set
    var merged by mutableStateOf<Merged?>(null)
        private set

    /** Why the last code was refused. */
    var problem by mutableStateOf<String?>(null)
        private set

    /** Whether the way for whoever cannot scan is open: the digits, or the box for them. */
    var isTyping by mutableStateOf(false)

    /** What is in that box. */
    var typed by mutableStateOf("")
    private var isWorking = false

    fun open(step: Step) = go(steps + step)

    /** Answers false on the first step, where the way back leads out. */
    fun back(): Boolean {
        if (steps.size == 1) return false
        go(steps.dropLast(1))
        return true
    }

    fun scanAnother() = go(listOf(Step.Start, Step.Receive))

    private fun go(way: List<Step>) {
        steps = way
        problem = null
        isTyping = false
        typed = ""
    }

    /** Makes the code, from what the folder holds now. */
    suspend fun makeCode() = work { session ->
        code = session.folderCode(folder)
        // With no picture, the digits are the only way.
        if ((code as? FolderCode.Ready)?.picture == null) isTyping = true
    }

    /** Looks at a code, from the camera or typed, and writes nothing. */
    suspend fun read(text: String) = work { session ->
        val code = text.trim()
        when (val answer = session.readCode(folder, code)) {
            // Only for the step that asked: somebody may have gone back, or be reading what came before.
            is CodeReading.Folder -> if (steps.last() == Step.Receive) {
                reading = Reading(code, answer.name, answer.count, answer.mismatch)
                open(Step.Confirm)
            }
            is CodeReading.Refused -> problem = answer.why
        }
    }

    /** Adds the songs that the code holds to the folder. */
    suspend fun merge() {
        val reading = reading ?: return
        work { session ->
            when (val answer = session.mergeCode(folder, reading.code)) {
                is MergeAnswer.Merged -> {
                    merged = Merged(answer.outcome, answer.leftOut)
                    // The way back does not lead to a code that was used.
                    go(listOf(Step.Start, Step.Done))
                    store.songsChanged()
                }
                is MergeAnswer.Refused -> problem = answer.why
            }
        }
    }

    private suspend fun work(step: suspend (SessionInterface) -> Unit) {
        val session = store.session ?: return
        if (isWorking) return
        isWorking = true
        problem = null
        try {
            step(session)
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (error: Exception) {
            problem = store.sentence(error).text
        } finally {
            isWorking = false
        }
    }
}

fun CodePicture.asQrCode() = QrCode(side, modules.map { it == 1.toByte() })
