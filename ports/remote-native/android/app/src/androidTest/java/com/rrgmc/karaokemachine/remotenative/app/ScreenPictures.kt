package com.rrgmc.karaokemachine.remotenative.app

import android.graphics.Bitmap
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Stage
import java.io.File
import kotlinx.coroutines.Dispatchers
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * Saves a picture of each screen in the look that the device has now. `app-test.sh --pictures <folder>`
 * runs it once for each look. **A new screen gets a step here.**
 */
@RunWith(AndroidJUnit4::class)
class ScreenPictures {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val look = InstrumentationRegistry.getArguments().getString("look") ?: "light"
    private val folder = File(instrumentation.targetContext.filesDir, "screens").apply { mkdirs() }

    private fun word(key: String) = bench.words.text(key)

    @Test
    fun theApp() {
        val store = bench.open(bench.road.address)
        compose.waitUntil(60_000) { store.songs.list.count > 0 }
        save("songs")
        compose.onNode(hasScrollToIndexAction()).performScrollToIndex(12)
        save("songs-scrolled")
        val search = compose.onNode(hasSetTextAction())
        search.performTextInput("lantern")
        compose.waitUntil(20_000) { store.songs.list.count in 1..5 }
        save("songs-search")
        search.performTextInput("zzz")
        compose.waitUntil(20_000) { store.songs.list.count == 0 }
        save("songs-nothing")
        search.performTextClearance()

        compose.onNodeWithText(word("mode-artists")).performClick()
        compose.waitUntil(20_000) { store.songs.list.artists.isNotEmpty() }
        save("artists")
        compose.onNodeWithText(store.songs.list.artists.first().name).performClick()
        compose.waitUntil(20_000) { (store.songs.artist?.count ?: 0) > 0 }
        save("artist")

        compose.onAllNodes(says(word("tab-setup"))).onFirst().performClick()
        save("setup")
    }

    @Test
    fun theFirstStart() = Stage.entries.forEach { stage ->
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(bench.words) }
        bench.show {
            LaunchedEffect(stage) { stage.open(store, FakeSession(bench.words)) }
            RootView(store)
        }
        // It searches after three seconds, and the answer is what counts.
        Thread.sleep(5_000)
        save("first-start-${stage.name.lowercase()}")
    }

    /** The whole screen, with the system's bars. */
    private fun save(screen: String) {
        // Bars, menus and the keyboard settle.
        compose.waitForIdle()
        Thread.sleep(1_200)
        File(folder, "$screen-$look.png").outputStream().use {
            instrumentation.uiAutomation.takeScreenshot().compress(Bitmap.CompressFormat.PNG, 100, it)
        }
    }
}
