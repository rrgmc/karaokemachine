package com.rrgmc.karaokemachine.remotenative.stage

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.lifecycleScope
import com.rrgmc.karaokemachine.remotenative.RemoteApp
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.NetworkAccess
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.RootView
import com.rrgmc.karaokemachine.remotenative.app.Wording
import com.rrgmc.karaokemachine.remotenative.core.AccessLevel
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.FoundMachine
import com.rrgmc.karaokemachine.remotenative.core.MachineAnswer
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

/** A moment of the app that a real machine does not bring about when it is wanted. */
enum class Stage(val open: suspend (RemoteStore, FakeSession) -> Unit) {
    Looking({ store, session -> store.open { session } }),
    None({ store, session ->
        session.machineAnswer = {
            MachineAnswer(session.card, emptyList(), Said(Tone.INFO, "No machines answered on the network."))
        }
        store.open { session }
    }),
    Several({ store, session ->
        session.inSight = listOf(
            FoundMachine("http://192.168.1.6:8177", "Garage"),
            FoundMachine("http://192.168.1.5:8177", "Living Room"),
            FoundMachine("http://192.168.1.7:8177", null),
        )
        store.open { session }
    }),
    Denied({ store, session ->
        store.networkIs(NetworkAccess.Refused)
        store.open { session }
    }),
    Copying({ store, session ->
        store.open { session }
        session.tell(Update.Connection(Made.home))
        session.tell(Update.Copying(CopyProgress.Songs(460, 1200)))
    }),
    Failed({ store, session ->
        store.open { session }
        session.tell(Update.Connection(Made.home))
        session.tell(Update.Copying(CopyProgress.Failed(Said(Tone.BAD, "That did not work. Try again."))))
    }),

    /** On the Queue tab. It is said after five seconds. */
    Lost({ store, session ->
        session.isCopied = true
        store.open { session }
        store.show(AppTab.Queue)
        session.tell(Update.Connection(Made.home))
        session.tell(Update.Now(Made.now()))
        session.tell(Update.Connection(Made.gone))
    }),

    /** The songs of that phone, with every button of a row. They turn gray after five seconds. */
    SongsAway({ store, session ->
        session.isCopied = true
        session.showsExtras = true
        val titles = listOf(
            "Paper Lanterns", "Glass Harbor", "Slow Train to Nowhere", "Copper Lake", "Letters from the Coast",
            "The Last Ferry Home", "Winter Oranges", "A Room Above the Bakery", "Northbound", "Quiet Machines",
        )
        session.reader = { Made.browse(titles.mapIndexed { index, title -> Made.song(1001 + index, title) }) }
        store.open { session }
        session.tell(Update.Connection(Made.home))
        session.tell(Update.Now(Made.now()))
        session.tell(Update.Access(Made.access(AccessLevel.CONTROL)))
        session.tell(Update.Connection(Made.gone))
        session.tell(Update.Now(Made.now().copy(online = false)))
    }),

    /** A host whose machine kept the last evening, on the Host tab. */
    Evening({ store, session ->
        session.isCopied = true
        session.updates = Made.updates()
        session.reader = { Made.browse(listOf(Made.song(1001, "Paper Lanterns"), Made.song(1002, "Glass Harbor"))) }
        store.open { session }
        session.tellAnEvening(Made.evening(kept = true))
        store.show(AppTab.Host)
    }),
}

/**
 * Opens a [Stage], with a session that is made up:
 *
 *     adb shell am start -n <app>/.stage.StageActivity --es stage Several
 */
class StageActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val words = Words.forLanguages((application as RemoteApp).languages)
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(words) }
        val stage = Stage.valueOf(intent.getStringExtra("stage") ?: Stage.Looking.name)
        lifecycleScope.launch { stage.open(store, FakeSession(words)) }
        setContent { RemoteTheme { RootView(store) } }
    }
}
