package com.rrgmc.karaokemachine.remotenative

import androidx.compose.runtime.snapshots.Snapshot
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.Wording
import com.rrgmc.karaokemachine.remotenative.core.NoHandle
import com.rrgmc.karaokemachine.remotenative.core.WordValue
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import kotlin.coroutines.ContinuationInterceptor
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

/** Every sentence is its own key, because the catalogs are in the Rust library. */
object Keys : Words(NoHandle) {
    override fun text(key: String) = key
    override fun textWith(key: String, values: Map<String, WordValue>) = key
}

/** A test whose one thread is the store's main thread. */
fun onMain(test: suspend CoroutineScope.() -> Unit) = runBlocking { test() }

suspend fun closedStore(waits: RemoteStore.Waits = RemoteStore.Waits()) = RemoteStore(
    currentCoroutineContext()[ContinuationInterceptor] as CoroutineDispatcher,
    waits,
) { Wording(Keys) }

suspend fun opened(session: FakeSession = FakeSession(Keys), waits: RemoteStore.Waits = RemoteStore.Waits()) =
    closedStore(waits).also {
        it.open { session }
        assertEquals(RemoteStore.Phase.Open, it.phase)
    }

/** Waits for up to two seconds until something [holds]. */
suspend fun eventually(what: String, holds: () -> Boolean) {
    repeat(400) {
        Snapshot.sendApplyNotifications()
        if (holds()) return
        delay(5)
    }
    assertTrue(what, holds())
}
