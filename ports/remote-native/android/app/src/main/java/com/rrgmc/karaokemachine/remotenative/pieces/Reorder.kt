package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.animation.core.animate
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * The rows of a lazy list that a long press picks up and a finger moves. The other rows make room, and
 * the list scrolls on when the row reaches its edge.
 *
 * Draw [rows], each under its own key and with [moves] as its modifier. When the finger lifts, `drop`
 * gets the row's place before and after, counted from 0, and **the caller's rows have the new order when
 * it returns**. While a row is held, what the caller's rows become is not shown.
 */
@Stable
class Reorder<Row> internal constructor(
    private val list: LazyListState,
    private val scope: CoroutineScope,
    private val haptics: HapticFeedback,
    private val given: () -> List<Row>,
    private val key: (Row) -> Any,
    private val drop: (from: Int, to: Int) -> Unit,
) {
    private var held by mutableStateOf<Any?>(null)
    private var order by mutableStateOf<List<Row>>(emptyList())

    /** Where the held row's upper edge is drawn, from the top of the list. */
    private var top by mutableFloatStateOf(0f)
    private var start = 0

    /** The held row's index in the last layout before it took another place, until there is a new layout. */
    private var leaving: Int? = null
    private var scrolling: Job? = null

    val rows: List<Row> get() = if (held == null) given() else order

    private val slot: LazyListItemInfo? get() = list.layoutInfo.visibleItemsInfo.find { it.key == held }

    /** For the row under the key [row], in the list's [item]. */
    fun Modifier.moves(item: LazyItemScope, row: Any): Modifier {
        val isHeld = row == held
        val place = if (isHeld) {
            Modifier.zIndex(1f).graphicsLayer { slot?.let { translationY = top - it.offset } }.shadow(6.dp)
        } else {
            with(item) { Modifier.animateItem() }
        }
        return then(place).pointerInput(row) {
            detectDragGesturesAfterLongPress(
                onDragStart = { pick(row) },
                onDrag = { change, by ->
                    change.consume()
                    top += by.y
                    makeRoom()
                },
                onDragEnd = ::release,
                onDragCancel = ::release,
            )
        }
    }

    private fun pick(row: Any) {
        if (held != null) return
        order = given()
        start = order.indexOfFirst { key(it) == row }
        held = row
        leaving = null
        top = slot?.offset?.toFloat() ?: 0f
        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
        scrolling = scope.launch { scrollAtTheEdges() }
    }

    /** Gives the held row the place of the row that its middle is over. */
    private fun makeRoom() {
        val slot = slot ?: return
        if (slot.index == leaving) return
        leaving = null
        val middle = top + slot.size / 2
        val from = order.indexOfFirst { key(it) == held }
        val over = list.layoutInfo.visibleItemsInfo.firstOrNull {
            it.key != held && middle >= it.offset && middle < it.offset + it.size
        } ?: return
        val to = order.indexOfFirst { key(it) == over.key }
        if (from < 0 || to < 0) return
        leaving = slot.index
        // A lazy list keeps its first row in its place, and would run after that one.
        list.requestScrollToItem(list.firstVisibleItemIndex, list.firstVisibleItemScrollOffset)
        order = order.toMutableList().apply { add(to, removeAt(from)) }
        haptics.performHapticFeedback(HapticFeedbackType.SegmentTick)
    }

    private suspend fun CoroutineScope.scrollAtTheEdges() {
        while (isActive) {
            withFrameNanos {}
            val slot = slot ?: continue
            val under = list.layoutInfo.viewportStartOffset - top
            val over = top + slot.size - list.layoutInfo.viewportEndOffset
            val by = if (under > 0) -under else if (over > 0) over else continue
            // Faster the farther the row is over the edge.
            if (list.scrollBy(by / 6) != 0f) makeRoom()
        }
    }

    private fun release() {
        scrolling?.cancel()
        val to = order.indexOfFirst { key(it) == held }
        if (to != start) drop(start, to)
        scope.launch {
            // Into its place, and only then a row like the others.
            slot?.let { animate(top, it.offset.toFloat()) { value, _ -> top = value } }
            held = null
        }
    }
}

@Composable
fun <Row> rememberReorder(
    list: LazyListState,
    rows: List<Row>,
    key: (Row) -> Any,
    drop: (from: Int, to: Int) -> Unit,
): Reorder<Row> {
    val scope = rememberCoroutineScope()
    val haptics = LocalHapticFeedback.current
    val given = rememberUpdatedState(rows)
    val dropped = rememberUpdatedState(drop)
    return remember(list, haptics) {
        Reorder(list, scope, haptics, { given.value }, key) { from, to -> dropped.value(from, to) }
    }
}
