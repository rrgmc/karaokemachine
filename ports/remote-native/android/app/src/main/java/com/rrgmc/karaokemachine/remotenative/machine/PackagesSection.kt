package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.core.PackageSetting
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.TouchTarget
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** Setup's part about the packages: which of them this phone's lists show. */
@Composable
fun PackagesSection() {
    val store = LocalStore.current
    val words = store.words
    var packages by remember { mutableStateOf<List<PackageSetting>>(emptyList()) }
    // Again after the machine's list changed.
    LaunchedEffect(store.songsVersion) { store.ask { it.packages() }?.let { packages = it } }

    fun show(changed: PackageSetting, shown: Boolean) {
        val before = packages
        packages = packages.map { if (it.id == changed.id) it.copy(shown = shown) else it }
        store.scope.launch {
            val said = store.ask { it.showPackage(changed.id, shown) }
            if (said == null) {
                packages = before
            } else {
                store.say(said)
                store.songsChanged()
            }
        }
    }

    // With one package there is nothing to choose.
    if (packages.size < 2) return
    Column {
        SectionTitle(words("tab-packages"))
        Text(
            words("packages-shown-hint"),
            Modifier.padding(vertical = 8.dp),
            color = palette.textDim,
            style = MaterialTheme.typography.bodyMedium,
        )
        packages.forEach { entry ->
            PackageRow(
                entry.name,
                listOfNotNull(
                    entry.songs,
                    if (entry.uncurated) words("package-flag-uncurated") else null,
                    if (entry.linked) words("package-flag-linked") else null,
                ).joinToString(" · "),
                entry.shown,
            ) { show(entry, it) }
            RowLine()
        }
    }
}

/** The whole row is the switch. */
@Composable
private fun PackageRow(name: String, details: String, shown: Boolean, show: (Boolean) -> Unit) {
    Row(
        Modifier
            .toggleable(shown, role = Role.Switch, onValueChange = show)
            .heightIn(min = TouchTarget)
            .padding(vertical = 8.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(name, style = MaterialTheme.typography.bodyLarge)
            Text(details, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
        }
        Switch(shown, onCheckedChange = null)
    }
}
