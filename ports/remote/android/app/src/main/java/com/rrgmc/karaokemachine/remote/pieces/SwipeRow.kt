package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.AnchoredDraggableState
import androidx.compose.foundation.gestures.DraggableAnchors
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.anchoredDraggable
import androidx.compose.foundation.gestures.animateTo
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.offset
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonColors
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.IntOffset
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

/**
 * A row that a swipe to the left moves aside, with the button for [action] under it.
 *
 * **The swipe alone does nothing**, unlike Material's swipe to dismiss: the row may be somebody else's
 * turn, and no button brings it back. The row's own button or menu offers the same, so TalkBack does not
 * hear of this one. With no [action] that works now, the row stays where it is.
 */
@Composable
fun SwipeRow(action: RowAction?, modifier: Modifier = Modifier, row: @Composable () -> Unit) {
    val state = remember { AnchoredDraggableState(false) }
    val scope = rememberCoroutineScope()
    val offered = action?.takeIf { it.canPerform }
    Box(modifier) {
        if (offered != null) {
            Box(Modifier.matchParentSize().clearAndSetSemantics {}, Alignment.CenterEnd) {
                Button(
                    onClick = {
                        scope.launch { state.animateTo(false) }
                        offered.perform()
                    },
                    Modifier.fillMaxHeight().onSizeChanged { size ->
                        state.updateAnchors(
                            DraggableAnchors {
                                false at 0f
                                true at -size.width.toFloat()
                            },
                        )
                    },
                    shape = RectangleShape,
                    colors = palette.run { ButtonColors(alert, onAlert, alert, onAlert) },
                ) { Text(offered.title) }
            }
        }
        Box(
            Modifier
                .offset {
                    val aside = if (offered == null || state.offset.isNaN()) 0f else state.offset
                    IntOffset(aside.roundToInt(), 0)
                }
                .anchoredDraggable(state, Orientation.Horizontal, enabled = offered != null)
                .background(palette.screen),
        ) { row() }
    }
}
