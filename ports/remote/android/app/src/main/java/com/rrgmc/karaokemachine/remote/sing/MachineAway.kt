package com.rrgmc.karaokemachine.remotenative.sing

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.LoadingState
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.theme.palette

/**
 * What *Now* and *Queue* show while there is nothing true to show: the song and the queue are the
 * machine's, and old ones would look like the present.
 *
 * The list of songs is on the device, so the Songs tab goes on as before.
 */
@Composable
fun MachineAway() {
    val store = LocalStore.current
    val words = store.words
    Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
        if (store.reach == Reach.Lost) {
            EmptyState(
                R.drawable.icon_alert,
                store.lostReason,
                hint = listOfNotNull(store.retrying, words("native-lost-hint")).joinToString("\n\n"),
                offer = Offer(words("native-try-again"), store::tryAgain),
                tint = palette.alert,
            )
        } else {
            LoadingState(
                if (store.connection.address == null) words("connection-looking") else words("reconnecting"),
            )
        }
    }
}
