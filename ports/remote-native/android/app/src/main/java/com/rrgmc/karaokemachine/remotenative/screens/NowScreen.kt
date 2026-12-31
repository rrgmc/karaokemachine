package com.rrgmc.karaokemachine.remotenative.screens

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.ColumnScreen
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.app.TitledScreen
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerCard
import com.rrgmc.karaokemachine.remotenative.sing.MachineAway
import com.rrgmc.karaokemachine.remotenative.sing.player
import com.rrgmc.karaokemachine.remotenative.sing.press

/**
 * The song that plays and the controls that change how it sounds. What ends somebody's turn is on the
 * Queue tab.
 */
@Composable
fun NowScreen() {
    val store = LocalStore.current
    val title = AppTab.Now.title(store.words)
    val now = store.now
    if (store.reach == Reach.Here && now != null) {
        ColumnScreen(title, maxWidth = 560.dp) { Card(store, now) }
    } else {
        TitledScreen(title) { MachineAway() }
    }
}

/** The same card, for the sheet over a screen that has no tab for it. */
@Composable
fun NowSheet() {
    val store = LocalStore.current
    val now = store.now
    if (store.reach == Reach.Here && now != null) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(16.dp)) { Card(store, now) }
    } else {
        MachineAway()
    }
}

@Composable
private fun Card(store: RemoteStore, now: NowCard) = PlayerCard(
    now.player(store.position ?: now.position, store.offers, store.words, store.queue.firstOrNull()),
    store::press,
)
