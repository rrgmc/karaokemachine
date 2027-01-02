package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.math.max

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
    /** Its page on YouTube. */
    val link: String = "",
)

/** The narrowest row that has the extra buttons beside the artist. */
private val RoomForExtras = 480.dp

/**
 * A song in a list: the title across the row, and its buttons on the line under it.
 *
 * [extras] are the steps that only the ⋯ above the list shows, such as *play now*. They take a line of their
 * own on a phone. A row offers nothing by a long press, and nothing to TalkBack beside its buttons, so with
 * no [extras] nothing on it can skip the line. [removal] takes the song out of the list that shows it.
 *
 * [badge] is the answer to the last press, and takes the place of `+` and the [extras] while it is there. A
 * [question] takes the place of the whole second line. With no [queue], [star] or [link], the phone may not
 * do that or the song has none, and the button is not drawn. With a [queueRefusal], `+` stays in its place and
 * says why it can do nothing now.
 */
@Composable
fun SongRow(
    song: Song,
    labels: SongRowLabels,
    modifier: Modifier = Modifier,
    badge: RowAnswer? = null,
    question: RowQuestion? = null,
    queue: (() -> Unit)? = null,
    queueRefusal: String? = null,
    star: (() -> Unit)? = null,
    link: (() -> Unit)? = null,
    extras: List<RowAction> = emptyList(),
    removal: RowAction? = null,
) {
    Column(modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        Row(
            Modifier.fillMaxWidth().rowWords(song.spoken),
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
        } else {
            DetailsAndButtons({ SongDetails(song) }, isTogether = extras.isEmpty() && !largeText) {
                if (star != null) {
                    RowButton(
                        if (song.isFavorite) labels.favorited else labels.favorite,
                        if (song.isFavorite) R.drawable.icon_star_on else R.drawable.icon_star,
                        star,
                        Modifier.semantics { selected = song.isFavorite },
                        if (song.isFavorite) ButtonKind.Now else ButtonKind.Plain,
                    )
                }
                if (link != null) RowButton(labels.link, R.drawable.icon_youtube, link)
                if (badge != null) {
                    RowBadge(badge)
                } else {
                    if (queue != null) {
                        RowButton(
                            labels.queue,
                            R.drawable.icon_plus,
                            queue,
                            queueRefusal?.let { why -> Modifier.semantics { stateDescription = why } } ?: Modifier,
                            ButtonKind.Main,
                            enabled = queueRefusal == null,
                        )
                    }
                    extras.forEach { ActionButton(it) }
                }
                if (removal != null) ActionButton(removal)
            }
        }
    }
}

/**
 * The second line of a row: the [details], and the [buttons] at the end of it. Unless they stand [isTogether],
 * the buttons have a line of their own in a narrow row, and as many lines as they need.
 */
@Composable
internal fun DetailsAndButtons(
    details: @Composable () -> Unit,
    isTogether: Boolean,
    buttons: @Composable () -> Unit,
) = Layout(
    {
        Box { details() }
        FlowRow(
            // As high with the answer to a press as with the buttons, so that no row moves under a finger.
            Modifier.heightIn(min = maxOf(SmallCircle, badgeHeight)),
            Arrangement.spacedBy(CircleGap, Alignment.End),
            Arrangement.spacedBy(CircleGap),
            Alignment.CenterVertically,
        ) { buttons() }
    },
) { (details, buttons), room ->
    val width = room.maxWidth
    val pressed = buttons.measure(Constraints(maxWidth = width))
    if (isTogether || width >= RoomForExtras.roundToPx()) {
        val said = details.measure(Constraints(maxWidth = max(width - pressed.width - 8.dp.roundToPx(), 0)))
        val height = max(said.height, pressed.height)
        layout(width, height) {
            said.placeRelative(0, (height - said.height) / 2)
            pressed.placeRelative(width - pressed.width, (height - pressed.height) / 2)
        }
    } else {
        val said = details.measure(Constraints(maxWidth = width))
        val gap = if (said.height > 0) 4.dp.roundToPx() else 0
        layout(width, said.height + gap + pressed.height) {
            said.placeRelative(0, 0)
            pressed.placeRelative(width - pressed.width, said.height + gap)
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
