// Written by `cargo km-native-assets`. Change palette.rs in tools/dev/km-native-assets instead.

package com.rrgmc.karaokemachine.remotenative.theme

import androidx.compose.ui.graphics.Color

/** The app's colors, named by what they are for. */
class Palette(
    /** The ground of a screen. */
    val screen: Color,
    /** A plain button, a field, a badge or a tile on the ground. */
    val surface: Color,
    /** `surface` while it is pressed. */
    val surfacePressed: Color,
    /** What stands above the screen: a sheet, a menu, a banner. */
    val raised: Color,
    /** A line between rows, and the empty part of a bar or slider. It never carries meaning alone. */
    val divider: Color,
    /** Words. */
    val text: Color,
    /** Words of less weight, and the mark on a plain button. */
    val textDim: Color,
    /** This can be pressed: the fill of the main button, the selected tab, a slider. */
    val action: Color,
    /** `action` as a fill, while it is pressed. */
    val actionPressed: Color,
    /** Words and marks on `action`. */
    val onAction: Color,
    /** The tint behind every other button. */
    val actionSoft: Color,
    /** `actionSoft` while it is pressed. */
    val actionSoftPressed: Color,
    /** Words that can be pressed, and what stands on `actionSoft`. */
    val actionText: Color,
    /** This is happening now, in words: who sings, a switch that is on, a warning. */
    val now: Color,
    /** The same as a shape: the star, a folder, the part of the song that has played. */
    val nowMark: Color,
    /** The tint behind a switch that is on, and the band above the favorites. */
    val nowSoft: Color,
    /** `nowSoft` while it is pressed. */
    val nowSoftPressed: Color,
    /** A bright amber fill, always with `onNowFill` on it. As a mark on its own, use `nowMark`. */
    val nowFill: Color,
    /** Words and marks on `nowFill`. */
    val onNowFill: Color,
    /** A fault, or an action that removes something. */
    val alert: Color,
    /** Words and marks on `alert` as a fill. */
    val onAlert: Color,
    /** The tint behind a button that removes something, and behind the offline banner. */
    val alertSoft: Color,
    /** `alertSoft` while it is pressed. */
    val alertSoftPressed: Color,
    /** It worked, or the machine answers. */
    val good: Color,
    /** The tint behind a badge that says so. */
    val goodSoft: Color,
    /** A singer's name, the first of eight. */
    val singer0: Color,
    /** A singer's name, the second. */
    val singer1: Color,
    /** A singer's name, the third. */
    val singer2: Color,
    /** A singer's name, the fourth. */
    val singer3: Color,
    /** A singer's name, the fifth. */
    val singer4: Color,
    /** A singer's name, the sixth. */
    val singer5: Color,
    /** A singer's name, the seventh. */
    val singer6: Color,
    /** A singer's name, the eighth. */
    val singer7: Color,
)

val LightPalette = Palette(
    screen = Color(0xFFFFFFFF),
    surface = Color(0xFFF1F4F9),
    surfacePressed = Color(0xFFDDE4EE),
    raised = Color(0xFFFFFFFF),
    divider = Color(0xFFE1E6EE),
    text = Color(0xFF12151C),
    textDim = Color(0xFF5B6577),
    action = Color(0xFF0B6EA8),
    actionPressed = Color(0xFF084F7A),
    onAction = Color(0xFFFFFFFF),
    actionSoft = Color(0xFFE1F0F9),
    actionSoftPressed = Color(0xFFC3E0F2),
    actionText = Color(0xFF08588A),
    now = Color(0xFF835A00),
    nowMark = Color(0xFFB47500),
    nowSoft = Color(0xFFFFF4D8),
    nowSoftPressed = Color(0xFFFBE3A6),
    nowFill = Color(0xFFF0A500),
    onNowFill = Color(0xFF241800),
    alert = Color(0xFFB3261E),
    onAlert = Color(0xFFFFFFFF),
    alertSoft = Color(0xFFFDECEB),
    alertSoftPressed = Color(0xFFF8D2CF),
    good = Color(0xFF1D7A52),
    goodSoft = Color(0xFFE2F4EA),
    singer0 = Color(0xFF2B4FB8),
    singer1 = Color(0xFFA3337A),
    singer2 = Color(0xFF1D7A52),
    singer3 = Color(0xFFB0451B),
    singer4 = Color(0xFF6B3FB0),
    singer5 = Color(0xFF00788A),
    singer6 = Color(0xFF7A6A00),
    singer7 = Color(0xFFB02A4A),
)

val DarkPalette = Palette(
    screen = Color(0xFF0A0C14),
    surface = Color(0xFF171C2A),
    surfacePressed = Color(0xFF232A3B),
    raised = Color(0xFF1B2131),
    divider = Color(0xFF2C344A),
    text = Color(0xFFECEFF4),
    textDim = Color(0xFF8A92A4),
    action = Color(0xFF5FD3FF),
    actionPressed = Color(0xFF9CE4FF),
    onAction = Color(0xFF04202E),
    actionSoft = Color(0xFF10313F),
    actionSoftPressed = Color(0xFF1A4658),
    actionText = Color(0xFF5FD3FF),
    now = Color(0xFFFFC107),
    nowMark = Color(0xFFFFC107),
    nowSoft = Color(0xFF33280A),
    nowSoftPressed = Color(0xFF4A3A0E),
    nowFill = Color(0xFFFFC107),
    onNowFill = Color(0xFF241800),
    alert = Color(0xFFFF6E6E),
    onAlert = Color(0xFF2B0707),
    alertSoft = Color(0xFF3D191C),
    alertSoftPressed = Color(0xFF532326),
    good = Color(0xFF57E79A),
    goodSoft = Color(0xFF12351F),
    singer0 = Color(0xFF9AA8FF),
    singer1 = Color(0xFFF78FD0),
    singer2 = Color(0xFF57E79A),
    singer3 = Color(0xFFFF9A6B),
    singer4 = Color(0xFFC79BFF),
    singer5 = Color(0xFF3FCFC4),
    singer6 = Color(0xFFCFD56A),
    singer7 = Color(0xFFFF8DA3),
)
