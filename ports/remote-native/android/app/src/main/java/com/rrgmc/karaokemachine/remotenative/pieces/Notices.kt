package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarDefaults
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarVisuals
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.DarkPalette
import com.rrgmc.karaokemachine.remotenative.theme.LightPalette
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** What just happened, in a sentence. It is a snackbar, and goes away by itself. */
data class Notice(val text: String, val level: Level = Level.Plain) : SnackbarVisuals {
    enum class Level { Plain, Good, Now, Alert }

    override val message get() = text
    override val actionLabel get() = null
    override val withDismissAction get() = false

    /** Four seconds, or longer when the person asked Android for more time. */
    override val duration get() = SnackbarDuration.Short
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
        NoticeSnackbar(data.visuals as? Notice ?: Notice(data.visuals.message), Modifier.padding(12.dp))
    }
}

/** A snackbar is dark on a light screen and light on a dark one, so its colors are the other set's. */
@Composable
fun NoticeSnackbar(notice: Notice, modifier: Modifier = Modifier) {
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
        containerColor = colors.raised,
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

/** What the strip across the top says while the machine does not answer. */
sealed interface Connection {
    /** The first seconds. Most gaps end here, so it raises no alarm. */
    data class Trying(val text: String) : Connection

    data class Lost(val reason: String, val detail: String? = null) : Connection
}

/**
 * A whole screen, with the strip above it while there is a [connection] to speak of. The strip pushes
 * the screen down, because it can stay for long.
 */
@Composable
fun ConnectionBanner(
    connection: Connection?,
    modifier: Modifier = Modifier,
    screen: @Composable () -> Unit,
) {
    Column(modifier) {
        val top = WindowInsets.safeDrawing.only(WindowInsetsSides.Top)
        if (connection != null) ConnectionStrip(connection)
        Box(Modifier.weight(1f).then(if (connection != null) Modifier.consumeWindowInsets(top) else Modifier)) {
            screen()
        }
    }
}

/** The strip alone. Its ground goes on behind the status bar. */
@Composable
fun ConnectionStrip(
    connection: Connection,
    modifier: Modifier = Modifier,
    windowInsets: WindowInsets =
        WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal),
) {
    val lost = connection is Connection.Lost
    Column(modifier.background(if (lost) palette.alertSoft else palette.screen)) {
        Box(
            Modifier
                .fillMaxWidth()
                .windowInsetsPadding(windowInsets)
                .padding(horizontal = 16.dp, vertical = 8.dp)
                .semantics(mergeDescendants = true) { if (lost) liveRegion = LiveRegionMode.Polite },
        ) {
            when (connection) {
                is Connection.Trying -> Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircularProgressIndicator(
                        Modifier.size(16.dp.withText()),
                        color = palette.textDim,
                        strokeWidth = 2.dp,
                    )
                    Text(
                        connection.text,
                        color = palette.textDim,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
                is Connection.Lost -> Column {
                    Text(
                        connection.reason,
                        color = palette.alert,
                        fontWeight = FontWeight.Medium,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    connection.detail?.let { Text(it, style = MaterialTheme.typography.bodyMedium) }
                }
            }
        }
        HorizontalDivider(color = if (lost) palette.alert else palette.divider)
    }
}
