package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette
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

/** The four as round buttons, for the player bar. */
@Composable
private fun TransportButtons(transport: Transport, act: PlayerHandler) {
    val scope = rememberCoroutineScope()
    Row(horizontalArrangement = Arrangement.spacedBy(if (largeText) 8.dp else 4.dp)) {
        transport.items.forEach { item ->
            RoundButton(
                item.words.long,
                item.icon,
                onClick = { scope.launch { act(item.action) } },
                item.refusal,
                item.kind,
                enabled = item.unavailable == null,
            )
        }
    }
}

/**
 * What is on, above the queue, with the transport folded away under it. It ends somebody's turn, and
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
                RoundButton(
                    if (isOpen) hide else show,
                    if (isOpen) R.drawable.icon_unfolded else R.drawable.icon_folded,
                    onClick = { setOpen(!isOpen) },
                    kind = if (isOpen) ButtonKind.Now else ButtonKind.Plain,
                )
            }
        }
        AnimatedVisibility(transport != null && isOpen) {
            if (transport != null) TransportTiles(transport, act, Modifier.padding(top = 8.dp))
        }
        RowLine(Modifier.padding(top = 8.dp))
    }
}

/**
 * The player along the bottom of a wide screen, always visible. Its ground goes on behind the system's
 * navigation bar.
 *
 * With no [transport], the phone may not use it. [open] shows the whole card.
 */
@Composable
fun PlayerBar(
    now: NowPlaying,
    position: Position,
    transport: Transport?,
    openLabel: String,
    open: () -> Unit,
    act: PlayerHandler,
    modifier: Modifier = Modifier,
    windowInsets: WindowInsets =
        WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal),
) {
    // Shortened, so that the bar keeps its height. The card shows the whole of a long title.
    val words = @Composable { place: Modifier ->
        NowPlayingText(now, place, maxLines = if (largeText) 2 else 1)
    }
    val openButton = @Composable {
        RoundButton(openLabel, R.drawable.icon_unfolded, open, kind = ButtonKind.Soft)
    }
    Surface(modifier, color = palette.raised) {
        Column {
            RowLine()
            BoxWithConstraints(
                Modifier.windowInsetsPadding(windowInsets).padding(horizontal = 16.dp, vertical = 10.dp),
            ) {
                // Three columns where they fit, and two lines where they do not: a narrow window.
                if (maxWidth >= 680.dp && !largeText) {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(20.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        words(Modifier.weight(1f))
                        if (transport != null) TransportButtons(transport, act)
                        Row(
                            Modifier.weight(1f),
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            PositionBar(position, Modifier.weight(1f))
                            openButton()
                        }
                    }
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            words(Modifier.weight(1f))
                            if (transport != null && !largeText) TransportButtons(transport, act)
                            openButton()
                        }
                        if (transport != null && largeText) TransportButtons(transport, act)
                        PositionBar(position)
                    }
                }
            }
        }
    }
}
