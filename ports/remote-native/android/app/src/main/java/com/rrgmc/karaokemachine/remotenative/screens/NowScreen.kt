package com.rrgmc.karaokemachine.remotenative.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.ColumnScreen
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.app.TitledScreen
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
        ColumnScreen(title, maxWidth = 560.dp) {
            PlayerCard(now.player(store.position ?: now.position, store.offers, store.words), store::press)
        }
    } else {
        TitledScreen(title) { MachineAway() }
    }
}
