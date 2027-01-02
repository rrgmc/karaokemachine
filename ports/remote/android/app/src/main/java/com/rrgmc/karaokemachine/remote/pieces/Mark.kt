package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.size
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The smallest side of anything that can be touched. Material keeps its own controls at it. */
val TouchTarget = 48.dp

/** Text so large that a row puts its parts under each other. */
internal val largeText: Boolean
    @Composable @ReadOnlyComposable get() = LocalDensity.current.fontScale >= 1.5f

/**
 * A size that grows with the text, up to half as large again. A mark is a shape, and stays clear long
 * before the largest text does.
 */
@Composable
@ReadOnlyComposable
internal fun Dp.withText(): Dp = this * LocalDensity.current.fontScale.coerceIn(1f, 1.5f)

/**
 * One of the generated icons, `R.drawable.icon_…`, sized with the text around it.
 *
 * TalkBack never reads it: the control or the row that it stands in has the words.
 */
@Composable
fun Mark(
    @DrawableRes icon: Int,
    modifier: Modifier = Modifier,
    size: Dp = 20.dp,
    tint: Color = LocalContentColor.current,
) {
    Icon(painterResource(icon), contentDescription = null, modifier.size(size.withText()), tint)
}

/** The line between two rows. */
@Composable
fun RowLine(modifier: Modifier = Modifier) {
    HorizontalDivider(modifier, color = palette.divider)
}
