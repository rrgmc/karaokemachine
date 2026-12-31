package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.annotation.DrawableRes
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.Palette
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** What stands between two things on one line. */
internal const val DOT = " · "

/**
 * A singer's name, in the one color that this singer has everywhere. [color] is which of the eight, from
 * 0, as the core says it, or none for a name with no singer behind it.
 */
data class Singer(val name: String, val color: Int?) {
    fun ink(palette: Palette): Color = when (color) {
        0 -> palette.singer0
        1 -> palette.singer1
        2 -> palette.singer2
        3 -> palette.singer3
        4 -> palette.singer4
        5 -> palette.singer5
        6 -> palette.singer6
        7 -> palette.singer7
        else -> palette.textDim
    }
}

/** The name as part of a longer line. */
internal fun AnnotatedString.Builder.append(singer: Singer, palette: Palette) {
    withStyle(SpanStyle(color = singer.ink(palette), fontWeight = FontWeight.SemiBold)) {
        append(singer.name)
    }
}

/** What TalkBack says for a row: every part that is there. */
internal fun spoken(vararg parts: String?): String =
    parts.filterNot { it.isNullOrEmpty() }.joinToString(", ")

/**
 * One entry of a row's ⋯ menu. The access level decides which entries exist, so a phone is never shown
 * one that it may not use. [unavailable] is for one that is refused now, and says why. [isEnabled] is
 * false for one that can do nothing here, where the row itself shows why: the first song cannot move up.
 *
 * [choices] take the menu's place when the entry is pressed, which then performs nothing itself. An entry
 * that is a name has no [icon].
 */
class RowAction(
    val title: String,
    @param:DrawableRes val icon: Int? = null,
    val isDestructive: Boolean = false,
    val isEnabled: Boolean = true,
    val unavailable: String? = null,
    val choices: List<RowAction> = emptyList(),
    val perform: () -> Unit = {},
) {
    internal val canPerform get() = isEnabled && unavailable == null
}

/** Whether a row's ⋯ menu is open. The button opens it, and so does a long press or a right click. */
@Stable
internal class RowMenu(private val haptics: HapticFeedback) {
    var isOpen by mutableStateOf(false)

    fun openByHand() {
        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
        isOpen = true
    }
}

@Composable
internal fun rememberRowMenu(): RowMenu {
    val haptics = LocalHapticFeedback.current
    return remember(haptics) { RowMenu(haptics) }
}

/** Opens [menu] from anywhere on the row. */
internal fun Modifier.opens(menu: RowMenu, actions: List<RowAction>): Modifier =
    if (actions.isEmpty()) {
        this
    } else {
        pointerInput(menu) { detectTapGestures(onLongPress = { menu.openByHand() }) }
            .pointerInput(menu) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent()
                        if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) {
                            menu.isOpen = true
                        }
                    }
                }
            }
    }

/** One stop for TalkBack, with everything the row says and what its menu offers. */
internal fun Modifier.rowWords(spoken: String, actions: List<RowAction>): Modifier =
    clearAndSetSemantics {
        contentDescription = spoken
        customActions = actions.filter { it.canPerform && it.choices.isEmpty() }.map { action ->
            CustomAccessibilityAction(action.title) {
                action.perform()
                true
            }
        }
    }

/**
 * The ⋯ at the end of a row. With nothing to offer, it is not drawn. [spoken] is what TalkBack says, where
 * the row itself does not offer the same.
 */
@Composable
internal fun MoreMenu(
    label: String,
    actions: List<RowAction>,
    menu: RowMenu = rememberRowMenu(),
    spoken: String = label,
) {
    if (actions.isEmpty()) return
    // The entry whose choices are shown. A name in a list can change while the menu is open.
    var chosen by remember(menu.isOpen) { mutableStateOf<String?>(null) }
    val inside = actions.find { it.title == chosen }
    Box {
        RoundButton(label, R.drawable.icon_more, onClick = { menu.isOpen = true }, spoken = spoken)
        DropdownMenu(menu.isOpen, onDismissRequest = { menu.isOpen = false }) {
            if (inside != null) {
                Text(
                    inside.title,
                    Modifier.padding(horizontal = 12.dp, vertical = 8.dp).semantics { heading() },
                    color = palette.textDim,
                    style = MaterialTheme.typography.titleSmall,
                )
            }
            (inside?.choices ?: actions).forEach { action ->
                MenuEntry(action) {
                    if (action.choices.isEmpty()) {
                        menu.isOpen = false
                        action.perform()
                    } else {
                        chosen = action.title
                    }
                }
            }
        }
    }
}

@Composable
private fun MenuEntry(action: RowAction, press: () -> Unit) = DropdownMenuItem(
    text = {
        Column {
            Text(action.title)
            action.unavailable?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
        }
    },
    onClick = press,
    leadingIcon = action.icon?.let { { Mark(it) } },
    trailingIcon = if (action.choices.isEmpty()) null else ({ Mark(R.drawable.icon_right, size = 14.dp) }),
    enabled = action.canPerform,
    colors = if (action.isDestructive) {
        MenuDefaults.itemColors(textColor = palette.alert, leadingIconColor = palette.alert)
    } else {
        MenuDefaults.itemColors()
    },
)

/** The answer to a press, in the place of the row's buttons. */
data class RowAnswer(val text: String, val level: Level = Level.Good) {
    enum class Level { Plain, Good, Now }

    companion object {
        /** How long it stays before the buttons come back. Whoever shows it takes it away. */
        const val MILLISECONDS = 3_000L
    }
}

@Composable
internal fun RowBadge(answer: RowAnswer, modifier: Modifier = Modifier) {
    val (ground, ink) = when (answer.level) {
        RowAnswer.Level.Plain -> palette.surface to palette.textDim
        RowAnswer.Level.Good -> palette.goodSoft to palette.good
        RowAnswer.Level.Now -> palette.nowSoft to palette.now
    }
    // As high as the buttons, so that the list does not move under a finger.
    Box(modifier.heightIn(min = TouchTarget), contentAlignment = Alignment.Center) {
        Surface(
            Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            shape = MaterialTheme.shapes.large,
            color = ground,
            contentColor = ink,
        ) {
            Text(
                answer.text,
                Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                style = MaterialTheme.typography.labelLarge,
            )
        }
    }
}
