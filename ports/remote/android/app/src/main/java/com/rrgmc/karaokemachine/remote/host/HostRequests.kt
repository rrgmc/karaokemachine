package com.rrgmc.karaokemachine.remotenative.host

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.RequestChange
import com.rrgmc.karaokemachine.remotenative.core.WaitingSong
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.CircleGap
import com.rrgmc.karaokemachine.remotenative.pieces.ListHead
import com.rrgmc.karaokemachine.remotenative.pieces.QueueRow
import com.rrgmc.karaokemachine.remotenative.pieces.RowButton
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.largeText
import com.rrgmc.karaokemachine.remotenative.sing.shown
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** The songs that wait for a turn, each with the host's three answers. */
fun LazyListScope.hostRequests(store: RemoteStore, waiting: List<WaitingSong>) {
    item("requests") {
        val count = if (waiting.isEmpty()) "" else " (${waiting.size})"
        ListHead(store.words("host-waiting") + count)
    }
    if (waiting.isEmpty()) {
        item("no-requests") { HostNothing(store.words("host-waiting-none")) }
    } else {
        items(waiting, { "request-${it.id}" }) { song ->
            Column(Modifier.animateItem()) {
                HostRequest(song)
                RowLine()
            }
        }
    }
}

/** A list of the host's with nothing in it. Another list stands beside it, so this one takes one line. */
@Composable
fun HostNothing(text: String) = Text(
    text,
    Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
    color = palette.textDim,
    style = MaterialTheme.typography.bodyMedium,
)

@Composable
private fun HostRequest(song: WaitingSong) {
    val store = LocalStore.current
    val words = store.words
    val row = @Composable { modifier: Modifier -> QueueRow(song.shown(store), modifier) }
    val answers = @Composable {
        Answer(song, words("host-accept-next"), R.drawable.icon_up, ButtonKind.Soft, RequestChange.ACCEPT_NEXT)
        Answer(song, words("host-accept"), R.drawable.icon_plus, ButtonKind.Main, RequestChange.ACCEPT)
        Answer(song, words("host-decline"), R.drawable.icon_close, ButtonKind.Destructive, RequestChange.DECLINE)
    }
    if (largeText) {
        Column(Modifier.padding(bottom = 8.dp)) {
            row(Modifier)
            Row(Modifier.padding(horizontal = 16.dp), Arrangement.spacedBy(CircleGap)) { answers() }
        }
    } else {
        Row(verticalAlignment = Alignment.CenterVertically) {
            row(Modifier.weight(1f))
            Row(Modifier.padding(end = 16.dp), Arrangement.spacedBy(CircleGap)) { answers() }
        }
    }
}

/** What each does is not to be taken back, so it says the song as well for TalkBack. */
@Composable
private fun Answer(song: WaitingSong, label: String, icon: Int, kind: ButtonKind, change: RequestChange) {
    val store = LocalStore.current
    RowButton(
        label,
        icon,
        { store.scope.launch { store.decide(song.id, change) } },
        kind = kind,
        spoken = "$label, ${song.title}",
    )
}
