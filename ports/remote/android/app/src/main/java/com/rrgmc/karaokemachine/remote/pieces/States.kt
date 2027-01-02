package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** What an empty list offers to do about it. */
class Offer(val title: String, val perform: () -> Unit)

/** A list with nothing in it: why, and what to do about it. */
@Composable
fun EmptyState(
    @DrawableRes icon: Int,
    message: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    offer: Offer? = null,
    tint: Color = palette.textDim,
) {
    StateColumn(modifier) {
        Mark(icon, size = 40.dp, tint = tint)
        Text(message, style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
        if (hint != null) {
            Text(
                hint,
                color = palette.textDim,
                style = MaterialTheme.typography.bodyMedium,
                textAlign = TextAlign.Center,
            )
        }
        if (offer != null) RemoteButton(offer.title, offer.perform, kind = ButtonKind.Main)
    }
}

/**
 * Something that takes a moment. With a [fraction] from 0 to 1 it is a bar, as for the first copy of
 * the catalog.
 */
@Composable
fun LoadingState(message: String, modifier: Modifier = Modifier, fraction: Float? = null) {
    StateColumn(modifier.semantics(mergeDescendants = true) {}) {
        if (fraction != null) {
            LinearProgressIndicator(
                progress = { fraction.coerceIn(0f, 1f) },
                Modifier.widthIn(max = 280.dp),
                trackColor = palette.divider,
            )
        } else {
            CircularProgressIndicator()
        }
        Text(
            message,
            color = palette.textDim,
            style = MaterialTheme.typography.bodyMedium,
            textAlign = TextAlign.Center,
        )
    }
}

@Composable
private fun StateColumn(modifier: Modifier, content: @Composable () -> Unit) {
    Column(
        modifier.fillMaxWidth().wrapContentWidth().widthIn(max = 420.dp).padding(16.dp, 32.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) { content() }
}
