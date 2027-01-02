package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

/**
 * A filled field that opens a menu. [isNarrowing] is while it leaves something out of the list. It is as
 * wide as its words, or as wide as [modifier] makes it.
 */
@Composable
internal fun Picker(
    text: AnnotatedString,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    isNarrowing: Boolean = false,
    enabled: Boolean = true,
) {
    val colors = topColors
    val ink = if (isNarrowing) colors.onNarrowed else palette.text
    Row(
        modifier
            .alpha(if (enabled) 1f else DISABLED)
            .heightIn(min = PickerHeight)
            .clip(FieldShape)
            .background(if (isNarrowing) colors.narrowed else colors.field)
            .clickable(enabled, onClick = onClick)
            .padding(start = 12.dp, end = 10.dp, top = 6.dp, bottom = 6.dp),
        Arrangement.SpaceBetween,
        Alignment.CenterVertically,
    ) {
        Text(
            text,
            Modifier.weight(1f, fill = false),
            color = ink,
            fontWeight = FontWeight.Medium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.labelLarge,
        )
        Mark(
            R.drawable.icon_folded,
            Modifier.padding(start = 8.dp),
            size = 14.dp,
            tint = if (isNarrowing) ink else palette.textDim,
        )
    }
}

/**
 * The [pickers] over a list with the [switch] at the end of them, in as many lines as their words need. With
 * [fills], the pickers of a line share the room that it has left. The switch is never alone on a line.
 */
@Composable
internal fun PickerLines(
    fills: Boolean,
    modifier: Modifier = Modifier,
    switch: @Composable () -> Unit,
    pickers: @Composable () -> Unit,
) = Layout(listOf(pickers, switch), modifier.fillMaxWidth()) { (pickers, switch), window ->
    val width = window.maxWidth
    val gap = 8.dp.roundToPx()
    // So that the pickers of two lines answer a finger on 48 dp each.
    val between = (TouchTarget - PickerHeight).roundToPx()
    val end = switch.firstOrNull()?.measure(Constraints())
    val lines = mutableListOf(mutableListOf<Pair<Measurable, Int>>())
    fun taken(line: List<Pair<Measurable, Int>>) = line.sumOf { it.second + gap }
    pickers.forEachIndexed { index, picker ->
        val wanted = picker.maxIntrinsicWidth(Constraints.Infinity)
        val beside = if (index == pickers.lastIndex && end != null) gap + end.width else 0
        if (lines.last().isNotEmpty() && taken(lines.last()) + wanted + beside > width) lines.add(mutableListOf())
        lines.last().add(picker to wanted.coerceAtMost(width - beside))
    }
    val placed = lines.map { line ->
        val beside = if (line === lines.last() && end != null) end.width else -gap
        val left = if (fills && line.isNotEmpty()) (width - beside - taken(line)) / line.size else 0
        line.map { (picker, wanted) -> picker.measure(Constraints.fixedWidth(wanted + left)) }
    }
    val heights = placed.mapIndexed { index, line ->
        maxOf(line.maxOfOrNull { it.height } ?: 0, if (index == placed.lastIndex) end?.height ?: 0 else 0)
    }
    layout(width, heights.sum() + between * (heights.size - 1)) {
        var y = 0
        placed.forEachIndexed { index, line ->
            var x = 0
            line.forEach { picker ->
                picker.placeRelative(x, y + (heights[index] - picker.height) / 2)
                x += picker.width + gap
            }
            if (index == placed.lastIndex) end?.placeRelative(width - end.width, y + (heights[index] - end.height) / 2)
            y += heights[index] + between
        }
    }
}

/** One choice of a filter. [title] is such as `English (58)`. */
data class FilterOption(val id: String, val title: String)

/**
 * A filter with one choice at a time: the language, or the first letter. It shows what is chosen, and
 * turns blue while it narrows the list.
 *
 * [name] is what the filter is about, for TalkBack. [all] is what it shows with nothing chosen, such as
 * *All*, and is also the way back to that.
 */
@Composable
fun FilterMenu(
    name: String,
    all: String,
    options: List<FilterOption>,
    choice: String?,
    choose: (String?) -> Unit,
    modifier: Modifier = Modifier,
) {
    var isOpen by remember { mutableStateOf(false) }
    val shown = options.firstOrNull { it.id == choice }?.title ?: all
    Box(modifier, propagateMinConstraints = true) {
        Picker(
            AnnotatedString(shown),
            { isOpen = true },
            Modifier.semantics {
                contentDescription = name
                stateDescription = shown
                role = Role.DropdownList
            },
            isNarrowing = choice != null,
        )
        DropdownMenu(isOpen, onDismissRequest = { isOpen = false }) {
            (listOf(null to all) + options.map { it.id to it.title }).forEach { (id, title) ->
                DropdownMenuItem(
                    text = { Text(title) },
                    onClick = {
                        isOpen = false
                        choose(id)
                    },
                    modifier = Modifier.semantics { selected = id == choice },
                    trailingIcon = if (id == choice) {
                        { Mark(R.drawable.icon_check, tint = palette.action) }
                    } else {
                        null
                    },
                )
            }
        }
    }
}

/**
 * The menu that adds a tag, with a [title] such as *Add tag*. Each tag that is on has a chip, so the
 * menu itself never shows one.
 */
@Composable
fun AddFilterMenu(
    title: String,
    options: List<FilterOption>,
    add: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var isOpen by remember { mutableStateOf(false) }
    Box(modifier, propagateMinConstraints = true) {
        Picker(
            AnnotatedString(title),
            { isOpen = true },
            Modifier.semantics { role = Role.DropdownList },
            enabled = options.isNotEmpty(),
        )
        DropdownMenu(isOpen, onDismissRequest = { isOpen = false }) {
            options.forEach { option ->
                DropdownMenuItem(
                    text = { Text(option.title) },
                    onClick = {
                        isOpen = false
                        add(option.id)
                    },
                )
            }
        }
    }
}

/**
 * The tags that narrow the list now, each with its way out, and the way out of all of them. With no
 * tag, nothing is drawn. [removeLabel] is such as *Remove tag*, and [clear] such as *Clear all*.
 */
@Composable
fun FilterChips(
    tags: List<String>,
    removeLabel: String,
    clear: String,
    remove: (String) -> Unit,
    removeAll: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (tags.isEmpty()) return
    FlowRow(
        // The pickers above and below are 8 dp away, and a finger needs 6 more between them and a chip.
        modifier.padding(vertical = 6.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        // So that the chips of two lines answer a finger on 48 dp each.
        verticalArrangement = Arrangement.spacedBy(TouchTarget - ChipHeight),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        tags.forEach { tag -> Chip(tag, "$removeLabel, $tag") { remove(tag) } }
        Text(
            clear,
            Modifier.clip(FieldShape).clickable(role = Role.Button, onClick = removeAll).padding(8.dp, 6.dp),
            color = palette.textDim,
            textDecoration = TextDecoration.Underline,
            style = MaterialTheme.typography.bodyMedium,
        )
    }
}

private val ChipHeight = 32.dp

/** A tag that is on. The whole chip is the button, because its ✕ alone would be too small to touch. */
@Composable
private fun Chip(tag: String, spoken: String, remove: () -> Unit) {
    val colors = topColors
    Row(
        Modifier
            .semantics { contentDescription = spoken }
            .heightIn(min = ChipHeight)
            .clip(CircleShape)
            .background(colors.narrowed)
            .border(1.dp, colors.edge, CircleShape)
            .clickable(role = Role.Button, onClick = remove)
            .padding(horizontal = 12.dp, vertical = 4.dp),
        Arrangement.spacedBy(6.dp),
        Alignment.CenterVertically,
    ) {
        Text(
            tag,
            Modifier.weight(1f, fill = false),
            color = colors.onNarrowed,
            style = MaterialTheme.typography.bodyMedium,
        )
        Mark(R.drawable.icon_close, size = 12.dp, tint = colors.onNarrowed)
    }
}
