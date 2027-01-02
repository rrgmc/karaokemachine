package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import com.rrgmc.karaokemachine.remotenative.core.UpdatesCard
import kotlinx.coroutines.launch

/** The newer releases of this app. */
@Stable
class UpdatesModel(private val store: RemoteStore) {
    /** None before it was read, and in an app that a store updates. */
    var card by mutableStateOf<UpdatesCard?>(null)
        private set
    var isChecking by mutableStateOf(false)
        private set

    fun read() {
        card = store.session?.updates()
    }

    fun check() {
        if (isChecking) return
        isChecking = true
        store.scope.launch {
            try {
                ask { it.checkForUpdates() }
            } finally {
                isChecking = false
            }
        }
    }

    fun checkDaily(on: Boolean) {
        card = card?.copy(automatic = on)
        store.scope.launch { ask { it.checkDaily(on) } }
    }

    fun skip(version: String) {
        store.scope.launch { ask { it.skipVersion(version) } }
    }

    private suspend fun ask(work: suspend (SessionInterface) -> UpdatesCard?) {
        store.ask { card = work(it) }
    }
}
