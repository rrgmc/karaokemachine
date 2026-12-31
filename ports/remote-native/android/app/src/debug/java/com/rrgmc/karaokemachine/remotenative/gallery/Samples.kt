package com.rrgmc.karaokemachine.remotenative.gallery

import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.Encoder
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.pieces.NowPlaying
import com.rrgmc.karaokemachine.remotenative.pieces.Position
import com.rrgmc.karaokemachine.remotenative.pieces.QrCode
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.pieces.SongRowLabels
import com.rrgmc.karaokemachine.remotenative.pieces.Transport

/**
 * Words for the samples, the same as in the Apple project. The songs are invented. The app's own words
 * come from the Rust catalogs.
 */
internal object Samples {
    const val LONG_TITLE = "Quando a Chuva Voltar Pela Janela da Cozinha e Molhar Todas as Partituras"
    const val LONG_ARTIST = "Orquestra Popular dos Amigos do Bairro de Cima"
    const val MORE = "More actions"

    val songLabels = SongRowLabels(
        queue = "Add to the queue",
        favorite = "Add to favorites",
        favorited = "In a favorites folder",
        more = MORE,
    )

    val songActions = listOf(
        RowAction("Play next", R.drawable.icon_up) {},
        RowAction("Tocar agora", R.drawable.icon_play, unavailable = "A máquina não está acessível.") {},
        RowAction("Add with no singer", R.drawable.icon_plus_ring) {},
        RowAction("Find it on YouTube", R.drawable.icon_youtube) {},
        RowAction("Remove from this folder", R.drawable.icon_close, isDestructive = true) {},
    )

    val queueActions = listOf(
        RowAction("Move up", R.drawable.icon_up) {},
        RowAction("Move down", R.drawable.icon_down) {},
        RowAction("Remover", R.drawable.icon_close, isDestructive = true) {},
    )

    val playing = NowPlaying("Paper Lanterns", "The Tin Sparrows", "for Nina")
    val playingLong = NowPlaying(LONG_TITLE, LONG_ARTIST, "para Maria Eduarda da Conceição")
    val position = Position(0.32f, "1:12", "3:43", "How much has played")

    fun transport(isPlaying: Boolean, noSong: String? = null) = Transport(
        isPlaying,
        play = Transport.Words("Play", "Play"),
        pause = Transport.Words("Pause", "Pause"),
        restart = Transport.Words("Restart", "Restart the song"),
        skip = Transport.Words("Skip", "Skip to the next song"),
        stop = Transport.Words("Stop", "Stop"),
        noSong = noSong,
    )

    val transportPortuguese = Transport(
        isPlaying = true,
        play = Transport.Words("Tocar", "Tocar"),
        pause = Transport.Words("Pausar", "Pausar"),
        restart = Transport.Words("Reiniciar", "Reiniciar a música"),
        skip = Transport.Words("Pular", "Pular para a próxima"),
        stop = Transport.Words("Parar", "Parar"),
    )

    /** A code for a sample. The app's own come from the Rust core. */
    fun qrCode(text: String): QrCode {
        val code = Encoder.encode(text, ErrorCorrectionLevel.L).matrix
        return QrCode(code.width, List(code.width * code.width) { code[it % code.width, it / code.width].toInt() == 1 })
    }
}
