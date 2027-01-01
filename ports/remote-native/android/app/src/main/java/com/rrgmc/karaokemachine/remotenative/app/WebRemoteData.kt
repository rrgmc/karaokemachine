package com.rrgmc.karaokemachine.remotenative.app

import android.content.Context
import android.util.Log
import android.webkit.CookieManager
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.WebCookie
import com.rrgmc.karaokemachine.remotenative.core.WebRemote
import com.rrgmc.karaokemachine.remotenative.core.webRemoteWaits
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * What the web-based remote, which this app replaces, left outside the data folder: the cookies of its web
 * view, and the address that somebody typed. The Rust core says what becomes of them. **Nothing of it is
 * changed or deleted here.**
 */
object WebRemoteData {
    /** The page of the web-based remote, whose server was in the app itself. A cookie has no port. */
    const val PAGE = "http://127.0.0.1/"
    const val SETTINGS = "km-remote"
    const val MACHINE = "machine"

    /**
     * The same [config], with that data when its folder still waits for it. **The cookies are read then
     * alone**, because Android loads its web view for them. That takes a moment, on a thread of its own.
     */
    suspend fun addTo(config: SessionConfig, context: Context): SessionConfig = withContext(Dispatchers.IO) {
        if (webRemoteWaits(config.dataFolder)) config.copy(webRemote = read(context)) else config
    }

    private fun read(context: Context) = WebRemote(
        // A device can be without a web view. The app then opens with the favorites and the songs.
        runCatching { cookies(CookieManager.getInstance().getCookie(PAGE)) }
            .onFailure { Log.w("km-native", "could not read the web view's cookies", it) }
            .getOrDefault(emptyList()),
        context.getSharedPreferences(SETTINGS, Context.MODE_PRIVATE).getString(MACHINE, null),
    )

    /** Android gives all of them as one line, `a=1; b=2`, and tells of none when it ends. */
    fun cookies(line: String?): List<WebCookie> = line.orEmpty().split(';').mapNotNull { pair ->
        val (name, value) = pair.split('=', limit = 2).takeIf { it.size == 2 } ?: return@mapNotNull null
        WebCookie(name.trim(), value.trim())
    }
}
