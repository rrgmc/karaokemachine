package com.rrgmc.karaokemachine.remotenative.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.ListWidth
import com.rrgmc.karaokemachine.remotenative.app.LocalHasSidebar
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.QueueRecord
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore.Reach
import com.rrgmc.karaokemachine.remotenative.app.TabPage
import com.rrgmc.karaokemachine.remotenative.core.HostLists
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.host.HostDoor
import com.rrgmc.karaokemachine.remotenative.host.HostModel.Part
import com.rrgmc.karaokemachine.remotenative.host.HostReset
import com.rrgmc.karaokemachine.remotenative.host.KeptEvening
import com.rrgmc.karaokemachine.remotenative.host.hostForm
import com.rrgmc.karaokemachine.remotenative.host.hostRequests
import com.rrgmc.karaokemachine.remotenative.host.hostSingers
import com.rrgmc.karaokemachine.remotenative.pieces.ListHead
import com.rrgmc.karaokemachine.remotenative.pieces.NowPlayingText
import com.rrgmc.karaokemachine.remotenative.pieces.OpenTransport
import com.rrgmc.karaokemachine.remotenative.pieces.Reorder
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.SegmentSwitch
import com.rrgmc.karaokemachine.remotenative.pieces.TransportTiles
import com.rrgmc.karaokemachine.remotenative.pieces.rememberReorder
import com.rrgmc.karaokemachine.remotenative.sing.MachineAway
import com.rrgmc.karaokemachine.remotenative.sing.dragQueue
import com.rrgmc.karaokemachine.remotenative.sing.everybodysQueue
import com.rrgmc.karaokemachine.remotenative.sing.nowPlaying
import com.rrgmc.karaokemachine.remotenative.sing.press
import com.rrgmc.karaokemachine.remotenative.sing.transport

/**
 * The host's evening. It has two halves: the queue with the requests that wait for a turn, and the singers
 * with the form that adds a song for one of them. A window as wide as a tablet shows each half in two
 * columns.
 */
@Composable
fun HostScreen() {
    val store = LocalStore.current
    TabPage(AppTab.Host.title(store.words)) {
        val now = store.now
        val evening = store.host
        when {
            store.reach != Reach.Here || now == null -> MachineAway()
            evening == null -> Box(Modifier.fillMaxSize(), Alignment.Center) { CircularProgressIndicator() }
            // Only a window with a sidebar has two columns: a phone on its side is as wide, and what stands
            // above the columns would leave them no height.
            else -> BoxWithConstraints {
                if (LocalHasSidebar.current && maxWidth >= 700.dp) {
                    TwoColumns(store, now, evening)
                } else {
                    ListWidth { OneColumn(store, now, evening, it) }
                }
            }
        }
    }
}

@Composable
private fun OneColumn(store: RemoteStore, now: NowCard, evening: HostLists, side: Dp) {
    val scroll = rememberLazyListState()
    val order = rememberReorder(scroll, store.queue, QueueRecord::id, store::dragQueue)
    BringForm(scroll, before = if (evening.kept) 3 else 2)
    LazyColumn(Modifier.fillMaxSize(), scroll, PaddingValues(horizontal = side)) {
        item("now") { Playing(store, now) }
        if (evening.kept) item("kept") { KeptEvening(Modifier.padding(16.dp, 8.dp)) }
        item("parts") { Parts(store) }
        when (store.hosting.part) {
            Part.Queue -> {
                queue(store, order)
                hostRequests(store, evening.waiting)
            }
            Part.Singers -> {
                hostForm(store, evening.singers)
                item("door") { HostDoor(evening.accepting) }
                hostSingers(store, evening.singers, store.hosting::pick)
                item("reset") { HostReset() }
            }
        }
    }
}

@Composable
private fun TwoColumns(store: RemoteStore, now: NowCard, evening: HostLists) = Column {
    Playing(store, now)
    if (evening.kept) KeptEvening(Modifier.padding(16.dp, 8.dp))
    Parts(store)
    Row(Modifier.weight(1f).padding(horizontal = 16.dp), Arrangement.spacedBy(16.dp)) {
        val column = Modifier.weight(1f).fillMaxHeight()
        when (store.hosting.part) {
            Part.Queue -> {
                val left = rememberLazyListState()
                val order = rememberReorder(left, store.queue, QueueRecord::id, store::dragQueue)
                LazyColumn(column, left) { queue(store, order) }
                LazyColumn(column) { hostRequests(store, evening.waiting) }
            }
            Part.Singers -> {
                val left = rememberLazyListState()
                BringForm(left, before = 0)
                LazyColumn(column, left) {
                    hostForm(store, evening.singers)
                    item("door") { HostDoor(evening.accepting) }
                    item("reset") { HostReset() }
                }
                LazyColumn(column) { hostSingers(store, evening.singers, store.hosting::pick) }
            }
        }
    }
}

/** Shows the form when somebody types in it next. A list holds only what is on the screen. */
@Composable
private fun BringForm(scroll: LazyListState, before: Int) {
    val next = LocalStore.current.hosting.next
    LaunchedEffect(next) { if (next != null) scroll.scrollToItem(before) }
}

private fun LazyListScope.queue(store: RemoteStore, order: Reorder<QueueRecord>) {
    item("queue") { ListHead(store.words("tab-queue")) }
    // Always, and with no switch for it: to correct the queue is what this tab is for.
    everybodysQueue(store, order, isEditing = true)
}

/** What plays, and the transport. It never folds here: a host skips and stops all night. */
@Composable
private fun Playing(store: RemoteStore, now: NowCard) {
    Column(Modifier.padding(horizontal = 16.dp), Arrangement.spacedBy(8.dp)) {
        if (LocalHasSidebar.current) {
            // One line, because the lists under it have less height.
            OpenTransport(
                now.nowPlaying(store.words),
                now.transport(store.offers, store.words),
                store::press,
                Modifier.padding(top = 8.dp),
            )
            RowLine()
            return@Column
        }
        NowPlayingText(
            now.nowPlaying(store.words),
            Modifier.padding(top = 8.dp),
            titleStyle = MaterialTheme.typography.titleLarge,
        )
        now.transport(store.offers, store.words)?.let { TransportTiles(it, store::press) }
        RowLine()
    }
}

@Composable
private fun Parts(store: RemoteStore) {
    val words = store.words
    Box(Modifier.fillMaxWidth().padding(16.dp, 8.dp), Alignment.Center) {
        SegmentSwitch(
            listOf(Part.Queue to words("tab-queue"), Part.Singers to words("host-singers")),
            store.hosting.part,
            { store.hosting.part = it },
            Modifier.widthIn(max = 480.dp),
        )
    }
}
