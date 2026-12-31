package com.rrgmc.karaokemachine.remotenative.host

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/**
 * A machine that kept an evening plays nothing until the host answers, so the question stands above both
 * halves of the tab.
 */
@Composable
fun KeptEvening(modifier: Modifier = Modifier) {
    val store = LocalStore.current
    val words = store.words
    Surface(
        modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = palette.nowSoft,
        contentColor = palette.text,
    ) {
        Column(Modifier.padding(16.dp), Arrangement.spacedBy(8.dp)) {
            Text(words("host-kept"), style = MaterialTheme.typography.bodyMedium)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                RemoteButton(
                    words("host-kept-continue"),
                    { store.scope.launch { store.continueEvening() } },
                    kind = ButtonKind.Main,
                )
                NewEveningButton()
            }
        }
    }
}

/** What a new evening takes away, and its button. */
@Composable
fun HostReset() {
    Column(Modifier.padding(16.dp, 24.dp, 16.dp, 16.dp), Arrangement.spacedBy(4.dp)) {
        Text(
            LocalStore.current.words("host-reset-hint"),
            color = palette.textDim,
            style = MaterialTheme.typography.bodyMedium,
        )
        NewEveningButton()
    }
}

/** Starts a new evening, after a question: it takes everybody's songs away. */
@Composable
private fun NewEveningButton() {
    val store = LocalStore.current
    val words = store.words
    var isAsking by rememberSaveable { mutableStateOf(false) }
    RemoteButton(words("host-reset"), { isAsking = true }, kind = ButtonKind.Destructive)
    if (isAsking) {
        HostQuestion(
            words("host-reset"),
            yes = words("host-reset-confirm"),
            close = { isAsking = false },
            hint = words("host-reset-hint"),
        ) { store.scope.launch { store.startNewEvening() } }
    }
}

/** Material's question before something that cannot be taken back. */
@Composable
fun HostQuestion(question: String, yes: String, close: () -> Unit, hint: String? = null, act: () -> Unit) {
    // A box behind it would get the focus back, and the keyboard would then cover what the answer changed.
    val focus = LocalFocusManager.current
    LaunchedEffect(Unit) { focus.clearFocus() }
    AlertDialog(
        close,
        confirmButton = {
            TextButton(
                {
                    close()
                    act()
                },
                colors = ButtonDefaults.textButtonColors(contentColor = palette.alert),
            ) { Text(yes) }
        },
        dismissButton = { TextButton(close) { Text(LocalStore.current.words("native-cancel")) } },
        title = { Text(question, style = MaterialTheme.typography.titleLarge) },
        text = hint?.let { { Text(it) } },
    )
}
