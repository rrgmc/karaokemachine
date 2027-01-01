package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.core.languages
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.FilterMenu
import com.rrgmc.karaokemachine.remotenative.pieces.FilterOption
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** Setup's part about the language of the app, which follows the device until somebody chooses one. */
@Composable
fun LanguageSection() {
    val store = LocalStore.current
    val words = store.words
    var chosen by remember { mutableStateOf(store.session?.chosenLanguage()) }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        SectionTitle(words("language-picker"))
        FilterMenu(
            words("language-picker"),
            words("native-language-device"),
            remember { languages() }.map { FilterOption(it.tag, it.name) },
            chosen,
            { tag ->
                chosen = tag
                store.scope.launch { store.setLanguage(tag) }
            },
        )
    }
}

/** The end of Setup: the version, for somebody who reports a fault, and the privacy policy in the browser. */
@Composable
fun VersionLine() = Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
    val words = LocalStore.current.words
    val links = LocalUriHandler.current
    val context = LocalContext.current
    val version = remember(context) { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
    // A name and a number, the same in every language.
    if (version != null) {
        Text("KaraokeMachine $version", color = palette.textDim, style = MaterialTheme.typography.bodySmall)
    }
    // The address is a text of the catalog: each language has its own page.
    val policy = words("privacy-url")
    RemoteButton(words("privacy-link"), { links.openUri(policy) }, kind = ButtonKind.Plain)
}
