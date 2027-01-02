package com.rrgmc.karaokemachine.remotenative.host

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.HostSinger
import com.rrgmc.karaokemachine.remotenative.core.SingerChange
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.DOT
import com.rrgmc.karaokemachine.remotenative.pieces.ListHead
import com.rrgmc.karaokemachine.remotenative.pieces.MoreMenu
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.Singer
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** Whether phones may ask for songs, and the switch. What waits already keeps its turn. */
@Composable
fun HostDoor(accepting: Boolean) {
    val store = LocalStore.current
    val words = store.words
    Column(Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp), Arrangement.spacedBy(4.dp)) {
        Text(
            if (accepting) words("host-accepting-on") else words("host-accepting-off"),
            color = if (accepting) palette.textDim else palette.now,
            style = MaterialTheme.typography.bodyMedium,
        )
        RemoteButton(
            if (accepting) words("host-accepting-stop") else words("host-accepting-start"),
            { store.scope.launch { store.acceptRequests(!accepting) } },
            kind = if (accepting) ButtonKind.Plain else ButtonKind.Main,
        )
    }
}

/** Everybody who sings tonight. A tap on a name puts it in the form. */
fun LazyListScope.hostSingers(store: RemoteStore, singers: List<HostSinger>, pick: (String) -> Unit) {
    item("singers") { ListHead(store.words("host-singers")) }
    if (singers.isEmpty()) {
        item("no-singers") { HostNothing(store.words("host-singers-none")) }
    } else {
        items(singers, { "singer-${it.id}" }) { singer ->
            Column(Modifier.animateItem()) {
                HostSingerRow(singer, singers.filter { it.id != singer.id }) { pick(singer.label) }
                RowLine()
            }
        }
    }
}

/** [others] are the singers that this one can be merged into. */
@Composable
private fun HostSingerRow(singer: HostSinger, others: List<HostSinger>, pick: () -> Unit) {
    val store = LocalStore.current
    val words = store.words
    var isAsking by rememberSaveable { mutableStateOf(false) }
    Row(Modifier.padding(end = 16.dp), verticalAlignment = Alignment.CenterVertically) {
        // The form finds a singer by name, so a guest with none is not picked for it.
        val press = if (singer.named) {
            Modifier.clickable(onClickLabel = words("host-pick-singer"), role = Role.Button, onClick = pick)
        } else {
            Modifier.semantics(mergeDescendants = true) {}
        }
        Column(
            Modifier.weight(1f).then(press).heightIn(min = 64.dp).padding(start = 16.dp, top = 8.dp, bottom = 8.dp),
            Arrangement.Center,
        ) {
            Text(
                singer.label,
                color = Singer(singer.label, singer.color).ink(palette),
                fontWeight = FontWeight.SemiBold,
                style = MaterialTheme.typography.bodyLarge,
            )
            Text(
                listOfNotNull(if (singer.phone) null else words("host-no-phone"), singer.counts).joinToString(DOT),
                color = palette.textDim,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        Row(Modifier.offset(x = 4.dp)) {
            MoreMenu(
                words("row-actions-extra"),
                store.actionsOn(singer, others) { isAsking = true },
                spoken = "${words("row-actions-extra")}, ${singer.label}",
            )
        }
    }
    if (isAsking) {
        HostQuestion(
            words("native-singer-remove", "name" to singer.label),
            yes = words("host-remove"),
            close = { isAsking = false },
        ) { store.scope.launch { store.changeSinger(singer.id, SingerChange.Remove) } }
    }
}

private fun RemoteStore.actionsOn(singer: HostSinger, others: List<HostSinger>, remove: () -> Unit) = buildList {
    if (singer.named) {
        add(
            RowAction(words("host-reissue"), R.drawable.icon_person) {
                scope.launch { moveToAnotherPhone(singer) }
            },
        )
    }
    if (others.isNotEmpty()) {
        add(
            RowAction(
                words("host-merge"),
                R.drawable.icon_right,
                choices = others.map { other ->
                    RowAction(other.label) {
                        scope.launch { changeSinger(singer.id, SingerChange.Merge(other.id)) }
                    }
                },
            ),
        )
    }
    add(RowAction(words("host-remove"), R.drawable.icon_close, isDestructive = true, perform = remove))
}
