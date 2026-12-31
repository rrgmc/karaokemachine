package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp

/** The parts of one screen, of which one is shown. The words shrink before one of them would break. */
@Composable
fun <Part> SegmentSwitch(
    parts: List<Pair<Part, String>>,
    shown: Part,
    show: (Part) -> Unit,
    modifier: Modifier = Modifier,
) = BoxWithConstraints(modifier) {
    val style = MaterialTheme.typography.labelLarge
    val measurer = rememberTextMeasurer()
    val widest = parts.maxOf { (_, title) -> measurer.measure(title, style, softWrap = false).size.width }
    val size = with(LocalDensity.current) {
        // Beside the button's edges and its tick.
        val room = (maxWidth / parts.size - 50.dp).toPx()
        (style.fontSize.toPx() * (room / widest).coerceAtMost(1f)).toSp()
    }
    SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
        parts.forEachIndexed { index, (part, title) ->
            SegmentedButton(
                selected = part == shown,
                onClick = { show(part) },
                shape = SegmentedButtonDefaults.itemShape(index, parts.size),
                label = { Text(title, fontSize = size, softWrap = false) },
            )
        }
    }
}
