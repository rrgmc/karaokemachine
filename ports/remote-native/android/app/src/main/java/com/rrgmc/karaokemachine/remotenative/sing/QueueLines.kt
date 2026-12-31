package com.rrgmc.karaokemachine.remotenative.sing

import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.ui.Modifier
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.QueueRecord
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.QueueMove
import com.rrgmc.karaokemachine.remotenative.core.WaitingSong
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.QueueEntry
import com.rrgmc.karaokemachine.remotenative.pieces.QueueRow
import com.rrgmc.karaokemachine.remotenative.pieces.Reorder
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.Singer
import com.rrgmc.karaokemachine.remotenative.pieces.SwipeRow
import kotlinx.coroutines.launch

/**
 * Everybody's queue, as rows of a list. While [isEditing], a phone that may change the queue has the buttons
 * for it on every row, and can drag a row or swipe it. Otherwise a row only says something, so that a finger
 * that slips changes nobody's turn.
 */
fun LazyListScope.everybodysQueue(store: RemoteStore, order: Reorder<QueueRecord>, isEditing: Boolean) {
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
    val canChange = isEditing && store.offers.changeTheQueue
    items(order.rows, QueueRecord::id) { entry ->
        val moves = if (canChange) {
            with(order) { Modifier.moves(this@items, entry.id) }
        } else {
            Modifier.animateItem()
        }
        val actions = if (canChange) store.actionsOn(entry) else emptyList()
        // *Remove* is the last of them.
        SwipeRow(actions.lastOrNull(), moves) {
            QueueRow(entry.shown(store), actions = actions)
        }
        RowLine()
    }
}

private fun RemoteStore.mine(singer: Long?): String? =
    if (singer != null && singer in mySongs?.singers.orEmpty()) words("mine-heading") else null

fun QueueRecord.shown(store: RemoteStore) =
    QueueEntry(title, place, artist, singer?.let { Singer(it, singerColor) }, wait, store.mine(singerId))

/** A request, which has no place yet. */
fun WaitingSong.shown(store: RemoteStore) =
    QueueEntry(title, singer = Singer(singer, singerColor), mine = store.mine(singerId))

private fun RemoteStore.actionsOn(entry: QueueRecord): List<RowAction> {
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
