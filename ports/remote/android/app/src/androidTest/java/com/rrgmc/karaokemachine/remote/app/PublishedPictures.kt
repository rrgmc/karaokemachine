package com.rrgmc.karaokemachine.remote.app

import android.graphics.Bitmap
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remote.core.BrowseMode
import com.rrgmc.karaokemachine.remote.core.BrowseRequest
import com.rrgmc.karaokemachine.remote.core.Rows
import com.rrgmc.karaokemachine.remote.core.SessionInterface
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * Saves the pictures that Google Play shows. `app-test.sh --published <folder>` runs it, with the evening of
 * `dev_server --evening` in the machine: a song plays, six singers wait, and every title is invented.
 */
@RunWith(AndroidJUnit4::class)
class PublishedPictures {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val folder = File(instrumentation.targetContext.filesDir, "screens").apply { mkdirs() }

    @Test
    fun theEvening() {
        val store = bench.open(bench.road.address)
        compose.waitUntil(60_000) {
            store.songs.list.count > 0 && store.reach == RemoteStore.Reach.Here && store.queue.isNotEmpty()
        }
        runBlocking { fileFavorites(checkNotNull(store.session)) }
        compose.runOnUiThread { store.songsChanged() }
        compose.waitUntil(20_000) { store.songs.list.songs.any { it.starred } }
        save("songs")

        tab("tab-now")
        save("now")
        tab("tab-queue")
        save("queue")

        compose.runOnUiThread { store.show(BrowseMode.FAVORITES) }
        compose.waitUntil(20_000) { store.songs.list.folders.isNotEmpty() }
        compose.runOnUiThread { store.songs.openFolder(store.songs.list.folders.first { it.name == FOLDER }) }
        compose.waitUntil(20_000) { store.songs.opened?.count == FAVORITES.size }
        save("favorites")
        press("share-link")
        press("share-send")
        compose.waitUntil(20_000) { store.songs.share?.code != null }
        save("share")
    }

    private suspend fun fileFavorites(session: SessionInterface) = FAVORITES.forEach { title ->
        val found = session.browse(BrowseRequest(BrowseMode.SONGS, text = title)).rows as Rows.Songs
        session.fileInNewFolder(FOLDER, found.songs.single().number)
    }

    private fun tab(title: String) =
        compose.onAllNodes(hasText(bench.words.text(title)) and isSelectable()).onFirst().performClick()

    private fun press(key: String) {
        val text = bench.words.text(key)
        compose.onAllNodes(hasClickAction() and (hasText(text) or hasContentDescription(text)))
            .onFirst().performClick()
    }

    /** The whole screen, with the system's bars. */
    private fun save(screen: String) {
        compose.waitForIdle()
        compose.pass(1_200)
        File(folder, "$screen.png").outputStream().use {
            instrumentation.uiAutomation.takeScreenshot().compress(Bitmap.CompressFormat.PNG, 100, it)
        }
    }

    private companion object {
        const val FOLDER = "Friday night"

        // Of the catalog in `crates/machine/km-api/src/testing/evening.rs`. The first two are on the first page.
        val FAVORITES = listOf(
            "All My Maps Are Wrong", "Back Porch Astronomers", "Garden Party for Ghosts", "Kite Season",
            "Raincoat Romance", "Quarter to Forever", "Spare Key Lullaby", "Velvet Rope Runaway",
        )
    }
}
