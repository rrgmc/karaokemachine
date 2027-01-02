package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.core.NewerVersion
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.TouchTarget
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** Setup's part about newer releases. An app that a store updates has none. */
@Composable
fun UpdatesSection() {
    val store = LocalStore.current
    val model = store.updates
    val words = store.words
    // The sentences are the session's, in the language of the moment.
    LaunchedEffect(store.phase, words) { model.read() }
    val card = model.card ?: return
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        SectionTitle(words("updates-heading"))
        val said = if (model.isChecking) words("updates-checking") else card.outcome
        Column(
            Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            card.newer?.let { Newer(it) { model.skip(it.version) } }
            said?.let { Hint(it) }
        }
        card.checkedOn?.let { Hint(it) }
        RemoteButton(words("updates-check-now"), model::check, isBusy = model.isChecking)
        Row(
            Modifier
                .fillMaxWidth()
                .toggleable(card.automatic, role = Role.Switch, onValueChange = model::checkDaily)
                .heightIn(min = TouchTarget),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(words("updates-automatic"), Modifier.weight(1f).padding(end = 12.dp))
            Switch(
                card.automatic,
                onCheckedChange = null,
                colors = SwitchDefaults.colors(
                    checkedThumbColor = palette.raised,
                    checkedTrackColor = palette.action,
                    uncheckedTrackColor = palette.surface,
                ),
            )
        }
        if (card.declined) Hint(words("updates-declined"))
    }
}

@Composable
private fun Newer(newer: NewerVersion, skip: () -> Unit) {
    val words = LocalStore.current.words
    val links = LocalUriHandler.current
    Text(newer.said, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.titleMedium)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        RemoteButton(words("updates-release-page"), { links.openUri(newer.page) }, kind = ButtonKind.Main)
        RemoteButton(words("updates-skip"), skip, kind = ButtonKind.Plain)
    }
}

@Composable
private fun Hint(text: String) = Text(text, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
