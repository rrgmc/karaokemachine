package com.rrgmc.karaokemachine.remotenative.app

import android.content.pm.PackageManager
import android.graphics.Bitmap
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.favorites.LocalCodeCamera
import com.rrgmc.karaokemachine.remotenative.stage.cameraStandIn
import com.rrgmc.karaokemachine.remotenative.stage.readCode
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/** The favorites, against the machine that `app-test.sh` starts. Its songs are called by their numbers. */
@RunWith(AndroidJUnit4::class)
class KeepASongTest {
    private val compose = appRule()
    private val bench = AppBench(compose)

    @get:Rule val rules: RuleChain = RuleChain.outerRule(compose).around(bench)

    /** Presses the first control with these words alone, because *Add* is in the words of many. */
    private fun press(words: String) =
        compose.onAllNodes(hasClickAction() and (hasText(words) or hasContentDescription(words)))
            .onFirst().performClick()

    /** Stars a song that is on the screen, in a folder that does not exist yet. */
    private fun fileInNewFolder(name: String) {
        compose.waitFor("Add to favorites")
        press("Add to favorites")
        compose.waitFor("New folder name")
        compose.onNode(hasSetTextAction() and hasContentDescription("New folder name")).performTextInput(name)
        press("Add")
        compose.waitForNo("New folder name")
    }

    private fun openFolder(store: RemoteStore, name: String) {
        press("Favorites")
        compose.waitUntil("the folders are read", 20_000) { store.songs.list.folders.any { it.name == name } }
        // The first folder of a new phone has the same name as the list of folders.
        compose.onAllNodes(hasClickAction() and hasText(name)).onLast().performClick()
        compose.waitFor("Share")
    }

    @Test
    fun aSongIsKeptInAFolderAndFoundThere() {
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        fileInNewFolder("Duets")
        compose.waitFor("In a favorites folder")

        openFolder(store, "Duets")
        compose.waitFor("Song 1001")

        press("Share")
        compose.waitFor("Share Duets")
        press("Send")
        compose.waitFor("Code for Duets")
        // The way back goes one step at a time, and the ✕ goes to the folder.
        compose.activity.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitFor("Share Duets")
        press("Send")
        compose.waitFor("Code for Duets")
        press("Close")
        compose.waitForNo("Code for Duets")

        press("Show more controls")
        compose.waitFor("Remove from this folder")
        press("Remove from this folder")
        compose.waitFor("Remove “Song 1001” from this folder?")
        compose.onAllNodes(hasClickAction() and hasText("Remove from this folder")).onLast().performClick()
        compose.waitForNo("Song 1001, ")
        compose.waitFor("Share")
    }

    /** The core makes the code, the card draws it, and another phone reads it off a picture of the card. */
    @Test
    fun aFolderCrossesToAnotherPhoneAsAPicture() {
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        fileInNewFolder("Duets")
        openFolder(store, "Duets")
        press("Share")
        press("Send")
        compose.waitFor("Code for Duets")
        compose.waitForIdle()
        val card = compose.onNodeWithContentDescription("Code for Duets").performScrollTo()
            .captureToImage().asAndroidBitmap().copy(Bitmap.Config.ARGB_8888, false)
        val code = checkNotNull(card.readCode())
        press("Can't scan it?")
        compose.waitFor(hasText(code))
        val picture = File(InstrumentationRegistry.getInstrumentation().targetContext.cacheDir, "code.png")
        picture.outputStream().use { card.compress(Bitmap.CompressFormat.PNG, 100, it) }

        bench.end()
        val other = bench.open(bench.road.address)
        bench.show {
            CompositionLocalProvider(LocalCodeCamera provides cameraStandIn(picture.path)) { RootView(other) }
        }
        compose.waitFor("Song 1001")
        openFolder(other, "Favorites")
        press("Share")
        press("Receive")
        compose.waitFor("Add to Favorites")
        assertEquals("Duets", other.songs.share?.reading?.name)
        press("Add to Favorites")
        compose.waitFor("1 song added")
        press("Open Favorites")
        compose.waitFor("Song 1001, ")
        picture.delete()
    }

    /** The device's own camera. The emulator has one, with a made-up room in front of it. */
    @Test
    fun theCameraShowsItsPicture() {
        val phone = InstrumentationRegistry.getInstrumentation().targetContext.packageManager
        assumeTrue(phone.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY))
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        openFolder(store, "Favorites")
        press("Share")
        press("Receive")
        compose.waitFor("Point the camera at the code")
        compose.waitForNo("Starting the camera")
        compose.waitForNo(store.words("share-camera-failed"))
        compose.waitForNo(store.words("share-camera-none"))
    }

    @Test
    fun aBackupIsRestoredFromItsText() {
        val store = bench.open(bench.road.address)
        compose.waitFor("Song 1001")
        press("Setup")
        compose.waitFor("Machine address")
        compose.onNode(hasClickAction() and says("Save your favorites to a file")).performScrollTo().performClick()
        compose.waitFor("There are no favorites here yet")
        press("Restore from a file")
        compose.waitFor("Paste it instead")
        press("Paste it instead")
        val box = compose.onNode(hasSetTextAction() and says("Open the backup file"))
        box.performScrollTo().performTextInput("no backup")
        compose.onNode(hasClickAction() and hasText("Restore")).performScrollTo().performClick()
        compose.waitFor("That file could not be read.")
        compose.runOnUiThread { store.favorites.backup.back() }
        compose.waitForNo("That file could not be read.")
    }
}
