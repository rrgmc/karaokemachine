package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import com.rrgmc.karaokemachine.remotenative.core.Words
import com.rrgmc.karaokemachine.remotenative.machine.VersionLine
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test

/** Google Play asks for the privacy policy inside the app. Each language opens its own page. */
class PrivacyPolicyTest {
    @get:Rule val compose = createComposeRule()

    @Test
    fun eachLanguageOpensItsOwnPage() {
        val opened = mutableListOf<String>()
        val browser = object : UriHandler {
            override fun openUri(uri: String) { opened += uri }
        }
        fun store(language: String) =
            RemoteStore(Dispatchers.Main.immediate) { Wording(Words.forLanguages(listOf(language))) }
        var store by mutableStateOf(store("en"))
        compose.setContent {
            CompositionLocalProvider(LocalStore provides store, LocalUriHandler provides browser) {
                RemoteTheme { VersionLine() }
            }
        }
        compose.onNodeWithText("Privacy policy").performClick()
        compose.runOnUiThread { store = store("pt-BR") }
        compose.onNodeWithText("Política de privacidade").performClick()
        assertEquals(listOf("$SITE/privacy.html", "$SITE/privacy-pt-BR.html"), opened)
    }

    private companion object {
        const val SITE = "https://rrgmc.github.io/karaokemachine/docs"
    }
}
