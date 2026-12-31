package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalOpenSettings
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.withoutScheme
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.FoundMachine
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.LoadingState
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.largeText
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The box for a machine's address, and what an address typed here means. */
@Composable
fun AddressField(model: MachineModel) {
    val words = LocalStore.current.words
    val focus = LocalFocusManager.current
    val connect = {
        focus.clearFocus()
        model.connect()
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        OutlinedTextField(
            model.address,
            { model.address = it },
            Modifier.fillMaxWidth(),
            label = { Text(words("machine-address")) },
            placeholder = { Text(words("machine-address-example")) },
            supportingText = { Text(words("machine-pin-hint")) },
            keyboardOptions = KeyboardOptions(
                KeyboardCapitalization.None,
                autoCorrectEnabled = false,
                keyboardType = KeyboardType.Uri,
                imeAction = ImeAction.Go,
            ),
            keyboardActions = KeyboardActions { connect() },
            singleLine = true,
            shape = MaterialTheme.shapes.medium,
        )
        RemoteButton(
            words("machine-save"),
            connect,
            kind = ButtonKind.Main,
            enabled = model.work == null,
            isBusy = model.work == MachineModel.Work.Connecting,
        )
    }
}

/**
 * The other machines that a search found, each with a button that moves to it. [hasOne] is whether this
 * phone has a machine that the others stand beside.
 */
@Composable
fun OtherMachines(model: MachineModel, hasOne: Boolean = true) {
    if (model.others.isEmpty()) return
    val words = LocalStore.current.words
    Column {
        if (hasOne) {
            Text(
                words("machine-also-on-network"),
                Modifier.padding(bottom = 4.dp).semantics { heading() },
                style = MaterialTheme.typography.titleSmall,
            )
        }
        model.others.forEach { machine ->
            MachineRow(machine, if (hasOne) words("machine-use-instead") else words("machine-use"), model)
            RowLine()
        }
    }
}

@Composable
private fun MachineRow(machine: FoundMachine, use: String, model: MachineModel) {
    val place = machine.address.withoutScheme
    val button = @Composable {
        RemoteButton(
            use,
            { model.use(machine) },
            Modifier.semantics { contentDescription = "$use, ${machine.name ?: place}" },
            enabled = model.work == null,
        )
    }
    if (largeText) {
        Column(Modifier.padding(vertical = 8.dp), Arrangement.spacedBy(8.dp)) {
            MachineName(machine.name, place)
            button()
        }
    } else {
        Row(
            Modifier.padding(vertical = 8.dp),
            Arrangement.spacedBy(8.dp),
            Alignment.CenterVertically,
        ) {
            MachineName(machine.name, place, Modifier.weight(1f))
            button()
        }
    }
}

/** A machine: the name that its owner gave it, and the address under it. */
@Composable
fun MachineName(name: String?, address: String?, modifier: Modifier = Modifier) {
    val title = MaterialTheme.typography.titleMedium
    Column(modifier.semantics(mergeDescendants = true) {}) {
        if (name != null) Text(name, fontWeight = FontWeight.SemiBold, style = title)
        if (address != null) {
            if (name == null) {
                Text(address, fontWeight = FontWeight.SemiBold, style = title)
            } else {
                Text(address, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}

/** How far the copy of the song list is. It draws nothing while nothing is copied. */
@Composable
fun CopyingState(progress: CopyProgress) {
    val words = LocalStore.current.words
    when (progress) {
        is CopyProgress.Asking -> LoadingState(words("native-copy-asking"))
        is CopyProgress.Songs -> {
            val of = progress.of?.takeIf { it > 0 }
            if (of == null) {
                LoadingState(words("native-copy-songs", "copied" to progress.copied))
            } else {
                LoadingState(
                    words("native-copy-songs-of", "copied" to progress.copied, "of" to of),
                    fraction = progress.copied.toFloat() / of,
                )
            }
        }
        is CopyProgress.Idle, is CopyProgress.Done, is CopyProgress.Failed -> {}
    }
}

/** Android refuses this app the home network, and where that is changed. */
@Composable
fun NetworkDenied() {
    val words = LocalStore.current.words
    EmptyState(
        R.drawable.icon_alert,
        words("native-network-denied"),
        hint = words("native-nearby-denied-hint"),
        offer = Offer(words("native-nearby-open-settings"), LocalOpenSettings.current),
    )
}
