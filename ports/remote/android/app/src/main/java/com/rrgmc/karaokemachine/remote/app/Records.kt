package com.rrgmc.karaokemachine.remotenative.app

import com.rrgmc.karaokemachine.remotenative.core.Offers
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.pieces.Notice

// The rows of the Rust core whose names the pieces have too. In the screens, the plain name is the
// piece.
typealias SongRecord = com.rrgmc.karaokemachine.remotenative.core.SongRow
typealias QueueRecord = com.rrgmc.karaokemachine.remotenative.core.QueueRow
typealias FolderPickerRecord = com.rrgmc.karaokemachine.remotenative.core.FolderPicker
typealias PositionRecord = com.rrgmc.karaokemachine.remotenative.core.Position
typealias MachineConnection = com.rrgmc.karaokemachine.remotenative.core.Connection

/** What the core said, as a snackbar. */
fun Said.asNotice() = Notice(
    text,
    when (tone) {
        Tone.GOOD -> Notice.Level.Good
        Tone.INFO -> Notice.Level.Plain
        Tone.WARN -> Notice.Level.Now
        Tone.BAD -> Notice.Level.Alert
    },
)

/** A phone that has not heard from a machine yet. */
val NoOffers = Offers(
    askForSongs = false,
    addWithoutASinger = false,
    adjustTheSong = false,
    interrupt = false,
    changeTheQueue = false,
    transport = false,
    runTheNight = false,
)

/** A machine's address as a person writes it, with no `http://`. */
val String.withoutScheme: String get() = removePrefix("http://")

val MachineConnection.place: String? get() = address?.withoutScheme
