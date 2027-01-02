package com.rrgmc.karaokemachine.remote.screens

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remote.app.AppTab
import com.rrgmc.karaokemachine.remote.app.LocalStore
import com.rrgmc.karaokemachine.remote.app.RemoteStore
import com.rrgmc.karaokemachine.remote.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remote.app.ScrollingColumn
import com.rrgmc.karaokemachine.remote.app.TabPage
import com.rrgmc.karaokemachine.remote.core.NowCard
import com.rrgmc.karaokemachine.remote.pieces.PlayerCard
import com.rrgmc.karaokemachine.remote.sing.MachineAway
import com.rrgmc.karaokemachine.remote.sing.player
import com.rrgmc.karaokemachine.remote.sing.press

/**
 * The song that plays and the controls that change how it sounds. What ends somebody's turn is on the
 * Queue tab.
 */
@Composable
fun NowScreen() {
    val store = LocalStore.current
    val now = store.now
    TabPage(AppTab.Now.title(store.words)) {
        if (store.reach == Reach.Here && now != null) {
            ScrollingColumn(maxWidth = 560.dp) { Card(store, now) }
        } else {
            MachineAway()
        }
    }
}

/** The same card, for the sheet over another screen. */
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
