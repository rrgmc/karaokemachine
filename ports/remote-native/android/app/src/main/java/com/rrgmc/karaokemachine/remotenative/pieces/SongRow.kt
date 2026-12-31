package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** What a row says about a song. */
data class Song(
    val title: String,
    val artist: String? = null,
    /** The song's number, as the person reads it, such as `#1001`. */
    val number: String? = null,
    /** None for a length that is not known. */
    val length: String? = null,
    /** The language or the tags. */
    val tags: List<String> = emptyList(),
    val singer: Singer? = null,
    val isFavorite: Boolean = false,
) {
    internal val firstLine get() = listOfNotNull(artist, length).filter { it.isNotEmpty() }.joinToString(DOT)
    internal val spoken get() = spoken(title, artist, length, singer?.name, *tags.toTypedArray(), number)
}

/** The words on the row's buttons, the same for every row. */
data class SongRowLabels(
    val queue: String,
    val favorite: String,
    /** The star's label for a song that is in a folder. */
    val favorited: String,
    val more: String,
)

/**
 * A song in a list: the title across the row, and its buttons on the line under it.
 *
 * [badge] is the answer to the last press, and takes the place of `+` and ⋯ while it is there. A
 * [question] takes the place of the whole second line. With no [queue], [star] or [actions], the phone may
 * not do that, and the button is not drawn.
 */
@Composable
fun SongRow(
    song: Song,
    labels: SongRowLabels,
    modifier: Modifier = Modifier,
    badge: RowAnswer? = null,
    question: RowQuestion? = null,
    queue: (() -> Unit)? = null,
    star: (() -> Unit)? = null,
    actions: List<RowAction> = emptyList(),
) {
    val menu = rememberRowMenu()
    Column(
        modifier.fillMaxWidth().opens(menu, actions).padding(horizontal = 16.dp, vertical = 8.dp),
    ) {
        Row(
            Modifier.fillMaxWidth().rowWords(song.spoken, actions),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                song.title,
                Modifier.weight(1f).alignByBaseline(),
                style = MaterialTheme.typography.bodyLarge,
                fontWeight = FontWeight.SemiBold,
            )
            if (song.number != null && !largeText) SongNumber(song.number, Modifier.alignByBaseline())
        }
        if (question != null) {
            Question(question)
        } else if (largeText) {
            SongDetails(song)
            SongButtons(song, labels, badge, queue, star, actions, menu)
        } else {
            Row(verticalAlignment = Alignment.CenterVertically) {
                SongDetails(song, Modifier.weight(1f))
                SongButtons(song, labels, badge, queue, star, actions, menu)
            }
        }
    }
}

/**
 * *It is in the queue already*, with the two answers. A badge goes away by itself and a question must
 * not: silence is no answer.
 */
class RowQuestion(val text: String, val yes: String, val no: String, val answer: (Boolean) -> Unit)

@Composable
private fun Question(question: RowQuestion) {
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            question.text,
            Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            color = palette.now,
            fontWeight = FontWeight.SemiBold,
            style = MaterialTheme.typography.bodyMedium,
        )
        Row(verticalAlignment = Alignment.CenterVertically) {
            RemoteButton(question.yes, { question.answer(true) })
            RoundButton(question.no, R.drawable.icon_close, { question.answer(false) })
        }
    }
}

/** Under the title. TalkBack has all of it from the title's line. */
@Composable
private fun SongDetails(song: Song, modifier: Modifier = Modifier) {
    val lines = if (largeText) Int.MAX_VALUE else 1
    Column(modifier.clearAndSetSemantics {}) {
        if (largeText && song.number != null) SongNumber(song.number)
        if (song.firstLine.isNotEmpty()) {
            Text(
                song.firstLine,
                color = palette.textDim,
                overflow = TextOverflow.Ellipsis,
                maxLines = lines,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        if (song.singer != null || song.tags.isNotEmpty()) {
            Text(
                buildAnnotatedString {
                    song.singer?.let { append(it, palette) }
                    if (song.singer != null && song.tags.isNotEmpty()) append(DOT)
                    append(song.tags.joinToString(", "))
                },
                color = palette.textDim,
                overflow = TextOverflow.Ellipsis,
                maxLines = lines,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
    }
}

@Composable
private fun SongNumber(number: String, modifier: Modifier = Modifier) {
    Text(number, modifier, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
}

@Composable
private fun SongButtons(
    song: Song,
    labels: SongRowLabels,
    badge: RowAnswer?,
    queue: (() -> Unit)?,
    star: (() -> Unit)?,
    actions: List<RowAction>,
    menu: RowMenu,
) {
    // The last circle then ends where the number above it ends. Each stands in a larger area.
    val edge = if (largeText) (-4).dp else 4.dp
    // Eight between the circles as they are drawn. A larger circle fills more of its area.
    val gap = (40.dp.withText() - 40.dp).coerceAtMost(8.dp)
    Row(
        Modifier.offset(x = if (badge == null || largeText) edge else 0.dp),
        horizontalArrangement = Arrangement.spacedBy(gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (star != null) {
            RoundButton(
                if (song.isFavorite) labels.favorited else labels.favorite,
                if (song.isFavorite) R.drawable.icon_star_on else R.drawable.icon_star,
                star,
                Modifier.semantics { selected = song.isFavorite },
                if (song.isFavorite) ButtonKind.Now else ButtonKind.Plain,
            )
        }
        if (badge != null) {
            RowBadge(badge, Modifier.padding(start = 4.dp))
        } else {
            if (queue != null) RoundButton(labels.queue, R.drawable.icon_plus, queue, kind = ButtonKind.Main)
            MoreMenu(labels.more, actions, menu)
        }
    }
}
