import com.rrgmc.karaokemachine.remotenative.core.AccessLevel
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.BrowseRequest
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.FaultKind
import com.rrgmc.karaokemachine.remotenative.core.QueueRow
import com.rrgmc.karaokemachine.remotenative.core.Rows
import com.rrgmc.karaokemachine.remotenative.core.Session
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.core.SessionListener
import com.rrgmc.karaokemachine.remotenative.core.SongAction
import com.rrgmc.karaokemachine.remotenative.core.SongAnswer
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.WordValue
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.core.licenses
import java.nio.file.Files
import java.util.concurrent.Executors
import kotlin.test.Test
import kotlin.test.assertContains
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertIs
import kotlin.test.assertTrue
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout

/** An app's first minutes, in Kotlin. `task test:remote-native:kotlin` runs it on a desktop. */
class SessionTest {
    data class Screen(
        val online: Boolean = false,
        val songs: Int = 0,
        val queue: List<QueueRow> = emptyList(),
        val level: AccessLevel? = null,
    )

    /** What a view model is: told one update at a time, on the one thread that draws. */
    class Store : SessionListener, AutoCloseable {
        val screen = MutableStateFlow(Screen())
        private val main = Executors.newSingleThreadExecutor().asCoroutineDispatcher()

        override suspend fun changed(update: Update) = withContext(main) {
            screen.update { held ->
                when (update) {
                    is Update.Connection -> held.copy(online = update.connection.online)
                    is Update.Queue -> held.copy(queue = update.queue)
                    is Update.Access -> held.copy(level = update.access.level)
                    is Update.Copying -> when (val progress = update.progress) {
                        is CopyProgress.Done -> held.copy(songs = progress.songs)
                        else -> held
                    }
                    else -> held
                }
            }
        }

        suspend fun wait(held: (Screen) -> Boolean) = withTimeout(20.seconds) { screen.first(held) }

        override fun close() = main.close()
    }

    @Test
    fun words() {
        val words = Words.forLanguages(listOf("pt-PT"))
        assertEquals("pt-BR", words.language())
        assertContains(words.textWith("count-songs", mapOf("count" to WordValue.Number(2))), "2")
    }

    @Test
    fun theLicensesAreInTheLibrary() {
        assertEquals("KaraokeMachine (MIT)", licenses().first().title)
    }

    @Test
    fun aCopyFromGooglePlayLooksForNoRelease() = runBlocking {
        val folder = Files.createTempDirectory("km-native").toFile()
        for ((installer, checks) in listOf(null to true, "com.android.vending" to false)) {
            val config = SessionConfig(folder.path, listOf("en-US"), "127.0.0.1:1", installer = installer)
            val session = Session.open(config)
            assertEquals(checks, session.updates() != null)
            session.shutdown()
        }
        folder.deleteRecursively()
        Unit
    }

    @Test
    fun session() = runBlocking {
        val machine = checkNotNull(System.getenv("KM_TEST_MACHINE")) { "the address of a machine" }
        val folder = Files.createTempDirectory("km-native").toFile()
        val session = Session.open(SessionConfig(folder.path, listOf("en-US")))
        val store = Store()
        session.follow(store)

        assertFalse(session.connect("127.0.0.1:1").card.connection.online)
        val failed = assertFailsWith<SessionException.Failed> { session.folderCode(-1) }
        assertEquals(FaultKind.NOT_FOUND, failed.kind)
        assertTrue(failed.said.text.isNotEmpty())

        session.connect(machine)
        store.wait { it.online && it.level != null && it.songs > 0 }

        val rows = assertIs<Rows.Songs>(session.browse(BrowseRequest(BrowseMode.SONGS)).rows)
        val song = rows.songs.first()
        val added = assertIs<SongAnswer.Added>(session.addSong(song.number, SongAction.PLAIN, false))
        assertEquals(Tone.GOOD, added.said.tone)
        store.wait { screen -> screen.queue.any { it.title == song.title } }

        session.shutdown()
        val closed = assertFailsWith<SessionException.Failed> { session.queue() }
        assertEquals(FaultKind.CLOSED, closed.kind)
        store.close()
        folder.deleteRecursively()
        Unit
    }
}
