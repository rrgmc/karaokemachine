package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarDefaults
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarVisuals
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.DarkPalette
import com.rrgmc.karaokemachine.remotenative.theme.LightPalette
import com.rrgmc.karaokemachine.remotenative.theme.palette

/**
 * What just happened, in a sentence. It is a snackbar, and goes away by itself. [action] is the word on its
 * button.
 */
data class Notice(val text: String, val level: Level = Level.Plain, val action: String? = null) : SnackbarVisuals {
    enum class Level { Plain, Good, Now, Alert }

    override val message get() = text
    override val actionLabel get() = action
    override val withDismissAction get() = false

    /** Four seconds, and ten with a button, or longer when the person asked Android for more time. */
    override val duration get() = if (action == null) SnackbarDuration.Short else SnackbarDuration.Long
}

/** Shows [notice] now, in the place of the one that is there. */
suspend fun SnackbarHostState.show(notice: Notice) {
    currentSnackbarData?.dismiss()
    showSnackbar(notice)
}

/** For a `Scaffold`'s `snackbarHost`, which keeps it above the navigation bar. */
@Composable
fun NoticeHost(state: SnackbarHostState, modifier: Modifier = Modifier) {
    SnackbarHost(state, modifier) { data ->
        NoticeSnackbar(
            data.visuals as? Notice ?: Notice(data.visuals.message), Modifier.padding(12.dp), data::performAction,
        )
    }
}

/** A snackbar is dark on a light screen and light on a dark one, so its colors are the other set's. */
@Composable
fun NoticeSnackbar(notice: Notice, modifier: Modifier = Modifier, act: () -> Unit = {}) {
    val colors = if (palette === LightPalette) DarkPalette else LightPalette
    val edge = when (notice.level) {
        Notice.Level.Plain -> null
        Notice.Level.Good -> colors.good
        Notice.Level.Now -> colors.nowMark
        Notice.Level.Alert -> colors.alert
    }
    // A mark as well as a color for the two that matter most.
    val mark = when (notice.level) {
        Notice.Level.Good -> R.drawable.icon_check
        Notice.Level.Alert -> R.drawable.icon_alert
        else -> null
    }
    Snackbar(
        if (edge == null) modifier else modifier.border(BorderStroke(1.dp, edge), SnackbarDefaults.shape),
        action = notice.action?.let { word ->
            { TextButton(act, colors = ButtonDefaults.textButtonColors(contentColor = colors.action)) { Text(word) } }
        },
        // Larger text leaves a sentence no room beside the button.
        actionOnNewLine = LocalDensity.current.fontScale > 1.2f,
        containerColor = if (notice.level == Notice.Level.Alert) colors.alertSoft else colors.raised,
        contentColor = colors.text,
    ) {
        Row(
            // Material leaves less, which is tight around several lines.
            Modifier.padding(vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (mark != null && edge != null) Mark(mark, tint = edge)
            Text(notice.text, style = MaterialTheme.typography.bodyMedium)
        }
    }
}
