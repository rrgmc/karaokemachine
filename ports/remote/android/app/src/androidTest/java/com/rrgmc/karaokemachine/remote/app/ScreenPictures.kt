package com.rrgmc.karaokemachine.remotenative.app

import android.graphics.Bitmap
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.test.espresso.Espresso
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.core.FolderCode
import com.rrgmc.karaokemachine.remotenative.favorites.BackupModel
import com.rrgmc.karaokemachine.remotenative.favorites.ShareModel
import com.rrgmc.karaokemachine.remotenative.sing.enterCode
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Stage
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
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
        // Whatever songs the machine has: this one finds itself.
        search.performTextInput(store.songs.list.songs.first().title)
        compose.waitUntil(20_000) { store.songs.list.count in 1..49 }
        save("songs-search")
        Espresso.closeSoftKeyboard()
        // Before the song is asked for, because a question takes the place of the row's buttons.
        compose.pressAtRest(hasContentDescription(word("row-actions-extra")))
        save("songs-extras")
        compose.pressAtRest(hasContentDescription(word("row-actions-extra")))
        // The question, when the song is in the queue already, and else the answer.
        compose.pressAtRest(hasContentDescription(word("song-queue")))
        save("songs-added")
        compose.pass(6_000)
        search.performTextInput("zzz")
        compose.waitUntil(20_000) { store.songs.list.count == 0 }
        save("songs-nothing")
        search.performTextClearance()

        compose.onNodeWithText(word("mode-artists")).performClick()
        compose.waitUntil(20_000) { store.songs.list.artists.isNotEmpty() }
        save("artists")
        compose.onNodeWithText(store.songs.list.artists.first().name).performClick()
        compose.waitUntil(20_000) { (store.songs.opened?.count ?: 0) > 0 }
        save("artist")

        compose.waitUntil(20_000) { store.reach == RemoteStore.Reach.Here }
        val player = compose.onAllNodes(hasContentDescription(word("native-player-show")))
        if (player.fetchSemanticsNodes().isNotEmpty()) {
            player.onFirst().performClick()
            save("player")
            press("native-close")
        }
        tab("tab-now")
        save("now")
        tab("tab-queue")
        save("queue")
        val switch = compose.onAllNodes(hasContentDescription(word("row-actions")))
        if (switch.fetchSemanticsNodes().isNotEmpty()) {
            switch.onFirst().performClick()
            save("queue-changing")
        }
        val transport = compose.onAllNodes(hasContentDescription(word("transport-show")))
        if (transport.fetchSemanticsNodes().isNotEmpty()) {
            transport.onFirst().performClick()
            save("queue-transport")
        }
        tab("tab-setup")
        save("setup")
        compose.onNodeWithText(word("access-level")).performScrollTo()
        save("setup-singers")
        compose.onNodeWithText(word("language-picker")).performScrollTo()
        save("setup-language")
    }

    /** A host's evening with two guests, in both halves of the tab. */
    @Test
    fun theHost() {
        bench.machine.startAnEvening()
        val store = bench.open(bench.road.address)
        compose.waitUntil(60_000) { store.songs.list.count > 0 && store.reach == RemoteStore.Reach.Here }
        runBlocking(Dispatchers.Main) { store.enterCode(Machine.HOST_CODE) }
        compose.waitUntil(20_000) { AppTab.Host in store.tabs }
        tab("tab-host")
        compose.waitUntil(20_000) { store.host?.waiting?.isNotEmpty() == true }
        // The notice about the code.
        compose.pass(6_000)
        save("host")
        tab("host-singers")
        save("host-singers")
        // It says the singer's name as well.
        compose.pressAtRest(hasContentDescription(word("row-actions-extra"), substring = true))
        save("host-menu")
        Espresso.pressBack()
        compose.runOnUiThread {
            store.hosting.name = store.host?.singers?.first()?.label.orEmpty()
            store.hosting.type("moon")
        }
        compose.waitUntil(20_000) { store.hosting.found != null }
        save("host-song")
        tab("tab-setup")
        save("setup-host")
    }

    private fun tab(title: String) =
        compose.onAllNodes(hasText(word(title)) and isSelectable()).onFirst().performClick()

    /** Presses what says exactly [key]'s words, wherever it is on the page. */
    private fun press(key: String, vararg values: Pair<String, Any>) {
        val text = Wording(bench.words)(key, *values)
        compose.onAllNodes(hasClickAction() and (hasText(text) or hasContentDescription(text)))
            .onFirst().performClick()
    }

    @Test
    fun theFavorites() {
        val store = bench.open(bench.road.address)
        compose.waitUntil(60_000) { store.songs.list.count > 0 }
        val songs = store.songs.list.songs.take(5)
        press("song-favorite")
        compose.waitUntil(20_000) { store.favorites.filing?.picker != null }
        save("favorites-star")
        compose.runOnUiThread { store.favorites.closeFiling() }
        // The rest of the folder, without a picture of each press.
        runBlocking {
            val session = checkNotNull(store.session)
            songs.forEach { session.toggleFavorite(session.foldersFor(it.number).folders.first().id, it.number) }
        }
        compose.runOnUiThread { store.songsChanged() }
        press("mode-favorites")
        compose.waitUntil(20_000) { store.songs.list.folders.isNotEmpty() }
        save("favorites")
        compose.runOnUiThread { store.songs.openFolder(store.songs.list.folders.first()) }
        compose.waitUntil(20_000) { store.songs.opened?.count == songs.size }
        save("favorites-folder")
        press("song-unfavorite")
        save("favorites-remove")
        compose.runOnUiThread { store.favorites.keep() }

        press("share-link")
        save("share")
        press("share-send")
        compose.waitUntil(20_000) { store.songs.share?.code != null }
        save("share-send")
        val code = (store.songs.share?.code as FolderCode.Ready).code
        compose.runOnUiThread { store.songs.shareBack() }
        press("share-receive")
        save("share-receive")
        store.scope.launch { store.songs.share?.read(code) }
        compose.waitUntil(20_000) { store.songs.share?.steps?.last() == ShareModel.Step.Confirm }
        save("share-confirm")
        press("share-confirm-add", "folder" to checkNotNull(store.songs.share).name)
        compose.waitUntil(20_000) { store.songs.share?.steps?.last() == ShareModel.Step.Done }
        save("share-done")
        compose.runOnUiThread { store.songs.closeShare() }

        compose.runOnUiThread {
            store.show(AppTab.Setup)
            store.favorites.backup.open(BackupModel.Step.Choices)
        }
        compose.waitUntil(20_000) { store.favorites.backup.contents != null }
        save("backup")
        press("backup-restore")
        save("backup-restore")
        val file = runBlocking { checkNotNull(store.session).writeBackup() }
        store.scope.launch { store.favorites.backup.restore(file.text) }
        compose.waitUntil(20_000) { store.favorites.backup.steps.last() == BackupModel.Step.Done }
        save("backup-done")
    }

    /** A newer release is out, and the licenses are open. */
    @Test
    fun theEndOfSetup() {
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(bench.words) }
        bench.show {
            LaunchedEffect(Unit) { Stage.Evening.open(store, FakeSession(bench.words)) }
            RootView(store)
        }
        compose.waitUntil(20_000) { store.tab == AppTab.Host }
        tab("tab-setup")
        compose.onNodeWithText(word("privacy-link")).performScrollTo()
        save("setup-updates")
        press("licenses-link")
        compose.waitUntil(20_000) { store.licenses.licenses.isNotEmpty() }
        save("licenses")
        compose.runOnUiThread { store.licenses.open(store.licenses.licenses.first { "JNA" in it.names.orEmpty() }) }
        save("license")
    }

    @Test
    fun theMadeUpMoments() = Stage.entries.forEach { stage ->
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(bench.words) }
        bench.show {
            LaunchedEffect(stage) { stage.open(store, FakeSession(bench.words)) }
            RootView(store)
        }
        // It searches after three seconds, and a machine is called away after five.
        compose.pass(6_000)
        val name = when (stage) {
            Stage.Lost -> "lost"
            Stage.SongsAway -> "songs-away"
            Stage.Evening -> "host-kept"
            else -> "first-start-${stage.name.lowercase()}"
        }
        save(name)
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
