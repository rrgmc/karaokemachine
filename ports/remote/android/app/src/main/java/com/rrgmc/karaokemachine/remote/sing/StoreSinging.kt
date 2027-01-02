package com.rrgmc.karaokemachine.remotenative.sing

import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.Control
import com.rrgmc.karaokemachine.remotenative.core.NamingAnswer
import com.rrgmc.karaokemachine.remotenative.core.QueueMove
import com.rrgmc.karaokemachine.remotenative.core.SongAction
import com.rrgmc.karaokemachine.remotenative.core.SongAnswer
import com.rrgmc.karaokemachine.remotenative.core.SongMark
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowAnswer
import kotlinx.coroutines.launch

// What a press on a song, on the player or on this phone's singers does. Each says what the machine
// answered.

// -- Adding a song -------------------------------------------------------------------------------

/**
 * Adds a song in one of the four ways. A song that is in the queue already is asked about on its row, and
 * [answerQuestion] sends the same call with [sure].
 */
suspend fun RemoteStore.add(number: Int, action: SongAction = SongAction.ASK, sure: Boolean = false) {
    // A second tap on a row adds nothing twice.
    if (!adding.add(number)) return
    try {
        when (val answer = ask { it.addSong(number, action, sure) }) {
            is SongAnswer.AskAgain -> questions[number] = answer.question
            is SongAnswer.Added -> {
                // A color on a song that the machine never confirmed would claim something nobody knows.
                val level = if (answer.mark == SongMark.SENT) RowAnswer.Level.Plain else RowAnswer.Level.Good
                mark(number, RowAnswer(answer.label, level))
                say(answer.said)
            }
            is SongAnswer.Refused -> say(answer.said)
            null -> {}
        }
    } finally {
        adding.remove(number)
    }
}

fun RemoteStore.answerQuestion(number: Int, isSure: Boolean) {
    questions.remove(number)
    if (isSure) scope.launch { add(number, sure = true) }
}

// -- The player ----------------------------------------------------------------------------------

/** Returns when the machine has answered. The press goes on when the screen that made it is gone. */
suspend fun RemoteStore.press(action: PlayerAction) = scope.launch {
    when (action) {
        PlayerAction.KeyDown -> adjust(Control.KeyDown)
        PlayerAction.KeyUp -> adjust(Control.KeyUp)
        PlayerAction.KeyReset -> adjust(Control.KeyReset)
        PlayerAction.TempoDown -> adjust(Control.TempoDown)
        PlayerAction.TempoUp -> adjust(Control.TempoUp)
        PlayerAction.TempoReset -> adjust(Control.TempoReset)
        is PlayerAction.Volume -> adjust(Control.Volume(action.level))
        is PlayerAction.Melody -> if (now?.melodyOn != action.on) adjust(Control.Melody)
        PlayerAction.Play -> command(Control.Play)
        PlayerAction.Pause -> command(Control.Pause)
        PlayerAction.Restart -> command(Control.Restart)
        PlayerAction.Skip -> command(Control.Skip)
        PlayerAction.Stop -> command(Control.Stop)
        PlayerAction.Demo -> command(Control.Demo)
    }
}.join()

/**
 * The machine obeys these a moment after it answers, so its next update shows the change and the answer
 * does not.
 */
private suspend fun RemoteStore.command(control: Control) {
    ask { it.control(control) }?.said?.let(::say)
}

// -- The queue -----------------------------------------------------------------------------------

/** Moves a song that somebody dragged, from one place to another, both counted from 0. */
fun RemoteStore.dragQueue(from: Int, to: Int) {
    val entry = queue.getOrNull(from) ?: return
    if (to !in queue.indices || to == from) return
    val expected = queue.toMutableList()
        .apply { add(to, removeAt(from)) }
        .mapIndexed { index, row -> row.copy(place = index + 1) }
    scope.launch { change(entry.id, QueueMove.To(to + 1), expected) }
}

/** Takes back a song that a singer of this phone asked for. */
suspend fun RemoteStore.withdraw(request: Long) {
    val answer = ask { it.withdraw(request) } ?: return
    take(Update.MySongs(answer.mine))
    answer.said?.let(::say)
}

// -- Who sings, and what this phone may do -------------------------------------------------------

/** Names the one who is singing. It answers whether the box is done with. */
suspend fun RemoteStore.nameSinger(name: String): Boolean = named(ask { it.nameSinger(name) })

suspend fun RemoteStore.addSinger(name: String): Boolean = named(ask { it.addSinger(name) })

private fun RemoteStore.named(answer: NamingAnswer?): Boolean {
    if (answer == null) return false
    take(Update.Singers(answer.singers))
    say(answer.said)
    return answer.said.tone == Tone.GOOD || answer.said.tone == Tone.INFO
}

suspend fun RemoteStore.chooseSinger(id: Long) {
    ask { it.chooseSinger(id) }?.let { take(Update.Singers(it)) }
}

/**
 * Enters an access code, or forgets the one that was entered with an empty text. It answers whether the
 * code was taken.
 */
suspend fun RemoteStore.enterCode(code: String): Boolean {
    val answer = ask { it.enterCode(code) } ?: return false
    take(Update.Access(answer.access))
    answer.refused?.let(::say)
    return answer.refused == null
}
