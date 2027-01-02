package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.gestures.scrollable
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.ScrollAxisRange
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.verticalScrollAxisRange
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** What a list needs under a top that stays: about three songs. It grows with the text. */
private val RoomForRows = 200.dp

/**
 * How much of a [FixedTop] is scrolled away. It is nothing while the window has room for the top and for a
 * few rows. [show] brings the whole top back.
 */
@Stable
class TopScroll {
    private var hidden by mutableFloatStateOf(0f)
    private var height by mutableFloatStateOf(0f)

    /** Whether the window is too low for a top that stays. */
    var isLow by mutableStateOf(false)
        private set

    internal val range get() = ScrollAxisRange({ hidden }, { height })

    fun show() {
        hidden = 0f
    }

    internal fun measured(height: Int, isLow: Boolean) {
        this.height = height.toFloat()
        this.isLow = isLow
    }

    /** How much of a top of [height] is away in a low window. */
    internal fun hiddenOf(height: Int): Int = hidden.roundToInt().coerceAtMost(height)

    /** Moves the top with a finger, and answers how much of [by] it took. */
    private fun move(by: Float): Float {
        if (!isLow) return 0f
        val before = hidden
        hidden = (before - by).coerceIn(0f, height)
        return before - hidden
    }

    internal val drag = ScrollableState(::move)

    /** The top goes before the list moves, and is back as soon as somebody scrolls up again. */
    internal val connection = object : NestedScrollConnection {
        override fun onPreScroll(available: Offset, source: NestedScrollSource) = Offset(0f, move(available.y))
    }
}

/**
 * A [top] that stays while the [list] under it scrolls.
 *
 * **In a window with no room for [RoomForRows] under it, the top scrolls away**, such as on a phone on its
 * side, with the largest text or over the keyboard. Both parts keep their place in the composition, so the
 * field that somebody types in keeps the keyboard when that changes.
 */
@Composable
fun FixedTop(
    scroll: TopScroll,
    top: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    list: @Composable () -> Unit,
) {
    val rows = RoomForRows.withText()
    Layout(
        {
            Box { top() }
            Box { list() }
        },
        modifier
            .clipToBounds()
            .then(
                // For a finger on the top itself, and for TalkBack.
                if (scroll.isLow) {
                    Modifier
                        .semantics { verticalScrollAxisRange = scroll.range }
                        .scrollable(scroll.drag, Orientation.Vertical)
                } else {
                    Modifier
                },
            )
            .nestedScroll(scroll.connection),
    ) { (topPart, listPart), window ->
        val width = window.maxWidth
        val above = topPart.measure(Constraints.fixedWidth(width))
        val isLow = window.maxHeight - above.height < rows.roundToPx()
        scroll.measured(above.height, isLow)
        val shown = above.height - if (isLow) scroll.hiddenOf(above.height) else 0
        // Never lower than a few rows, or a list under a large top could not be scrolled.
        val room = max(window.maxHeight - shown, min(rows.roundToPx(), window.maxHeight))
        val under = listPart.measure(Constraints.fixed(width, room))
        layout(width, window.maxHeight) {
            above.place(0, shown - above.height)
            under.place(0, shown)
        }
    }
}
