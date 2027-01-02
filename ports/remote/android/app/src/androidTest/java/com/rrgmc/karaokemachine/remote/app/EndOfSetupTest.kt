package com.rrgmc.karaokemachine.remotenative.app

import android.content.pm.FeatureInfo
import android.content.pm.PackageManager
import android.system.Os
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.core.Session
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.UpdatesCard
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import java.io.File
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test

/** The end of Setup: the notice about a newer release, and the licenses. */
class EndOfSetupTest {
    @get:Rule val compose = createComposeRule()

    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val words = Words.forLanguages(listOf("en"))
    private val session = FakeSession(words)
    private val visited = mutableListOf<String>()
    private val browser = object : UriHandler {
        override fun openUri(uri: String) { visited += uri }
    }

    private fun openSetup(updates: UpdatesCard?) {
        session.isCopied = true
        session.updates = updates
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(words) }
        compose.setContent {
            LaunchedEffect(Unit) {
                store.open { session }
                store.show(AppTab.Setup)
            }
            CompositionLocalProvider(LocalUriHandler provides browser) { RemoteTheme { RootView(store) } }
        }
        compose.waitFor("Privacy policy")
    }

    @Test
    fun aNewerReleaseHasItsPageAndCanBeSkipped() {
        openSetup(Made.updates())
        compose.onNodeWithText("Version 9.0.0 is out.").performScrollTo()
        compose.onNodeWithText("Release notes and downloads").performScrollTo().performClick()
        assertEquals(listOf("https://example.invalid/tag/v9.0.0"), visited)
        compose.onNodeWithText("Skip this version").performScrollTo().performClick()
        compose.waitForNo("Version 9.0.0 is out.")
        compose.onNodeWithText("Check now").assertExists()
    }

    @Test
    fun theDailyCheckIsSwitchedOff() {
        openSetup(Made.updates(newer = false))
        val switch = compose.onNode(hasText("Check once a day") and isToggleable())
        switch.performScrollTo().assertIsOn().performClick().assertIsOff()
        compose.waitUntil(10_000) { session.updates?.automatic == false }
        // Somebody who asks still gets an answer.
        session.checked = { Made.updates().copy(automatic = false) }
        compose.onNodeWithText("Check now").performScrollTo().performClick()
        compose.waitFor("Version 9.0.0 is out.")
        switch.assertIsOff()
    }

    @Test
    fun aCopyFromGooglePlayHasNoneOfIt() {
        openSetup(null)
        for (words in listOf("Newer versions", "Check now", "Check once a day")) {
            compose.onNodeWithText(words).assertDoesNotExist()
        }
        compose.onNodeWithText("Licenses").assertExists()
    }

    /** The Rust core behind it, with a release in a file. */
    @Test
    fun theInstallerDecidesWhetherTheAppLooks() = runBlocking {
        val folder = File(context.cacheDir, "updates-test/${UUID.randomUUID()}").apply { mkdirs() }
        val release = File(folder, "update.json").apply {
            writeText(
                """{"schema": 1, "version": "99.0.0", "tag": "v99.0.0", "prerelease": false, "notes": "",
                    "url": "https://example.invalid/tag/v99.0.0", "assets": {}}""",
            )
        }
        Os.setenv("KM_UPDATE_URL", "file://${release.path}", true)
        try {
            for (installer in listOf(null, "com.android.packageinstaller", "com.android.vending")) {
                val session = Session.open(
                    SessionConfig(File(folder, "$installer").path, listOf("en"), "127.0.0.1:1", installer = installer),
                )
                val card = session.checkForUpdates()
                if (installer == "com.android.vending") {
                    assertNull(card)
                    assertNull(session.updates())
                } else {
                    assertEquals("99.0.0", card?.newer?.version)
                }
                session.shutdown()
            }
        } finally {
            Os.unsetenv("KM_UPDATE_URL")
            folder.deleteRecursively()
        }
        Unit
    }

    /** They are in the library: there is no machine here, and no session that answers. */
    @Test
    fun everyLicenseOpensAndLeadsBack() {
        openSetup(null)
        compose.onNodeWithText("Licenses").performScrollTo().performClick()
        compose.waitFor("KaraokeMachine (MIT)")
        for (name in listOf("uniffi", "AndroidX, CameraX, Jetpack Compose")) {
            compose.bring(hasText(name, substring = true)).performClick()
            compose.waitForNo("The licenses of KaraokeMachine")
            compose.bring(hasText(if (name == "uniffi") "Mozilla Public License" else "Apache License", substring = true))
                .assertExists()
            compose.onNodeWithContentDescription(words.text("step-back")).performClick()
            compose.waitForIdle()
        }
        compose.onNodeWithContentDescription(words.text("step-back")).performClick()
        compose.waitFor("Privacy policy")
    }

    /** Android reads the lock for multicast as a need for Wi-Fi, and Google Play then hides the app. */
    @Test
    fun noPartOfADeviceIsRequired() {
        val features = context.packageManager
            .getPackageInfo(context.packageName, PackageManager.GET_CONFIGURATIONS).reqFeatures.orEmpty()
        for (name in listOf("android.hardware.wifi", "android.hardware.camera", "android.hardware.camera.autofocus")) {
            val feature = features.firstOrNull { it.name == name }
            assertNotNull(name, feature)
            assertFalse(name, feature!!.flags and FeatureInfo.FLAG_REQUIRED != 0)
        }
    }
}
