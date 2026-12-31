package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.ScrollingColumn
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.app.TabPage
import com.rrgmc.karaokemachine.remotenative.app.place
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.LoadingState
import com.rrgmc.karaokemachine.remotenative.pieces.Offer

/**
 * The app before it holds a song list: it looks for a machine, offers to type an address, and shows the
 * list arriving. The tabs take its place by themselves.
 */
@Composable
fun FirstStartScreen() {
    val store = LocalStore.current
    val model = store.machine
    LaunchedEffect(model) { model.lookForFirst() }
    // No tab names this screen yet, so its first line does.
    TabPage(store.words("tab-machine")) {
        ScrollingColumn(maxWidth = 480.dp) {
            SectionTitle(store.words("tab-machine"))
            val connection = store.connection
            if (store.isCopying) {
                (connection.name ?: connection.place)?.let { MachineName(it, null) }
                CopyingState(store.copying)
            } else {
                FirstState(store, model)
                OtherMachines(model, hasOne = connection.address != null)
                AddressField(model)
            }
        }
    }
}

private val RemoteStore.isCopying: Boolean
    get() = when (copying) {
        is CopyProgress.Asking -> connection.online
        is CopyProgress.Songs -> true
        is CopyProgress.Idle, is CopyProgress.Done, is CopyProgress.Failed -> false
    }

@Composable
private fun FirstState(store: RemoteStore, model: MachineModel) {
    val words = store.words
    val connection = store.connection
    val failed = (store.copying as? CopyProgress.Failed)?.takeIf { connection.online }
    when {
        store.isNetworkDenied -> NetworkDenied()
        connection.address == null && model.others.isNotEmpty() && model.work == null ->
            Text(words("native-several-found"), style = MaterialTheme.typography.bodyLarge)
        model.work == MachineModel.Work.Searching || (!model.hasLooked && connection.address == null) ->
            LoadingState(words("connection-looking"))
        failed != null -> EmptyState(
            R.drawable.icon_alert,
            failed.said.text,
            offer = Offer(words("native-try-again"), model::copySongs),
        )
        connection.online || model.work == MachineModel.Work.Connecting ->
            LoadingState(words("connection-connecting"))
        else -> EmptyState(
            R.drawable.icon_search,
            if (connection.address == null) words("offline-none-found") else words("offline-not-answering"),
            hint = connection.place,
            offer = if (model.canSearch) Offer(words("machine-rescan-button"), model::search) else null,
        )
    }
}
