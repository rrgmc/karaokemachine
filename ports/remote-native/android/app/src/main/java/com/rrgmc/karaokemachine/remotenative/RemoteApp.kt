package com.rrgmc.karaokemachine.remotenative

import android.app.Application
import com.rrgmc.karaokemachine.remotenative.app.LocalNetwork
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.WebRemoteData
import com.rrgmc.karaokemachine.remotenative.app.Wording
import com.rrgmc.karaokemachine.remotenative.core.Session
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.Words
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

/**
 * The process. **It holds the one session**, because two never share a folder and a rotation makes a
 * new activity. Android ends the process, and nothing here ends the session.
 */
class RemoteApp : Application() {
    val store by lazy { RemoteStore(Dispatchers.Main.immediate) { Wording(Words.forLanguages(languages)) } }
    val network by lazy { LocalNetwork(this) }

    /** The person's languages, best first. */
    val languages: List<String>
        get() = resources.configuration.locales.run { List(size()) { get(it).toLanguageTag() } }

    /** Opens the session, unless it is open or on its way. */
    fun open(config: () -> SessionConfig) {
        if (store.isOpening) return
        store.scope.launch { store.open { Session.open(WebRemoteData.addTo(config(), this@RemoteApp)) } }
    }
}
