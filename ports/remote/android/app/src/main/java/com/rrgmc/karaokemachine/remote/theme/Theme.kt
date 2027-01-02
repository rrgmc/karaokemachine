package com.rrgmc.karaokemachine.remotenative.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf

private val LocalPalette = staticCompositionLocalOf { LightPalette }

/** The generated colors, in the set that is on. */
val palette: Palette
    @Composable @ReadOnlyComposable get() = LocalPalette.current

/**
 * The app's colors, for every piece and for Material's own controls.
 *
 * **No color comes from the wallpaper.** Blue means *this can be pressed* and amber means *this is
 * happening now*, and the wallpaper's colors would remove both.
 */
@Composable
fun RemoteTheme(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val palette = if (dark) DarkPalette else LightPalette
    MaterialTheme(colorScheme = palette.scheme(dark)) {
        CompositionLocalProvider(
            LocalPalette provides palette,
            LocalContentColor provides palette.text,
            content = content,
        )
    }
}

/** The table, under Material's names. A menu, a sheet or a dialog then needs no colors of its own. */
private fun Palette.scheme(dark: Boolean): ColorScheme {
    val other = if (dark) LightPalette else DarkPalette
    return (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = action,
        onPrimary = onAction,
        primaryContainer = actionSoft,
        onPrimaryContainer = actionText,
        inversePrimary = other.action,
        secondary = actionText,
        onSecondary = onAction,
        secondaryContainer = actionSoft,
        onSecondaryContainer = actionText,
        tertiary = now,
        onTertiary = raised,
        tertiaryContainer = nowSoft,
        onTertiaryContainer = now,
        background = screen,
        onBackground = text,
        surface = screen,
        onSurface = text,
        surfaceVariant = surface,
        onSurfaceVariant = textDim,
        // What stands higher is lighter in the dark set already, so no tint goes over it.
        surfaceTint = raised,
        inverseSurface = other.raised,
        inverseOnSurface = other.text,
        error = alert,
        onError = onAlert,
        errorContainer = alertSoft,
        onErrorContainer = alert,
        outline = textDim,
        outlineVariant = divider,
        surfaceBright = raised,
        surfaceDim = surface,
        surfaceContainerLowest = screen,
        surfaceContainerLow = raised,
        surfaceContainer = raised,
        surfaceContainerHigh = raised,
        surfaceContainerHighest = surface,
    )
}
