package com.rrgmc.karaokemachine.remotenative.app

import android.content.Context
import android.content.ContextWrapper
import android.content.SharedPreferences
import android.system.Os
import android.webkit.CookieManager
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.webRemoteWaits
import java.io.File
import java.time.Duration
import java.time.Instant
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * The first start of an app that was the web-based remote until its update, against the machine that
 * `app-test.sh` starts. The cookies go through Android's own store, which a process has once.
 */
@RunWith(AndroidJUnit4::class)
class UpdateTest {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    private val old = mapOf(
        "km_singer" to "Z%C3%A9%20%26%20Lu%C3%ADsa",
        "km_locale" to "pt-BR",
        "km_extra" to "1",
        "km_access" to "v2.queue.1.a.b",
        "km_device" to "0123456789abcdef",
        "km_hidden" to "0123456789abcdef",
    )

    /** The app's context, with settings of the test's own. */
    private val context = object : ContextWrapper(InstrumentationRegistry.getInstrumentation().targetContext) {
        override fun getSharedPreferences(name: String, mode: Int): SharedPreferences =
            super.getSharedPreferences("$name-test", mode)
    }
    private val settings get() = context.getSharedPreferences(WebRemoteData.SETTINGS, Context.MODE_PRIVATE)

    private fun cookie(name: String, value: String, seconds: Long) = CookieManager.getInstance()
        .setCookie(WebRemoteData.PAGE, "$name=$value; Path=/; Max-Age=$seconds; HttpOnly; SameSite=Lax")

    /** The second app is given no machine, and looks for none on the network. */
    @Before fun noSearch() = Os.setenv("KM_NO_MDNS", "1", true)

    @After fun clean() {
        for (name in old.keys) cookie(name, "", 0)
        context.deleteSharedPreferences("${WebRemoteData.SETTINGS}-test")
    }

    @Test
    fun theFirstStartAfterAnUpdateGoesToTheSongs() {
        // The two remotes have the same files, except the preferences.
        val folder = bench.newFolder()
        val before = bench.open(bench.road.address, folder)
        compose.waitFor("Song 1001")
        runBlocking { checkNotNull(before.session).fileInNewFolder("Duets", 1001) }
        bench.end()
        val preferences = File(folder, "preferences.json")
        assertTrue(preferences.delete())
        for ((name, value) in old) cookie(name, value, 3600)
        settings.edit().putString(WebRemoteData.MACHINE, "127.0.0.1:9").commit()

        val store = bench.open { WebRemoteData.addTo(config(folder), context) }
        compose.waitUntil("the app opens", 20_000) { store.phase != RemoteStore.Phase.Opening }
        assertEquals(RemoteStore.Phase.Open, store.phase)
        assertTrue("no first start", store.hasSongs)
        compose.waitFor("Músicas")
        compose.waitFor("Song 1001")
        assertTrue(store.showsExtras)
        assertEquals("the machine that answered, and not the typed one",
            bench.road.address, store.connection.address?.removePrefix("http://"))
        compose.waitFor("Numa pasta de favoritas")
        assertEquals("Zé & Luísa", runBlocking { checkNotNull(store.session).singers() }.singingAs)

        val access = JSONObject(preferences.readText()).getJSONObject("access")
        val left = Duration.between(Instant.now(), Instant.ofEpochSecond(access.getLong("until")))
        assertTrue("Android does not say when a cookie ends: $left", left in Duration.ofHours(11)..Duration.ofHours(12))

        bench.end()
        assertNotNull("nothing of the web-based remote is deleted", settings.getString(WebRemoteData.MACHINE, null))
        assertEquals(old.keys, WebRemoteData.cookies(CookieManager.getInstance().getCookie(WebRemoteData.PAGE))
            .map { it.name }.filter { it in old.keys }.toSet())
        assertFalse("once", webRemoteWaits(folder.path))
    }

    @Test
    fun aNewAppAsksTheWebViewForNothing() = runBlocking {
        assertNull(WebRemoteData.addTo(config(bench.newFolder()), context).webRemote)
    }

    private fun config(folder: File) = SessionConfig(folder.path, listOf(bench.language))
}
