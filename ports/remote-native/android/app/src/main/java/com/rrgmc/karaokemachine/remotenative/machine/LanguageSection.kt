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
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.core.languages
import com.rrgmc.karaokemachine.remotenative.pieces.FilterMenu
import com.rrgmc.karaokemachine.remotenative.pieces.FilterOption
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

/** The version, at the end of Setup, for somebody who reports a fault. */
@Composable
fun VersionLine() {
    val context = LocalContext.current
    val version = remember(context) { context.packageManager.getPackageInfo(context.packageName, 0).versionName }
    // A name and a number, the same in every language.
    if (version != null) {
        Text("KaraokeMachine $version", color = palette.textDim, style = MaterialTheme.typography.bodySmall)
    }
}
