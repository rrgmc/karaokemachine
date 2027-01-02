package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

private val StarSize = 14.dp
private val StarGap = 5.dp

/**
 * The parts of one screen, of which one is shown: a track with the chosen part filled. [starred] is the part
 * with the star of the favorites, in amber. The words shrink before one of them would break.
 */
@Composable
fun <Part> SegmentSwitch(
    parts: List<Pair<Part, String>>,
    shown: Part,
    show: (Part) -> Unit,
    modifier: Modifier = Modifier,
    starred: Part? = null,
) = BoxWithConstraints(modifier) {
    val style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.SemiBold)
    val measurer = rememberTextMeasurer()
    val star = StarSize.withText() + StarGap
    val fits = with(LocalDensity.current) {
        // What a part has beside the edges of the track and its own.
        val room = (maxWidth - 6.dp - 3.dp * (parts.size - 1)) / parts.size - 9.dp
        parts.minOf { (part, title) ->
            val forWords = if (part == starred) room - star else room
            forWords.toPx() / measurer.measure(title, style, softWrap = false).size.width
        }
    }
    // In pixels, because the system enlarges a small size more than a large one.
    val shrunk = with(LocalDensity.current) {
        fun TextUnit.shrunk() = (toPx() * fits.coerceIn(0.1f, 1f)).toSp()
        style.copy(fontSize = style.fontSize.shrunk(), letterSpacing = style.letterSpacing.shrunk())
    }
    val colors = topColors
    Row(
        Modifier
            .fillMaxWidth()
            .background(colors.field, RoundedCornerShape(15.dp))
            .padding(3.dp)
            .selectableGroup(),
        Arrangement.spacedBy(3.dp),
    ) {
        parts.forEach { (part, title) ->
            val isShown = part == shown
            val ink = when {
                isShown -> colors.onChosen
                part == starred -> palette.now
                else -> palette.textDim
            }
            Box(
                Modifier
                    .weight(1f)
                    .heightIn(min = 38.dp)
                    .clip(FieldShape)
                    .background(if (isShown) colors.chosen else Color.Transparent)
                    .selectable(isShown, role = Role.RadioButton) { show(part) }
                    .padding(horizontal = 4.dp, vertical = 6.dp),
                Alignment.Center,
            ) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(StarGap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (part == starred) Mark(R.drawable.icon_star_on, size = StarSize, tint = ink)
                    Text(title, color = ink, softWrap = false, style = shrunk)
                }
            }
        }
    }
}
