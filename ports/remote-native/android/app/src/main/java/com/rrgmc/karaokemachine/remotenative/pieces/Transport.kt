package com.rrgmc.karaokemachine.remotenative.pieces

import android.view.accessibility.AccessibilityManager
import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Play or pause, restart, skip and stop. */
data class Transport(
    val isPlaying: Boolean,
    val play: Words,
    val pause: Words,
    val restart: Words,
    val skip: Words,
    val stop: Words,
    /** Why restart and stop do nothing now, with no song on. */
    val noSong: String? = null,
) {
    /** [short] is under the icon, and [long] is for TalkBack and a pointer. */
    data class Words(val short: String, val long: String)

    internal class Item(
        val words: Words,
        @param:DrawableRes val icon: Int,
        val kind: ButtonKind,
        val action: PlayerAction,
        val unavailable: String? = null,
    ) {
        /** A tile and a round button have no room for the reason, so TalkBack alone has it. */
        val refusal = Modifier.semantics { unavailable?.let { stateDescription = it } }
    }

    internal val items
        get() = listOf(
            if (isPlaying) {
                Item(pause, R.drawable.icon_pause, ButtonKind.Main, PlayerAction.Pause)
            } else {
                Item(play, R.drawable.icon_play, ButtonKind.Main, PlayerAction.Play)
            },
            Item(restart, R.drawable.icon_restart, ButtonKind.Soft, PlayerAction.Restart, noSong),
            Item(skip, R.drawable.icon_skip, ButtonKind.Soft, PlayerAction.Skip),
            Item(stop, R.drawable.icon_stop, ButtonKind.Destructive, PlayerAction.Stop, noSong),
        )
}

/** The four as equal tiles, each with its name: nobody can take back a press on one. */
@Composable
fun TransportTiles(transport: Transport, act: PlayerHandler, modifier: Modifier = Modifier) {
    val scope = rememberCoroutineScope()
    Column(modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        transport.items.chunked(if (largeText) 2 else 4).forEach { line ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                line.forEach { item ->
                    Button(
                        onClick = { scope.launch { act(item.action) } },
                        item.refusal.weight(1f).semantics { contentDescription = item.words.long },
                        enabled = item.unavailable == null,
                        shape = MaterialTheme.shapes.large,
                        colors = item.kind.colors(),
                        contentPadding = PaddingValues(horizontal = 4.dp, vertical = 10.dp),
                    ) {
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Mark(item.icon, size = 24.dp)
                            Text(
                                item.words.short,
                                Modifier.clearAndSetSemantics {},
                                overflow = TextOverflow.Ellipsis,
                                maxLines = 1,
                                style = MaterialTheme.typography.labelMedium,
                            )
                        }
                    }
                }
            }
        }
    }
}

/** The four as round buttons, on the line of the title. [pressed] hears of each press. */
@Composable
private fun TransportButtons(
    transport: Transport,
    act: PlayerHandler,
    modifier: Modifier = Modifier,
    pressed: () -> Unit = {},
) {
    val scope = rememberCoroutineScope()
    Row(modifier, Arrangement.spacedBy(4.dp)) {
        transport.items.forEach { item ->
            RoundButton(
                item.words.long,
                item.icon,
                onClick = {
                    pressed()
                    scope.launch { act(item.action) }
                },
                item.refusal,
                item.kind,
                enabled = item.unavailable == null,
                circle = LargeCircle,
            )
        }
    }
}

/** What is on, with all four beside it: for a host in a wide window, who skips and stops all night. */
@Composable
fun OpenTransport(now: NowPlaying, transport: Transport?, act: PlayerHandler, modifier: Modifier = Modifier) =
    TitleAndButtons(now, transport?.let { { TransportButtons(it, act) } }, modifier)

/** What is on, with the [buttons] beside it, or under it where the words would have no room. [end] is last. */
@Composable
private fun TitleAndButtons(
    now: NowPlaying,
    buttons: (@Composable () -> Unit)?,
    modifier: Modifier = Modifier,
    maxLines: Int = Int.MAX_VALUE,
    end: @Composable () -> Unit = {},
) = BoxWithConstraints(modifier) {
    // The four, the chevron, and the gaps.
    val isBeside = maxWidth - 280.dp >= 160.dp.withText()
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            val lines = if (isBeside) maxLines else Int.MAX_VALUE
            NowPlayingText(now, Modifier.weight(1f), MaterialTheme.typography.titleLarge, maxLines = lines)
            if (isBeside) buttons?.invoke()
            end()
        }
        if (!isBeside) buttons?.invoke()
    }
}

/** How long the four stand open in a wide window after the last press on them. */
internal val TransportStaysOpen = 5.seconds

/**
 * What is on, above the queue of a wide window. The chevron shows the four beside the title.
 *
 * **Nothing moves when they come or go**: not a row of the queue, and not the chevron, so two quick presses on
 * it only open and close. Only text so large that the four stand under the title moves the rows.
 *
 * They fold away by themselves, because a tablet often stays on this screen. They stay while [isHeard], which is
 * while a screen reader is on, and while the keyboard is on one of them.
 */
@Composable
fun WideMiniTransport(
    now: NowPlaying,
    transport: Transport?,
    show: String,
    hide: String,
    isOpen: Boolean,
    setOpen: (Boolean) -> Unit,
    act: PlayerHandler,
    modifier: Modifier = Modifier,
    isHeard: Boolean = rememberTouchExploration(),
) {
    var presses by remember { mutableIntStateOf(0) }
    var hasFocus by remember { mutableStateOf(false) }
    LaunchedEffect(isOpen, presses, isHeard, hasFocus) {
        if (!isOpen) hasFocus = false
        if (!isOpen || isHeard || hasFocus) return@LaunchedEffect
        delay(TransportStaysOpen)
        setOpen(false)
    }
    Column(modifier) {
        val focus = Modifier.onFocusChanged { hasFocus = it.hasFocus }
        TitleAndButtons(
            now,
            if (isOpen && transport != null) {
                { TransportButtons(transport, act, focus) { presses += 1 } }
            } else {
                null
            },
            Modifier.padding(top = 8.dp),
            // A long title would become higher beside the buttons.
            maxLines = 1,
        ) { if (transport != null) FoldButton(show, hide, isOpen, setOpen) }
        RowLine(Modifier.padding(top = 8.dp))
    }
}

@Composable
private fun FoldButton(show: String, hide: String, isOpen: Boolean, setOpen: (Boolean) -> Unit) = RoundButton(
    if (isOpen) hide else show,
    if (isOpen) R.drawable.icon_unfolded else R.drawable.icon_folded,
    onClick = { setOpen(!isOpen) },
    kind = if (isOpen) ButtonKind.Now else ButtonKind.Plain,
)

/** Whether a screen reader reads what a finger touches. */
@Composable
private fun rememberTouchExploration(): Boolean {
    val context = LocalContext.current
    val manager = remember(context) { context.getSystemService(AccessibilityManager::class.java) }
    var isOn by remember(manager) { mutableStateOf(manager.isTouchExplorationEnabled) }
    DisposableEffect(manager) {
        val listener = AccessibilityManager.TouchExplorationStateChangeListener { isOn = it }
        manager.addTouchExplorationStateChangeListener(listener)
        onDispose { manager.removeTouchExplorationStateChangeListener(listener) }
    }
    return isOn
}

/**
 * What is on, above the queue of a phone, with the transport folded away under it. It ends somebody's turn, and
 * this is a phone in a dark room.
 *
 * With no [transport], the phone may not use it, and there is nothing to unfold. [show] and [hide] are
 * the button's labels.
 */
@Composable
fun MiniTransport(
    now: NowPlaying,
    transport: Transport?,
    show: String,
    hide: String,
    isOpen: Boolean,
    setOpen: (Boolean) -> Unit,
    act: PlayerHandler,
    modifier: Modifier = Modifier,
) {
    Column(modifier) {
        Row(
            Modifier.padding(top = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            NowPlayingText(now, Modifier.weight(1f), titleStyle = MaterialTheme.typography.titleLarge)
            if (transport != null) {
                FoldButton(show, hide, isOpen, setOpen)
            }
        }
        AnimatedVisibility(transport != null && isOpen) {
            if (transport != null) TransportTiles(transport, act, Modifier.padding(top = 8.dp))
        }
        RowLine(Modifier.padding(top = 8.dp))
    }
}

/** What is said while the machine does not answer. */
sealed interface MachineGap {
    /** With nothing to report yet. */
    data class Trying(val text: String) : MachineGap

    data class Lost(val reason: String, val detail: String? = null) : MachineGap
}

/** What stands in the place of [PlayerBar] while there is no machine to play on. */
@Composable
fun PlayerAwayBar(gap: MachineGap, windowInsets: WindowInsets, modifier: Modifier = Modifier) {
    Surface(modifier, color = if (gap is MachineGap.Lost) palette.alertSoft else palette.raised) {
        Column {
            RowLine()
            Row(
                Modifier
                    .fillMaxWidth()
                    .windowInsetsPadding(windowInsets)
                    .padding(horizontal = 16.dp, vertical = 10.dp)
                    .heightIn(min = TouchTarget)
                    .semantics(mergeDescendants = true) {
                        if (gap is MachineGap.Lost) liveRegion = LiveRegionMode.Polite
                    },
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                when (gap) {
                    is MachineGap.Trying -> {
                        CircularProgressIndicator(Modifier.size(20.dp), color = palette.textDim, strokeWidth = 2.dp)
                        Text(gap.text, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
                    }
                    is MachineGap.Lost -> {
                        Mark(R.drawable.icon_alert, size = 24.dp, tint = palette.alert)
                        Column {
                            Text(gap.reason, style = MaterialTheme.typography.titleMedium)
                            gap.detail?.let {
                                Text(it, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
                            }
                        }
                    }
                }
            }
        }
    }
}

/**
 * What plays, along the bottom of a wide screen, always visible. Its ground goes on behind the system's
 * navigation bar. [open] shows the whole card. Without it the button's place stays empty, for the screen that
 * shows the card already.
 *
 * It has no transport: this bar is on every screen, and a press there would stop somebody's song by a slip.
 */
@Composable
fun PlayerBar(
    now: NowPlaying,
    position: Position,
    openLabel: String,
    open: (() -> Unit)?,
    modifier: Modifier = Modifier,
    windowInsets: WindowInsets =
        WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal),
) {
    Surface(modifier, color = palette.raised) {
        Column {
            RowLine()
            BoxWithConstraints(
                Modifier.windowInsetsPadding(windowInsets).padding(horizontal = 16.dp, vertical = 10.dp),
            ) {
                // On one line where it fits, and else the position under the title.
                val isOneLine = maxWidth >= 680.dp && !largeText
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(16.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        // Shortened, so that the bar keeps its height. The card shows the whole of a long title.
                        NowPlayingText(now, Modifier.weight(3f), maxLines = if (largeText) 2 else 1)
                        if (isOneLine) PositionBar(position, Modifier.weight(2f))
                        if (open != null) {
                            RoundButton(
                                openLabel, R.drawable.icon_unfolded, open, kind = ButtonKind.Soft, circle = LargeCircle,
                            )
                        } else {
                            Spacer(Modifier.size(TouchTarget))
                        }
                    }
                    if (!isOneLine) PositionBar(position)
                }
            }
        }
    }
}
