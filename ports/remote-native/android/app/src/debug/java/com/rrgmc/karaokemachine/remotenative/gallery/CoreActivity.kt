package com.rrgmc.karaokemachine.remotenative.gallery

import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.core.Session
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.SessionListener
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.withContext

/**
 * The Rust core on a device: opens a session in a folder of its own, and shows the newest update of
 * each kind. They go to the log as well, as `KmCore`. With the emulator, this computer is `10.0.2.2`:
 *
 *     adb shell am start -n <app>/.gallery.CoreActivity --es machine 10.0.2.2:<port>
 */
class CoreActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            RemoteTheme {
                Surface(Modifier.fillMaxSize()) {
                    Column(Modifier.safeDrawingPadding().padding(16.dp)) {
                        CoreCheck.updates.toSortedMap().forEach { (kind, update) ->
                            Text("$kind: $update", maxLines = 6)
                        }
                    }
                }
            }
        }
        CoreCheck.start(
            SessionConfig(
                filesDir.resolve("core-check").path,
                listOf(resources.configuration.locales[0].toLanguageTag()),
                intent.getStringExtra("machine"),
            ),
        )
    }
}

/** One session for the process: two never share a folder, and a rotation makes a new activity. */
private object CoreCheck : SessionListener {
    val updates = mutableStateMapOf<String, String>()
    private var session: Deferred<Session>? = null

    fun start(config: SessionConfig) {
        if (session != null) return
        session = CoroutineScope(Dispatchers.Default).async {
            Session.open(config).also { it.follow(this@CoreCheck) }
        }
    }

    override suspend fun changed(update: Update) = withContext(Dispatchers.Main) {
        val (kind, value) = when (update) {
            is Update.Connection -> "connection" to update.connection
            is Update.Copying -> "copying" to update.progress
            is Update.Access -> "access" to update.access
            is Update.Now -> "now" to update.now
            is Update.Queue -> "queue" to update.queue
            else -> return@withContext
        }
        Log.i("KmCore", "$kind: $value")
        updates[kind] = value.toString()
    }
}
