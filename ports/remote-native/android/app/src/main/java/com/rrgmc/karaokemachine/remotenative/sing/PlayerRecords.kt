package com.rrgmc.karaokemachine.remotenative.sing

import com.rrgmc.karaokemachine.remotenative.app.PositionRecord
import com.rrgmc.karaokemachine.remotenative.app.Wording
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.core.Offers
import com.rrgmc.karaokemachine.remotenative.pieces.NowPlaying
import com.rrgmc.karaokemachine.remotenative.pieces.Player
import com.rrgmc.karaokemachine.remotenative.pieces.Position
import com.rrgmc.karaokemachine.remotenative.pieces.Transport

// The core's player card, as the pieces that draw it take it.

fun NowCard.nowPlaying(words: Wording) = NowPlaying(
    title = heading,
    artist = playing?.artist,
    singer = playing?.singer?.let { "${words("now-singer-for")} $it" },
    hint = if (playing?.demo == true) words("demo-hint") else null,
    warning = if (playerAway) words("error-player-offline") else null,
)

private fun NowCard.noSong(words: Wording) = if (playing == null) words("error-nothing-playing") else null

fun NowCard.player(position: PositionRecord, offers: Offers, words: Wording): Player {
    val player = Player(
        nowPlaying(words),
        Position(
            if (position.totalMs > 0) position.elapsedMs.toFloat() / position.totalMs else 0f,
            position.elapsed,
            position.total,
            words("song-position"),
        ),
        demo = if (offersDemo && playing == null && offers.transport) {
            Player.Demo(
                words("nobody-singing"),
                words("play-something"),
                if (canStartDemo) null else words("native-demo-busy"),
            )
        } else {
            null
        },
    )
    if (!offers.adjustTheSong) return player
    return player.copy(
        key = Player.Step(
            words("control-key"),
            key,
            words("control-key-down"),
            words("control-key-up"),
            words("reset"),
            keyHint,
        ),
        tempo = Player.Step(
            words("control-tempo"),
            "$tempoPercent%",
            words("control-slower"),
            words("control-faster"),
            words("reset"),
            tempoHint,
        ),
        volume = Player.Volume(words("control-music"), volumePercent, spoken = words("control-volume")),
        melody = Player.Melody(words("control-melody"), melodyOn, melodyHint),
        noSong = noSong(words),
    )
}

/** None for a phone that may not use it. */
fun NowCard.transport(offers: Offers, words: Wording): Transport? {
    if (!offers.transport) return null
    return Transport(
        isPlaying,
        play = Transport.Words(words("transport-play"), words("transport-play")),
        pause = Transport.Words(words("transport-pause"), words("transport-pause")),
        restart = Transport.Words(words("transport-restart-short"), words("transport-restart")),
        skip = Transport.Words(words("transport-skip-short"), words("transport-skip")),
        stop = Transport.Words(words("transport-stop"), words("transport-stop")),
        noSong = noSong(words),
    )
}
