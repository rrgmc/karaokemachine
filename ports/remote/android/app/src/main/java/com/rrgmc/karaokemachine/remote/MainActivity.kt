package com.rrgmc.karaokemachine.remotenative

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.CompositionLocalProvider
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.LocalNetwork
import com.rrgmc.karaokemachine.remotenative.app.NetworkAccess
import com.rrgmc.karaokemachine.remotenative.app.RootView
import com.rrgmc.karaokemachine.remotenative.app.installer
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.favorites.CodeCamera
import com.rrgmc.karaokemachine.remotenative.favorites.DeviceCamera
import com.rrgmc.karaokemachine.remotenative.favorites.LocalCodeCamera
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme

open class MainActivity : ComponentActivity() {
    private val app get() = application as RemoteApp

    private val question = registerForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        isAsking = false
        app.store.networkIs(if (allowed) NetworkAccess.Allowed else NetworkAccess.Refused)
    }

    /** What the session is opened with. A debug build has an activity that chooses its own. */
    protected open val config
        get() = SessionConfig(filesDir.resolve("remote").path, app.languages, installer = installer())

    /** What reads a folder's code. A debug build can put a stand-in here. */
    protected open val camera: CodeCamera get() = DeviceCamera

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        // Android may end the process of an app that is not on the screen, and then opens it again.
        savedInstanceState?.getString(TAB)?.let { app.store.restore(AppTab.valueOf(it)) }
        setContent {
            CompositionLocalProvider(LocalCodeCamera provides camera) {
                RemoteTheme { RootView(app.store, openSettings = app.network::openSettings, retry = ::open) }
            }
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(TAB, app.store.tab.name)
    }

    override fun onStart() {
        super.onStart()
        // Before the session, whose first search is the one that matters most.
        app.network.hear()
        lookAtPermission()
        open()
        app.store.resume()
    }

    override fun onStop() {
        if (!isChangingConfigurations) {
            app.network.stopHearing()
            app.store.leave()
        }
        super.onStop()
    }

    private fun open() = app.open { config }

    /** Asks once in each run of the app, and Android itself stops asking after a second refusal. */
    private fun lookAtPermission() {
        when {
            app.network.isAllowed -> app.store.networkIs(NetworkAccess.Allowed)
            isAsking -> {}
            hasAsked -> app.store.networkIs(NetworkAccess.Refused)
            else -> {
                app.store.networkIs(NetworkAccess.NotAsked)
                hasAsked = true
                isAsking = true
                question.launch(LocalNetwork.PERMISSION)
            }
        }
    }

    private companion object {
        const val TAB = "tab"

        // For the process, because a rotation makes a new activity while the question is on the screen.
        var hasAsked = false
        var isAsking = false
    }
}
