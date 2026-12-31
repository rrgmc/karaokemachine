package com.rrgmc.karaokemachine.remotenative.stage

import com.rrgmc.karaokemachine.remotenative.app.PositionRecord
import com.rrgmc.karaokemachine.remotenative.app.QueueRecord
import com.rrgmc.karaokemachine.remotenative.core.AccessLevel
import com.rrgmc.karaokemachine.remotenative.core.AccessState
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.core.Offers
import com.rrgmc.karaokemachine.remotenative.core.PhoneSinger
import com.rrgmc.karaokemachine.remotenative.core.PhoneSingers
import com.rrgmc.karaokemachine.remotenative.core.Playing

// What a machine tells about singing, for `FakeSession`.

fun Made.offers(level: AccessLevel): Offers {
    val control = level == AccessLevel.CONTROL || level == AccessLevel.HOST
    val queue = control || level == AccessLevel.QUEUE
    return Offers(
        askForSongs = level != AccessLevel.VIEW,
        addWithoutASinger = queue,
        adjustTheSong = queue,
        interrupt = control,
        changeTheQueue = control,
        transport = control,
        runTheNight = level == AccessLevel.HOST,
    )
}

fun Made.access(level: AccessLevel) = AccessState(level, "", level, offers(level), true)

/** A song that is played, or a machine at rest with an empty [title]. */
fun Made.now(
    title: String = "Paper Lanterns",
    key: String = "0",
    tempo: Int = 100,
    melody: Boolean = true,
    hint: String? = null,
    canStartDemo: Boolean = false,
): NowCard {
    val isPlaying = title.isNotEmpty()
    return NowCard(
        playing = if (isPlaying) Playing(title, "The Tin Sparrows", "Ana", false) else null,
        heading = title.ifEmpty { "Nothing playing" },
        position = PositionRecord(
            "1:00", "3:44", if (isPlaying) 60_000 else 0, if (isPlaying) 224_000 else 0,
        ),
        isPlaying = isPlaying,
        online = true,
        playerAway = false,
        offersDemo = true,
        canStartDemo = canStartDemo,
        key = key,
        canChangeKey = hint == null,
        keyHint = hint,
        tempoPercent = tempo,
        canChangeTempo = hint == null,
        tempoHint = hint,
        melodyOn = melody,
        canSwitchMelody = hint == null,
        melodyHint = hint,
        volumePercent = 80,
    )
}

/** A queue of these titles, whose entries are numbered from 10. */
fun Made.queue(vararg titles: String) = titles.mapIndexed { index, title ->
    QueueRecord(
        id = index + 10L,
        place = index + 1,
        title = title,
        artist = "The Tin Sparrows",
        singer = "Ana",
        singerId = 1,
        singerColor = 1,
        wait = "~${index * 4} min",
        canMoveUp = index > 0,
        canMoveDown = index < titles.size - 1,
        canRemove = true,
    )
}

fun Made.singers(vararg names: String, current: Long = 1) = PhoneSingers(
    names.mapIndexed { index, name -> PhoneSinger(index + 1L, name, index + 1L == current, index + 1) },
    names.getOrElse(current.toInt() - 1) { "" },
)
