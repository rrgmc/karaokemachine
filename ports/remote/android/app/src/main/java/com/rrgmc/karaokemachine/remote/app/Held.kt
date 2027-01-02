package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

/**
 * Something that the machine tells, held still while somebody is changing it.
 *
 * A press is answered with what the machine then has. An update that left before the press can arrive
 * after that answer, and would put the old value back under a finger. So nothing that is told during a
 * press is shown until the presses are over, and then the newest is.
 */
class Held<Value>(value: Value) {
    var shown by mutableStateOf(value)
        private set
    /** In a box of its own, because the machine can tell that there is nothing. */
    private var told: Told<Value>? = null
    private var presses = 0

    private class Told<Value>(val value: Value)

    /** The machine tells its present state. */
    fun hear(value: Value) {
        if (presses > 0) told = Told(value) else shown = value
    }

    /** A press begins. [expected] is what it leads to, where that is known already. */
    fun press(expected: Value? = null) {
        presses += 1
        if (expected != null) shown = expected
    }

    /** The machine answered a press, with what it has since then. */
    fun answer(value: Value) {
        shown = value
    }

    /** A press is over, and every update that was on its way during it has arrived. */
    fun release() {
        presses -= 1
        if (presses > 0) return
        told?.let { shown = it.value }
        told = null
    }
}
