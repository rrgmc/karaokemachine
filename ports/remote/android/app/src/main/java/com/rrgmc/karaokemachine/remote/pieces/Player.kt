package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.SliderState
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

/** Everything that the player's controls can ask for. */
sealed interface PlayerAction {
    data object Play : PlayerAction
    data object Pause : PlayerAction
    data object Restart : PlayerAction
    data object Skip : PlayerAction
    data object Stop : PlayerAction
    data object KeyDown : PlayerAction
    data object KeyUp : PlayerAction
    data object KeyReset : PlayerAction
    data object TempoDown : PlayerAction
    data object TempoUp : PlayerAction
    data object TempoReset : PlayerAction

    /** From 0 to 100. */
    data class Volume(val level: Int) : PlayerAction
    data class Melody(val on: Boolean) : PlayerAction
    data object Demo : PlayerAction
}

/** One function takes them all, and returns when the machine has answered. */
typealias PlayerHandler = suspend (PlayerAction) -> Unit

/** What is on, as every player view shows it. */
data class NowPlaying(
    /** The song's title, or the sentence for no song. */
    val title: String,
    val artist: String? = null,
    /** The whole phrase, such as `for Nina`. */
    val singer: String? = null,
    /** A line of less weight, such as the hint under a demo song. */
    val hint: String? = null,
    /** A line that somebody has to see, such as the player being away. */
    val warning: String? = null,
)

/** How far the song is. */
data class Position(
    /** From 0 to 1. */
    val fraction: Float,
    /** `--:--` for a time that is not known. */
    val elapsed: String,
    val total: String,
    /** What the bar is, for TalkBack. */
    val label: String,
)

@Composable
internal fun NowPlayingText(
    now: NowPlaying,
    modifier: Modifier = Modifier,
    titleStyle: TextStyle = MaterialTheme.typography.titleMedium,
    centered: Boolean = false,
    maxLines: Int = Int.MAX_VALUE,
) {
    val align = if (centered) TextAlign.Center else TextAlign.Start
    Column(
        modifier.semantics(mergeDescendants = true) {},
        horizontalAlignment = if (centered) Alignment.CenterHorizontally else Alignment.Start,
    ) {
        Text(
            now.title,
            fontWeight = FontWeight.SemiBold,
            overflow = TextOverflow.Ellipsis,
            maxLines = maxLines,
            style = titleStyle,
            textAlign = align,
        )
        listOf(
            now.artist to palette.textDim,
            now.singer to palette.now,
            now.hint to palette.textDim,
            now.warning to palette.now,
        ).forEach { (text, color) ->
            if (text != null) {
                Text(
                    text,
                    color = color,
                    fontWeight = if (text == now.singer) FontWeight.Medium else null,
                    overflow = TextOverflow.Ellipsis,
                    maxLines = maxLines,
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = align,
                )
            }
        }
    }
}

@Composable
internal fun PositionBar(position: Position, modifier: Modifier = Modifier) {
    Column(
        modifier.clearAndSetSemantics {
            contentDescription = position.label
            stateDescription = "${position.elapsed} / ${position.total}"
        },
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        LinearProgressIndicator(
            progress = { position.fraction.coerceIn(0f, 1f) },
            Modifier.fillMaxWidth().heightIn(min = 6.dp),
            color = palette.nowMark,
            trackColor = palette.divider,
            // Material's dot at the end is in the color of what has played.
            drawStopIndicator = {},
        )
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
            Text(position.elapsed, color = palette.textDim, style = MaterialTheme.typography.bodySmall)
            Text(position.total, color = palette.textDim, style = MaterialTheme.typography.bodySmall)
        }
    }
}

/**
 * Everything on the *Now* tab: the song, how far it is, and the controls that change how it sounds.
 *
 * A control that this phone may not use is left out, and is not drawn. One that the song refuses is
 * drawn and disabled, with the reason in `unavailable`.
 */
data class Player(
    val now: NowPlaying,
    val position: Position,
    val demo: Demo? = null,
    val key: Step? = null,
    val tempo: Step? = null,
    val volume: Volume? = null,
    val melody: Melody? = null,
    /**
     * Why the key, the tempo and the melody do nothing now, with no song on. The title above them shows it,
     * so this is for TalkBack alone.
     */
    val noSong: String? = null,
) {
    /** The offer to play something while nobody sings. */
    data class Demo(val label: String, val button: String, val unavailable: String? = null)

    data class Step(
        val label: String,
        /** Such as `+2` or `95%`. */
        val value: String,
        val down: String,
        val up: String,
        val reset: String,
        val unavailable: String? = null,
    )

    /** [value] is from 0 to 100. [spoken] is for TalkBack, where the label is short for something. */
    data class Volume(
        val label: String,
        val value: Int,
        val unavailable: String? = null,
        val spoken: String = label,
    )

    data class Melody(val label: String, val isOn: Boolean, val unavailable: String? = null)
}

@Composable
fun PlayerCard(player: Player, act: PlayerHandler, modifier: Modifier = Modifier) {
    val scope = rememberCoroutineScope()
    fun send(action: PlayerAction): () -> Unit = { scope.launch { act(action) } }

    Column(modifier.fillMaxWidth()) {
        NowPlayingText(
            player.now,
            Modifier.fillMaxWidth(),
            titleStyle = MaterialTheme.typography.headlineSmall,
            centered = true,
        )
        PositionBar(player.position, Modifier.padding(vertical = 14.dp))
        player.demo?.let { demo ->
            ControlRow(demo.label, demo.unavailable) { enabled ->
                RemoteButton(demo.button, send(PlayerAction.Demo), enabled = enabled)
            }
        }
        player.key?.let {
            StepRow(
                it,
                player.noSong,
                send(PlayerAction.KeyDown),
                send(PlayerAction.KeyUp),
                send(PlayerAction.KeyReset),
            )
        }
        player.tempo?.let {
            StepRow(
                it,
                player.noSong,
                send(PlayerAction.TempoDown),
                send(PlayerAction.TempoUp),
                send(PlayerAction.TempoReset),
            )
        }
        player.volume?.let { VolumeRow(it, act) }
        player.melody?.let { MelodyRow(it, player.noSong, act) }
    }
}

/** A name, and its control at the other end, or under it where the two do not fit on one line. */
@Composable
private fun ControlRow(label: String, unavailable: String?, control: @Composable (enabled: Boolean) -> Unit) {
    RowLine()
    Unavailable(unavailable, Modifier.padding(vertical = 6.dp)) { enabled ->
        FlowRow(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            ControlLabel(label, Modifier.padding(end = 12.dp))
            control(enabled)
        }
    }
}

@Composable
private fun ControlLabel(text: String, modifier: Modifier = Modifier) {
    Text(text, modifier, fontWeight = FontWeight.Medium, style = MaterialTheme.typography.bodyLarge)
}

/**
 * Minus, value and plus in one pill, with the way back beside it. Material has no control with this
 * meaning, so the shape is the current remote's and the buttons are Material's.
 */
@Composable
private fun StepRow(
    step: Player.Step,
    noSong: String?,
    down: () -> Unit,
    up: () -> Unit,
    reset: () -> Unit,
) {
    ControlRow(step.label, step.unavailable) { allowed ->
        val enabled = allowed && noSong == null
        val back = @Composable {
            RemoteButton(
                step.reset,
                reset,
                Modifier.semantics { contentDescription = "${step.label}, ${step.reset}" }.refused(noSong),
                ButtonKind.Plain,
                enabled,
                // So that the label, this and the pill have one line on a phone with larger text.
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
            )
        }
        if (largeText) {
            Column(
                verticalArrangement = Arrangement.spacedBy(8.dp),
                horizontalAlignment = Alignment.End,
            ) {
                Stepper(step, enabled, noSong, down, up)
                back()
            }
        } else {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                back()
                Stepper(step, enabled, noSong, down, up)
            }
        }
    }
}

@Composable
private fun Stepper(step: Player.Step, enabled: Boolean, noSong: String?, down: () -> Unit, up: () -> Unit) {
    // The value is said again after each press, so nobody has to go and look for it.
    val value = Modifier.semantics { stateDescription = noSong ?: step.value }
    Surface(shape = CircleShape, color = palette.surface) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            RoundButton(step.down, R.drawable.icon_minus, down, value, ButtonKind.Soft, enabled, circle = LargeCircle)
            Text(
                step.value,
                Modifier
                    .widthIn(min = 56.dp)
                    .clearAndSetSemantics { contentDescription = "${step.label}, ${step.value}" },
                color = if (enabled) palette.text else palette.text.copy(alpha = 0.4f),
                fontWeight = FontWeight.SemiBold,
                textAlign = TextAlign.Center,
                style = MaterialTheme.typography.bodyLarge,
            )
            RoundButton(step.up, R.drawable.icon_plus, up, value, ButtonKind.Soft, enabled, circle = LargeCircle)
        }
    }
}

/** Says [why] a control does nothing now. */
private fun Modifier.refused(why: String?): Modifier =
    if (why == null) this else semantics { stateDescription = why }

/** Steps of five, as the machine's other remotes take. */
internal fun volumeLevel(value: Float): Int = (value / 5).roundToInt() * 5

@Composable
private fun VolumeRow(volume: Player.Volume, act: PlayerHandler) {
    // Where the finger has it. The machine's own updates must not pull the slider from under it.
    var draft by remember { mutableStateOf<Float?>(null) }
    var isDragging by remember { mutableStateOf(false) }
    // Counts the levels sent, so that only the answer to the last one gives the slider back.
    var sent by remember { mutableIntStateOf(0) }
    val scope = rememberCoroutineScope()
    val shown = "${draft?.let(::volumeLevel) ?: volume.value}%"

    val place = remember { SliderState(trackRange = 0f..100f) }
    place.value = draft ?: volume.value.toFloat()
    val slider = @Composable { enabled: Boolean, modifier: Modifier ->
        Slider(
            place,
            onValueChange = {
                draft = it
                isDragging = true
            },
            modifier.semantics {
                contentDescription = volume.spoken
                stateDescription = shown
            },
            enabled,
            onValueChangeFinished = {
                isDragging = false
                draft?.let { level ->
                    sent += 1
                    val mine = sent
                    scope.launch {
                        act(PlayerAction.Volume(volumeLevel(level)))
                        // Not while a later drag goes on, or waits for its own answer.
                        if (!isDragging && mine == sent) draft = null
                    }
                }
            },
            // No `steps`: Material would draw a dot at each one.
            colors = SliderDefaults.colors(inactiveTrackColor = palette.divider),
        )
    }
    val name = @Composable { ControlLabel(volume.label, Modifier.clearAndSetSemantics {}) }
    val percent = @Composable {
        Text(
            shown,
            Modifier.clearAndSetSemantics {},
            fontWeight = FontWeight.SemiBold,
            style = MaterialTheme.typography.bodyLarge,
        )
    }

    RowLine()
    Unavailable(volume.unavailable, Modifier.padding(vertical = 6.dp)) { enabled ->
        if (largeText) {
            Column {
                Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
                    name()
                    percent()
                }
                slider(enabled, Modifier)
            }
        } else {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                name()
                slider(enabled, Modifier.weight(1f))
                percent()
            }
        }
    }
}

@Composable
private fun MelodyRow(melody: Player.Melody, noSong: String?, act: PlayerHandler) {
    // The new position while the machine has not answered yet.
    var pending by remember { mutableStateOf<Boolean?>(null) }
    val scope = rememberCoroutineScope()
    val isOn = pending ?: melody.isOn

    RowLine()
    Unavailable(melody.unavailable, Modifier.padding(vertical = 6.dp)) { allowed ->
        val enabled = allowed && noSong == null
        // The words press the switch as well, so the target is the whole row.
        Row(
            Modifier
                .fillMaxWidth()
                .refused(noSong)
                .toggleable(isOn, enabled, Role.Switch) { on ->
                    // One press at a time: the machine has a switch and no *on*.
                    if (pending != null) return@toggleable
                    pending = on
                    scope.launch {
                        act(PlayerAction.Melody(on))
                        pending = null
                    }
                }
                .heightIn(min = TouchTarget),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ControlLabel(melody.label, Modifier.weight(1f).padding(end = 12.dp))
            Switch(
                isOn,
                onCheckedChange = null,
                enabled = enabled,
                // Amber, because it is on now.
                colors = SwitchDefaults.colors(
                    checkedThumbColor = palette.raised,
                    checkedTrackColor = palette.nowMark,
                    uncheckedTrackColor = palette.surface,
                ),
            )
        }
    }
}
