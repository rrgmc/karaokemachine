package com.rrgmc.karaokemachine.remotenative.screens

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
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.QueueRecord
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.app.TitledScreen
import com.rrgmc.karaokemachine.remotenative.core.MySong
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.core.QueueMove
import com.rrgmc.karaokemachine.remotenative.core.WaitingSong
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.ListHead
import com.rrgmc.karaokemachine.remotenative.pieces.MiniTransport
import com.rrgmc.karaokemachine.remotenative.pieces.MySongRow
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.QueueEntry
import com.rrgmc.karaokemachine.remotenative.pieces.QueueRow
import com.rrgmc.karaokemachine.remotenative.pieces.Reorder
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.Singer
import com.rrgmc.karaokemachine.remotenative.pieces.SwipeRow
import com.rrgmc.karaokemachine.remotenative.pieces.rememberReorder
import com.rrgmc.karaokemachine.remotenative.sing.MachineAway
import com.rrgmc.karaokemachine.remotenative.sing.dragQueue
import com.rrgmc.karaokemachine.remotenative.sing.nowPlaying
import com.rrgmc.karaokemachine.remotenative.sing.press
import com.rrgmc.karaokemachine.remotenative.sing.transport
import com.rrgmc.karaokemachine.remotenative.sing.withdraw
import kotlinx.coroutines.launch

/** What plays, this phone's own songs, everybody's queue, and the songs that wait for a turn. */
@Composable
fun QueueScreen() {
    val store = LocalStore.current
    TitledScreen(AppTab.Queue.title(store.words)) {
        val now = store.now
        if (store.reach == Reach.Here && now != null) QueueList(store, now) else MachineAway()
    }
}

@Composable
private fun QueueList(store: RemoteStore, now: NowCard) {
    // The transport ends somebody's turn, so it is folded away again whenever the tab is left.
    var showsTransport by remember { mutableStateOf(false) }
    var showsWaiting by rememberSaveable { mutableStateOf(false) }
    val scroll = rememberLazyListState()
    val order = rememberReorder(scroll, store.queue, QueueRecord::id, store::dragQueue)
    val words = store.words
    LazyColumn(Modifier.fillMaxSize(), scroll) {
        item("now") {
            MiniTransport(
                now.nowPlaying(words),
                now.transport(store.offers, words),
                show = words("transport-show"),
                hide = words("native-transport-hide"),
                showsTransport,
                { showsTransport = it },
                store::press,
                Modifier.padding(horizontal = 16.dp),
            )
        }
        ownSongs(store)
        everybodysQueue(store, order)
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
    // The queue is everybody's, and with no heading it would read as more of these.
    item("all") { ListHead(words("mine-queue-heading")) }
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

private fun LazyListScope.everybodysQueue(store: RemoteStore, order: Reorder<QueueRecord>) {
    if (store.queue.isEmpty()) {
        item("empty") {
            val words = store.words
            EmptyState(
                R.drawable.icon_queue,
                "${words("queue-empty-hint")} +.",
                offer = Offer(words("native-find-song")) { store.show(AppTab.Songs) },
            )
        }
        return
    }
    items(order.rows, QueueRecord::id) { entry ->
        val moves = if (store.offers.changeTheQueue) {
            with(order) { Modifier.moves(this@items, entry.id) }
        } else {
            Modifier.animateItem()
        }
        val actions = store.actionsOn(entry)
        // *Remove* is the last of them.
        SwipeRow(actions.lastOrNull(), moves) {
            QueueRow(entry.shown(store), store.words("row-actions-extra"), actions = actions)
        }
        RowLine()
    }
}

private fun LazyListScope.waitingSongs(store: RemoteStore, isOpen: Boolean, setOpen: (Boolean) -> Unit) {
    if (store.waiting.isEmpty()) return
    item("waiting") {
        ListHead("${store.words("host-waiting")} (${store.waiting.size})", isOpen = isOpen, setOpen = setOpen)
    }
    if (isOpen) {
        items(store.waiting, { "waiting-${it.id}" }) { song ->
            QueueRow(song.shown(store), "")
            RowLine()
        }
    }
}

private fun RemoteStore.mine(singer: Long?): String? =
    if (singer != null && singer in mySongs?.singers.orEmpty()) words("mine-heading") else null

private fun QueueRecord.shown(store: RemoteStore) =
    QueueEntry(title, place, artist, singer?.let { Singer(it, singerColor) }, wait, store.mine(singerId))

private fun WaitingSong.shown(store: RemoteStore) =
    QueueEntry(title, singer = Singer(singer, singerColor), mine = store.mine(singerId))

private fun RemoteStore.actionsOn(entry: QueueRecord): List<RowAction> {
    if (!offers.changeTheQueue) return emptyList()
    fun change(move: QueueMove): () -> Unit = { scope.launch { change(entry.id, move) } }
    return listOf(
        RowAction(
            words("queue-move-up"), R.drawable.icon_up, isEnabled = entry.canMoveUp, perform = change(QueueMove.Up),
        ),
        RowAction(
            words("queue-move-down"),
            R.drawable.icon_down,
            isEnabled = entry.canMoveDown,
            perform = change(QueueMove.Down),
        ),
        RowAction(
            words("queue-remove"),
            R.drawable.icon_close,
            isDestructive = true,
            isEnabled = entry.canRemove,
            perform = change(QueueMove.Remove),
        ),
    )
}
