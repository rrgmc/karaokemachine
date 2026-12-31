package com.rrgmc.karaokemachine.remotenative.app

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.NavigationDrawerItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerBar
import com.rrgmc.karaokemachine.remotenative.pieces.RoundButton
import com.rrgmc.karaokemachine.remotenative.pieces.largeText
import com.rrgmc.karaokemachine.remotenative.screens.NowSheet
import com.rrgmc.karaokemachine.remotenative.sing.nowPlaying
import com.rrgmc.karaokemachine.remotenative.sing.press
import com.rrgmc.karaokemachine.remotenative.sing.shown
import com.rrgmc.karaokemachine.remotenative.sing.transport
import com.rrgmc.karaokemachine.remotenative.songs.title
import com.rrgmc.karaokemachine.remotenative.theme.palette

/**
 * Whether the window has the sidebar and the player bar, so that no screen draws a second way to the lists
 * or a second player.
 */
val LocalHasSidebar = staticCompositionLocalOf { false }

/**
 * The sidebar needs a tablet's window. A phone on its side is wide enough and too low, and the largest text
 * needs the width for the lists.
 */
val hasRoomForSidebar: Boolean
    @Composable get() = LocalWindowInfo.current.containerDpSize.let { it.width >= 600.dp && it.height >= 480.dp } &&
        !largeText

/**
 * An entry of the sidebar. The three lists of the Songs tab are entries of their own, and there is none for
 * the player, which stands along the bottom.
 */
sealed interface SidebarEntry {
    @get:DrawableRes
    val icon: Int

    fun title(words: Wording): String

    data class Songs(val list: BrowseMode) : SidebarEntry {
        override val icon
            get() = when (list) {
                BrowseMode.SONGS -> AppTab.Songs.icon
                BrowseMode.ARTISTS -> R.drawable.icon_person
                BrowseMode.FAVORITES -> R.drawable.icon_star
            }

        override fun title(words: Wording) = list.title(words)
    }

    data class Screen(val tab: AppTab) : SidebarEntry {
        override val icon get() = tab.icon

        override fun title(words: Wording) = tab.title(words)
    }

    companion object {
        /** The entries of a phone that reaches these [tabs]. */
        fun of(tabs: List<AppTab>): List<SidebarEntry> = tabs.flatMap { tab ->
            when (tab) {
                AppTab.Songs -> BrowseMode.entries.map(::Songs)
                AppTab.Now -> emptyList()
                AppTab.Queue, AppTab.Host, AppTab.Setup -> listOf(Screen(tab))
            }
        }

        /** The entry of the screen that is shown. The queue stands in for *Now*, which only the tabs have. */
        fun shown(tab: AppTab, list: BrowseMode): SidebarEntry = when (tab) {
            AppTab.Songs -> Songs(list)
            AppTab.Now -> Screen(AppTab.Queue)
            AppTab.Queue, AppTab.Host, AppTab.Setup -> Screen(tab)
        }
    }
}

private fun RemoteStore.open(entry: SidebarEntry) = when (entry) {
    is SidebarEntry.Songs -> show(entry.list)
    is SidebarEntry.Screen -> show(entry.tab)
}

/** The way to every screen: the names beside their icons where the window is wide, and under them where not. */
@Composable
fun Sidebar(store: RemoteStore) {
    val shown = SidebarEntry.shown(store.tab, store.songs.list.mode)
    val entries = SidebarEntry.of(store.tabs)
    if (LocalWindowInfo.current.containerDpSize.width >= 840.dp) {
        WideSidebar(store, entries, shown)
    } else {
        Rail(store, entries, shown)
    }
}

@Composable
private fun WideSidebar(store: RemoteStore, entries: List<SidebarEntry>, shown: SidebarEntry) {
    Surface(Modifier.fillMaxHeight(), color = palette.surface) {
        Column(
            Modifier
                .windowInsetsPadding(barInsets.only(WindowInsetsSides.Vertical + WindowInsetsSides.Start))
                .width(232.dp)
                .verticalScroll(rememberScrollState())
                .selectableGroup()
                .padding(12.dp),
            Arrangement.spacedBy(4.dp),
        ) {
            entries.forEach { entry ->
                NavigationDrawerItem(
                    label = { Text(entry.title(store.words)) },
                    selected = entry == shown,
                    onClick = { store.open(entry) },
                    icon = { Mark(entry.icon, size = 24.dp) },
                    badge = store.countAt(entry)?.let { { Count(it) } },
                )
            }
        }
    }
}

@Composable
private fun Rail(store: RemoteStore, entries: List<SidebarEntry>, shown: SidebarEntry) {
    // The rail is 80 wide.
    val style = nameStyle(entries.map { it.title(store.words) }, room = 72.dp)
    NavigationRail(
        containerColor = palette.surface,
        windowInsets = barInsets.only(WindowInsetsSides.Vertical + WindowInsetsSides.Start),
    ) {
        Column(
            Modifier.verticalScroll(rememberScrollState()),
            Arrangement.spacedBy(8.dp),
            Alignment.CenterHorizontally,
        ) {
            entries.forEach { entry ->
                NavigationRailItem(
                    selected = entry == shown,
                    onClick = { store.open(entry) },
                    icon = {
                        BadgedBox({ store.countAt(entry)?.let { Count(it) } }) { Mark(entry.icon, size = 24.dp) }
                    },
                    label = { Text(entry.title(store.words), maxLines = 1, style = style) },
                )
            }
        }
    }
}

private fun RemoteStore.countAt(entry: SidebarEntry): Int? =
    queueCount.takeIf { it > 0 && entry == SidebarEntry.Screen(AppTab.Queue) }

/** The system's bars and the camera's hole, and not the keyboard, which covers the player. */
private val barInsets: WindowInsets
    @Composable get() = WindowInsets.systemBars.union(WindowInsets.displayCutout)

/** The player along the bottom, while there is a machine to play on. */
@Composable
fun PlayerAlong(store: RemoteStore, open: () -> Unit) {
    val now = store.now ?: return
    if (store.reach != RemoteStore.Reach.Here) return
    val words = store.words
    PlayerBar(
        now.nowPlaying(words, store.queue.firstOrNull()),
        (store.position ?: now.position).shown(words),
        now.transport(store.offers, words),
        openLabel = words("native-player-show"),
        open = open,
        act = store::press,
        windowInsets = barInsets.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal),
    )
}

/** The whole player card, over whatever screen is open. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlayerSheet(store: RemoteStore, close: () -> Unit) {
    ModalBottomSheet(
        close,
        sheetState = rememberBottomSheetState(SheetValue.Hidden, setOf(SheetValue.Hidden, SheetValue.Expanded)),
        containerColor = palette.screen,
    ) {
        Box {
            Column {
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = 16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        store.words("tab-now"),
                        Modifier.weight(1f).semantics { heading() },
                        style = MaterialTheme.typography.titleLarge,
                    )
                    RoundButton(store.words("native-close"), R.drawable.icon_close, close)
                }
                NowSheet()
            }
            // The sheet lies over the app's own.
            Notices(store, Modifier.align(Alignment.BottomCenter))
        }
    }
}
