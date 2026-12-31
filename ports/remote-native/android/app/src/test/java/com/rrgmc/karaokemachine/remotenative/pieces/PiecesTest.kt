package com.rrgmc.karaokemachine.remotenative.pieces

import com.rrgmc.karaokemachine.remotenative.theme.LightPalette
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PiecesTest {
    @Test
    fun `a song says what it has and skips what it lacks`() {
        val song = Song(
            "Rua Sem Fim", "Banda Maré Alta", "#2044", "3:52", listOf("Português", "samba"), Singer("Marina", 3u),
        )
        assertEquals("Rua Sem Fim, Banda Maré Alta, 3:52, Marina, Português, samba, #2044", song.spoken)
        assertEquals("Harbor, #12", Song("Harbor", artist = "", number = "#12").spoken)
        assertEquals("", Song("Harbor", artist = "").firstLine)
        assertEquals("Copper Lake", Song("Harbor", "Copper Lake").firstLine)
    }

    @Test
    fun `a queue row says its place first and its wait last`() {
        val entry = QueueEntry("Harbor", 3, "Copper Lake", Singer("Beto", 2u), "~10 min", "Your songs")
        assertEquals("3, Harbor, Copper Lake, Beto, Your songs, ~10 min", entry.spoken)
    }

    @Test
    fun `a singer keeps one color of eight, and a name alone has none`() {
        assertEquals(LightPalette.singer3, Singer("Marina", 3u).color(LightPalette))
        assertEquals(LightPalette.singer3, Singer("Marina", 11u).color(LightPalette))
        assertEquals(LightPalette.singer7, Singer("Marina", ULong.MAX_VALUE).color(LightPalette))
        assertEquals(LightPalette.textDim, Singer("Marina", null).color(LightPalette))
    }

    @Test
    fun `the volume goes in steps of five`() {
        assertEquals(listOf(0, 0, 5, 80, 100), listOf(0f, 2.4f, 2.6f, 81.2f, 100f).map(::volumeLevel))
    }

    @Test
    fun `with no song, restart and stop alone are refused`() {
        val word = Transport.Words("", "")
        val transport = Transport(false, word, word, word, word, word, noSong = "Nothing is playing.")
        assertEquals(
            listOf(PlayerAction.Play, PlayerAction.Restart, PlayerAction.Skip, PlayerAction.Stop),
            transport.items.map { it.action },
        )
        assertEquals(
            listOf(PlayerAction.Restart, PlayerAction.Stop),
            transport.items.filter { it.unavailable != null }.map { it.action },
        )
        assertEquals(PlayerAction.Pause, transport.copy(isPlaying = true).items.first().action)
        assertNull(transport.copy(noSong = null).items.firstOrNull { it.unavailable != null })
    }
}
