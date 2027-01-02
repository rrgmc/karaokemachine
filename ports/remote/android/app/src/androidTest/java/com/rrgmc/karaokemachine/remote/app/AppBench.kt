package com.rrgmc.karaokemachine.remotenative.app

import android.Manifest
import android.os.Build
import androidx.activity.ComponentActivity
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeTimeoutException
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.AndroidComposeTestRule
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.test.ext.junit.rules.ActivityScenarioRule
import androidx.test.platform.app.InstrumentationRegistry
import com.rrgmc.karaokemachine.remotenative.core.Session
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import java.io.File
import java.util.UUID
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.Assume.assumeTrue
import org.junit.rules.ExternalResource

typealias AppRule = AndroidComposeTestRule<ActivityScenarioRule<ComponentActivity>, ComponentActivity>

fun appRule(): AppRule = createAndroidComposeRule<ComponentActivity>()

/**
 * The real app, over a session of its own, for a test that has a machine. `app-test.sh` starts one and
 * passes its address; without one, the test is left out. **It goes inside the rule for Compose.**
 */
class AppBench(private val compose: AppRule) : ExternalResource() {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val arguments = InstrumentationRegistry.getArguments()
    private val context = instrumentation.targetContext
    private val sessions = mutableListOf<Session>()
    private var screen by mutableStateOf<@Composable () -> Unit>({})

    val language: String = arguments.getString("language") ?: "en"
    lateinit var road: Road
        private set

    /** The machine as another phone sees it, on a road that no test cuts. */
    lateinit var machine: Machine
        private set

    override fun before() {
        val machine = arguments.getString("machine")
        assumeTrue("no machine", machine != null)
        if (Build.VERSION.SDK_INT >= 37) {
            instrumentation.uiAutomation.grantRuntimePermission(context.packageName, LocalNetwork.PERMISSION)
        }
        instrumentation.uiAutomation.grantRuntimePermission(context.packageName, Manifest.permission.CAMERA)
        this.machine = Machine(checkNotNull(machine))
        road = Road(machine)
        compose.runOnUiThread { compose.activity.enableEdgeToEdge() }
        compose.setContent { RemoteTheme { screen() } }
    }

    /** Opens the app with the data in [folder], given the address of a [machine]. It then looks for none. */
    fun open(machine: String, folder: File = newFolder()): RemoteStore =
        open { SessionConfig(folder.path, listOf(language), machine) }

    /** Opens the app over what [config] says, read where the app reads it. */
    fun open(config: suspend () -> SessionConfig): RemoteStore {
        val store = RemoteStore(Dispatchers.Main.immediate) { Wording(words) }
        store.scope.launch { store.open { Session.open(config()).also(sessions::add) } }
        show { RootView(store) }
        return store
    }

    val words by lazy { Words.forLanguages(listOf(language)) }

    fun show(content: @Composable () -> Unit) {
        screen = content
        compose.waitForIdle()
    }

    fun newFolder() = File(context.cacheDir, "app-test/${UUID.randomUUID()}")

    /** Ends every session, as Android ends the process of an app. */
    fun end() {
        show {}
        runBlocking { sessions.forEach { it.shutdown() } }
        sessions.clear()
    }

    override fun after() {
        end()
        road.close()
        File(context.cacheDir, "app-test").deleteRecursively()
    }
}

/** A row or a control that says [words], in its text or for TalkBack. */
fun says(words: String): SemanticsMatcher =
    hasText(words, substring = true) or hasContentDescription(words, substring = true)

fun ComposeTestRule.waitFor(words: String, seconds: Int = 20) = waitFor(says(words), seconds)

fun ComposeTestRule.waitFor(what: SemanticsMatcher, seconds: Int = 20) = try {
    waitUntil("${what.description} is on the screen", seconds * 1000L) {
        onAllNodes(what).fetchSemanticsNodes().isNotEmpty()
    }
} catch (late: ComposeTimeoutException) {
    throw AssertionError("The screen says: ${allWords()}", late)
}

/** Every word on the screen, for a test that failed. */
private fun ComposeTestRule.allWords(): List<String> =
    onAllNodes(SemanticsMatcher("anything") { true }).fetchSemanticsNodes().flatMap { node ->
        node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.map { it.text } +
            listOfNotNull(node.config.getOrNull(SemanticsProperties.EditableText)?.let { "typed: ${it.text}" }) +
            node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
    }

/**
 * Lets time pass, for what a screen itself waits for. The clock of a screen in a test stands still while
 * nothing asks for a frame.
 */
fun ComposeTestRule.pass(milliseconds: Long) = repeat((milliseconds / 100).toInt()) {
    mainClock.advanceTimeBy(100)
    Thread.sleep(100)
}

/** Finds [what] in the lists of the screen, which hold only what is on it. A wide window has two of them. */
fun ComposeTestRule.bring(what: SemanticsMatcher): SemanticsNodeInteraction {
    val there = onAllNodes(what)
    if (there.fetchSemanticsNodes().isEmpty()) {
        val lists = onAllNodes(hasScrollToNodeAction())
        for (index in lists.fetchSemanticsNodes().indices) {
            if (runCatching { lists[index].performScrollToNode(what) }.isSuccess) break
        }
    }
    return there.onFirst()
}

/**
 * Presses something on a page that scrolls, once it stands still. After somebody typed, the page moves for
 * the keyboard, and a press where the button was finds nothing.
 */
fun ComposeTestRule.pressAtRest(what: SemanticsMatcher) {
    var before: Rect? = null
    for (attempt in 0 until 20) {
        // A list that moves can let go of it, so it is looked for each time.
        val place = runCatching { bring(what).performScrollTo().fetchSemanticsNode().boundsInRoot }.getOrNull()
        if (place != null && place == before) break
        before = place
        pass(300)
    }
    bring(what).performClick()
}

fun ComposeTestRule.waitForNo(words: String, seconds: Int = 20) =
    waitUntil("“$words” is gone", seconds * 1000L) {
        onAllNodes(says(words)).fetchSemanticsNodes().isEmpty()
    }
