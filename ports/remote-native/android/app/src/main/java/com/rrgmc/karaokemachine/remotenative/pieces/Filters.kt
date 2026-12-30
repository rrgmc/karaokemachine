package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.annotation.DrawableRes
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.material3.AssistChip
import androidx.compose.material3.AssistChipDefaults
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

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
    Box(modifier) {
        PieceChip(
            shown,
            R.drawable.icon_folded,
            isOn = choice != null,
            onClick = { isOpen = true },
            Modifier.semantics {
                contentDescription = name
                stateDescription = shown
                role = Role.DropdownList
            },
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
    Box(modifier) {
        PieceChip(
            title,
            R.drawable.icon_folded,
            isOn = false,
            onClick = { isOpen = true },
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
        modifier,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        tags.forEach { tag ->
            // The whole chip is the button. Its ✕ alone would be too small to touch.
            PieceChip(
                tag,
                R.drawable.icon_close,
                isOn = true,
                onClick = { remove(tag) },
                Modifier.semantics { contentDescription = "$removeLabel, $tag" },
            )
        }
        TextButton(removeAll, colors = ButtonDefaults.textButtonColors(contentColor = palette.textDim)) {
            Text(clear)
        }
    }
}

/**
 * **An `AssistChip` with a filter chip's colors.** Material's `FilterChip` and `InputChip` tell TalkBack
 * that they are check boxes, and these open a menu or remove themselves.
 */
@Composable
private fun PieceChip(
    text: String,
    @DrawableRes icon: Int,
    isOn: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    AssistChip(
        onClick,
        label = { Text(text) },
        modifier = modifier,
        enabled = enabled,
        trailingIcon = { Mark(icon, size = 14.dp) },
        colors = if (isOn) {
            AssistChipDefaults.assistChipColors(
                containerColor = palette.actionSoft,
                labelColor = palette.actionText,
                trailingIconContentColor = palette.actionText,
            )
        } else {
            AssistChipDefaults.assistChipColors(
                labelColor = palette.text,
                trailingIconContentColor = palette.textDim,
            )
        },
        border = if (isOn) BorderStroke(1.dp, palette.action) else AssistChipDefaults.assistChipBorder(enabled),
    )
}
