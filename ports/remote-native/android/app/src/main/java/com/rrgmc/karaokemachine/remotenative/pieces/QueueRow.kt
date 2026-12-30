package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** What a row says about a song in the queue. */
data class QueueEntry(
    val title: String,
    /** The place, from 1. None for a request that waits for a turn and has no place yet. */
    val place: Int? = null,
    val artist: String? = null,
    val singer: Singer? = null,
    /** Such as `~7 min`. None when the machine does not know. */
    val wait: String? = null,
    /** For a song that this phone added: the words TalkBack says for the amber mark. */
    val mine: String? = null,
) {
    internal val spoken get() = spoken(place?.toString(), title, artist, singer?.name, mine, wait)
}

/** A song in the queue: its place, whose it is, and how long until its turn. */
@Composable
fun QueueRow(
    entry: QueueEntry,
    moreLabel: String,
    modifier: Modifier = Modifier,
    actions: List<RowAction> = emptyList(),
) {
    val menu = rememberRowMenu()
    val mark = palette.nowMark
    Row(
        modifier
            .fillMaxWidth()
            .opens(menu, actions)
            .drawBehind {
                // In the margin, so that every title starts at the same place.
                if (entry.mine != null) {
                    val width = 3.dp.toPx()
                    drawRoundRect(
                        mark,
                        Offset(6.dp.toPx(), 6.dp.toPx()),
                        Size(width, size.height - 12.dp.toPx()),
                        CornerRadius(width / 2),
                    )
                }
            }
            .heightIn(min = 64.dp)
            .padding(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (entry.place != null && !largeText) Place(entry.place)
        Column(Modifier.weight(1f).rowWords(entry.spoken, actions)) {
            // At the largest sizes the place and the wait leave no room beside the title.
            if (largeText) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    entry.place?.let { Place(it) }
                    entry.wait?.let { Wait(it) }
                }
            }
            Text(entry.title, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.SemiBold)
            if (entry.artist != null || entry.singer != null) {
                Text(
                    buildAnnotatedString {
                        append(entry.artist.orEmpty())
                        if (entry.artist != null && entry.singer != null) append(DOT)
                        entry.singer?.let { append(it, palette) }
                    },
                    color = palette.textDim,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
        }
        if (entry.wait != null && !largeText) Wait(entry.wait)
        if (actions.isNotEmpty()) {
            Row(Modifier.offset(x = 4.dp)) { MoreMenu(moreLabel, actions, menu) }
        }
    }
}

@Composable
private fun Place(place: Int) {
    Text(
        place.toString(),
        Modifier.widthIn(min = 24.dp.withText()).clearAndSetSemantics {},
        color = palette.textDim,
        textAlign = if (largeText) TextAlign.Start else TextAlign.End,
        style = MaterialTheme.typography.bodyLarge,
    )
}

@Composable
private fun Wait(wait: String) {
    Text(
        wait,
        Modifier.clearAndSetSemantics {},
        color = palette.textDim,
        style = MaterialTheme.typography.bodyMedium,
    )
}
