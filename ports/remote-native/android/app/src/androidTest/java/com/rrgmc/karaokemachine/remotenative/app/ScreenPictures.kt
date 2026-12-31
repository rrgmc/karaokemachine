package com.rrgmc.karaokemachine.remotenative.app

import android.graphics.Bitmap
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.test.espresso.Espresso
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
        compose.waitUntil(20_000) { store.songs.list.count in 1..49 }
        save("songs-search")
        // The question, when the song is in the queue already, and else the answer.
        compose.onAllNodes(hasContentDescription(word("song-queue"))).onFirst().performClick()
        save("songs-added")
        Espresso.closeSoftKeyboard()
        compose.pass(6_000)
        compose.onAllNodes(hasContentDescription(word("row-actions-extra"))).onFirst().performClick()
        save("songs-menu")
        Espresso.pressBack()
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

        tab("tab-now")
        compose.waitUntil(20_000) { store.reach == RemoteStore.Reach.Here }
        save("now")
        tab("tab-queue")
        save("queue")
        val transport = compose.onAllNodes(hasContentDescription(word("transport-show")))
        if (transport.fetchSemanticsNodes().isNotEmpty()) {
            transport.onFirst().performClick()
            save("queue-transport")
        }
        tab("tab-setup")
        save("setup")
        compose.onNodeWithText(word("access-level")).performScrollTo()
        save("setup-singers")
        compose.onNodeWithText(word("tab-packages")).performScrollTo()
        compose.onNode(hasScrollAction()).performTouchInput { swipeUp() }
        save("setup-packages")
    }

    private fun tab(title: String) =
        compose.onAllNodes(hasText(word(title)) and isSelectable()).onFirst().performClick()

    @Test
    fun theMadeUpMoments() = Stage.entries.forEach { stage ->
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(bench.words) }
        bench.show {
            LaunchedEffect(stage) { stage.open(store, FakeSession(bench.words)) }
            RootView(store)
        }
        // It searches after three seconds, and the strip waits for five.
        compose.pass(6_000)
        save(if (stage == Stage.Lost) "lost" else "first-start-${stage.name.lowercase()}")
    }

    /** The whole screen, with the system's bars. */
    private fun save(screen: String) {
        // Bars, menus and the keyboard settle.
        compose.waitForIdle()
        compose.pass(1_200)
        File(folder, "$screen-$look.png").outputStream().use {
            instrumentation.uiAutomation.takeScreenshot().compress(Bitmap.CompressFormat.PNG, 100, it)
        }
    }
}
