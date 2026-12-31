package com.rrgmc.karaokemachine.remotenative

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.core.FaultKind
import com.rrgmc.karaokemachine.remotenative.core.Session
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.core.SessionListener
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.Words
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The Rust core on a device: the library loads, answers a call and calls back. The machine that it is
 * given does not exist, and the tests on the desktop have a real one.
 */
@RunWith(AndroidJUnit4::class)
class CoreTest {
    @Test
    fun theWordsAreInTheLanguageOfTheDevice() {
        assertEquals("pt-BR", Words.forLanguages(listOf("pt-PT")).language())
    }

    @Test
    fun aSessionTellsItsListenerThatNoMachineAnswers() = runBlocking {
        val folder = InstrumentationRegistry.getInstrumentation().targetContext.cacheDir.resolve("core-test")
        folder.deleteRecursively()
        val session = Session.open(SessionConfig(folder.path, listOf("en-US"), "127.0.0.1:1"))
        val told = CompletableDeferred<Boolean>()
        session.follow(object : SessionListener {
            override suspend fun changed(update: Update) {
                if (update is Update.Connection) told.complete(update.connection.online)
            }
        })
        assertFalse(withTimeout(20.seconds) { told.await() })

        session.shutdown()
        val closed = assertThrows(SessionException.Failed::class.java) { runBlocking { session.queue() } }
        assertEquals(FaultKind.CLOSED, closed.kind)
        folder.deleteRecursively()
        Unit
    }
}
