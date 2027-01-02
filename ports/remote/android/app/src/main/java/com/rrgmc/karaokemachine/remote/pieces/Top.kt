package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.Palette
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The corners of a field, of a picker, and of a button with a word. */
internal val FieldShape = RoundedCornerShape(12.dp)

/** How high a picker and the ⋯ switch are. A picker grows with its words. */
internal val PickerHeight = 36.dp

/**
 * The colors of what stands above a list. The favorites have the star's amber, so that a list of folders
 * does not read as a list of artists.
 */
@Immutable
internal class TopColors(
    val ground: Color,
    /** The fill of a field and of a picker, and the track of a switch. */
    val field: Color,
    /** The chosen part of a switch. */
    val chosen: Color,
    val onChosen: Color,
    /** A picker or a chip that narrows the list now. */
    val narrowed: Color,
    val onNarrowed: Color,
    /** The edge of the field that somebody types in, and of a chip. */
    val edge: Color,
    /** The ⋯ switch while it is on. */
    val pressed: Color,
)

private val Palette.plainTop
    get() = TopColors(screen, surface, action, onAction, actionSoft, actionText, action, nowSoft)

private val Palette.favoritesTop
    get() = TopColors(nowSoft, screen, nowFill, onNowFill, nowSoftPressed, now, nowMark, nowSoftPressed)

private val LocalFavorites = staticCompositionLocalOf { false }

internal val topColors: TopColors
    @Composable @ReadOnlyComposable get() = if (LocalFavorites.current) palette.favoritesTop else palette.plainTop

/** Gives what stands above a list its colors: amber over the favorites. */
@Composable
fun TopTheme(isFavorites: Boolean, content: @Composable () -> Unit) =
    CompositionLocalProvider(LocalFavorites provides isFavorites, content = content)

/**
 * The one ⋯ above a list, which shows or hides the extra buttons of every row at once.
 *
 * **It stands above the list and not on a row**, so that a finger that slips on a row cannot skip the line.
 */
@Composable
fun ExtraSwitch(label: String, isOn: Boolean, turn: (Boolean) -> Unit, modifier: Modifier = Modifier) {
    val colors = topColors
    Box(
        modifier
            .semantics { contentDescription = label }
            .size(PickerHeight)
            .clip(FieldShape)
            .background(if (isOn) colors.pressed else colors.field)
            .then(if (isOn) Modifier.border(1.5.dp, palette.nowMark, FieldShape) else Modifier)
            .toggleable(isOn, role = Role.Switch, onValueChange = turn),
        Alignment.Center,
    ) {
        ButtonMark(R.drawable.icon_more, if (isOn) palette.nowMark else palette.textDim)
    }
}
