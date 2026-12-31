package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.app.place
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** Setup's part about the machine: which one, another search, another address, and the song list again. */
@Composable
fun MachineSection() {
    val store = LocalStore.current
    val model = store.machine
    val words = store.words
    // The card says how this phone came to the machine, and the count of its songs.
    LaunchedEffect(store.connection, store.songsVersion) { model.read() }
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        SectionTitle(words("tab-machine"))
        if (store.isNetworkDenied) NetworkDenied()
        MachineCard(store, model)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (model.canSearch) {
                Step(words("machine-rescan-button"), MachineModel.Work.Searching, model, model::search)
            }
            Step(words("machine-refresh"), MachineModel.Work.Copying, model, model::copySongs)
            // Both are the machine's own pages, so they need it to answer.
            if (store.connection.online) {
                Page(words("machine-open-browser"), model.card?.webPage)
                Page(words("book-link"), model.card?.songBook)
            }
        }
        CopyingState(store.copying)
        OtherMachines(model)
        AddressField(model)
    }
}

@Composable
private fun MachineCard(store: RemoteStore, model: MachineModel) {
    val words = store.words
    val connection = store.connection
    val color = if (connection.online) palette.good else palette.alert
    Column(
        Modifier.semantics(mergeDescendants = true) {},
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.size(10.dp).background(color, CircleShape))
            Text(
                if (connection.online) words("machine-connected") else words("not-connected"),
                color = color,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        MachineName(connection.name, connection.place ?: words("machine-none"))
        if (model.card?.stays == true) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Mark(R.drawable.icon_check, size = 14.dp, tint = palette.textDim)
                Text(words("pinned"), color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
            }
        }
        model.card?.let { card ->
            Text(
                listOfNotNull(card.how, card.songs).joinToString(" · "),
                color = palette.textDim,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
    }
}

/** Opens one of the machine's pages in a browser. A machine that has no such page has no [address]. */
@Composable
private fun Page(title: String, address: String?) {
    if (address == null) return
    val links = LocalUriHandler.current
    RemoteButton(title, { links.openUri(address) }, kind = ButtonKind.Plain)
}

@Composable
private fun Step(title: String, work: MachineModel.Work, model: MachineModel, start: () -> Unit) =
    RemoteButton(title, start, enabled = model.work == null, isBusy = model.work == work)
