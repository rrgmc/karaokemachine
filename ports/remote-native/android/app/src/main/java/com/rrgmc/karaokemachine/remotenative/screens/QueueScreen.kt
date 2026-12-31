package com.rrgmc.karaokemachine.remotenative.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.ListWidth
import com.rrgmc.karaokemachine.remotenative.app.LocalHasSidebar
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.QueueRecord
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.app.TabPage
import com.rrgmc.karaokemachine.remotenative.core.MySong
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.pieces.ExtraSwitch
import com.rrgmc.karaokemachine.remotenative.pieces.ListHead
import com.rrgmc.karaokemachine.remotenative.pieces.MiniTransport
import com.rrgmc.karaokemachine.remotenative.pieces.MySongRow
import com.rrgmc.karaokemachine.remotenative.pieces.QueueRow
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.SwipeRow
import com.rrgmc.karaokemachine.remotenative.pieces.WideMiniTransport
import com.rrgmc.karaokemachine.remotenative.pieces.rememberReorder
import com.rrgmc.karaokemachine.remotenative.sing.MachineAway
import com.rrgmc.karaokemachine.remotenative.sing.dragQueue
import com.rrgmc.karaokemachine.remotenative.sing.everybodysQueue
import com.rrgmc.karaokemachine.remotenative.sing.nowPlaying
import com.rrgmc.karaokemachine.remotenative.sing.press
import com.rrgmc.karaokemachine.remotenative.sing.shown
import com.rrgmc.karaokemachine.remotenative.sing.transport
import com.rrgmc.karaokemachine.remotenative.sing.withdraw
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/**
 * What plays with what ends it, this phone's own songs, everybody's queue, and the songs that wait for a turn.
 */
@Composable
fun QueueScreen() {
    val store = LocalStore.current
    TabPage(AppTab.Queue.title(store.words)) {
        val now = store.now
        if (store.reach == Reach.Here && now != null) ListWidth { QueueList(store, now, it) } else MachineAway()
    }
}

@Composable
private fun QueueList(store: RemoteStore, now: NowCard, side: Dp) {
    // The transport ends somebody's turn, so it is folded away again whenever the tab is left.
    var showsTransport by remember { mutableStateOf(false) }
    // So is this one: a phone that goes back into a pocket changes nobody's turn.
    var isEditing by remember { mutableStateOf(false) }
    var showsWaiting by rememberSaveable { mutableStateOf(false) }
    val scroll = rememberLazyListState()
    val order = rememberReorder(scroll, store.queue, QueueRecord::id, store::dragQueue)
    val words = store.words
    val hasSidebar = LocalHasSidebar.current
    LazyColumn(Modifier.fillMaxSize(), scroll, PaddingValues(horizontal = side)) {
        item("now") {
            val card = now.nowPlaying(words)
            val transport = now.transport(store.offers, words)
            val show = words("transport-show")
            val hide = words("native-transport-hide")
            val place = Modifier.padding(horizontal = 16.dp)
            if (hasSidebar) {
                WideMiniTransport(card, transport, show, hide, showsTransport, { showsTransport = it }, store::press, place)
            } else {
                MiniTransport(card, transport, show, hide, showsTransport, { showsTransport = it }, store::press, place)
            }
        }
        ownSongs(store)
        val switch = store.offers.changeTheQueue && store.queue.isNotEmpty()
        // The queue is everybody's, and under this phone's own songs it would read as more of them.
        if (switch || store.hasOwnSongs) {
            stickyHeader("all") { QueueHead(store, if (switch) isEditing else null) { isEditing = it } }
        }
        everybodysQueue(store, order, isEditing)
        waitingSongs(store, showsWaiting) { showsWaiting = it }
    }
}

private fun LazyListScope.ownSongs(store: RemoteStore) {
    val words = store.words
    val mine = store.mySongs?.takeIf { it.songs.isNotEmpty() } ?: return
    item("mine") { ListHead(words("mine-heading")) }
    items(mine.songs, { "mine-${it.id}" }) { song ->
        OwnSongRow(store, song, if (mine.several) song.singer else null)
        RowLine()
    }
}

private val RemoteStore.hasOwnSongs get() = mySongs?.songs?.isNotEmpty() == true

/**
 * The heading of everybody's queue, with the one ⋯ that shows the buttons of its rows. It stays while the queue
 * scrolls under it. [isEditing] is none for a phone that may not change the queue.
 */
@Composable
private fun QueueHead(store: RemoteStore, isEditing: Boolean?, edit: (Boolean) -> Unit) {
    Row(Modifier.background(palette.screen)) {
        ListHead(store.words("mine-queue-heading"), Modifier.weight(1f))
        if (isEditing != null) {
            ExtraSwitch(store.words("row-actions"), isEditing, edit, Modifier.padding(end = 16.dp, top = 12.dp))
        }
    }
}

@Composable
private fun OwnSongRow(store: RemoteStore, song: MySong, singer: String?) {
    val title = store.words("mine-withdraw")
    val cancel = if (song.open && store.offers.askForSongs) {
        RowAction(title, R.drawable.icon_close, isDestructive = true) {
            store.scope.launch { store.withdraw(song.id) }
        }
    } else {
        null
    }
    SwipeRow(cancel) {
        MySongRow(song.title, song.state, title, singer = singer, cancel = cancel?.perform)
    }
}

private fun LazyListScope.waitingSongs(store: RemoteStore, isOpen: Boolean, setOpen: (Boolean) -> Unit) {
    if (store.waiting.isEmpty()) return
    item("waiting") {
        ListHead("${store.words("host-waiting")} (${store.waiting.size})", isOpen = isOpen, setOpen = setOpen)
    }
    if (isOpen) {
        items(store.waiting, { "waiting-${it.id}" }) { song ->
            QueueRow(song.shown(store))
            RowLine()
        }
    }
}
