package com.rrgmc.karaokemachine.remotenative.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.add
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarDefaults
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationItemIconPosition
import androidx.compose.material3.Scaffold
import androidx.compose.material3.ShortNavigationBar
import androidx.compose.material3.ShortNavigationBarItem
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.favorites.FavoritesHost
import com.rrgmc.karaokemachine.remotenative.machine.FirstStartScreen
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.Notice
import com.rrgmc.karaokemachine.remotenative.pieces.NoticeHost
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.largeText
import com.rrgmc.karaokemachine.remotenative.pieces.show
import com.rrgmc.karaokemachine.remotenative.screens.HostScreen
import com.rrgmc.karaokemachine.remotenative.screens.NowScreen
import com.rrgmc.karaokemachine.remotenative.screens.QueueScreen
import com.rrgmc.karaokemachine.remotenative.screens.SetupScreen
import com.rrgmc.karaokemachine.remotenative.songs.SongsScreen
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The store, for every screen under [RootView]. */
val LocalStore = staticCompositionLocalOf<RemoteStore> { error("no store") }

/** Opens this app's page in the system's settings. */
val LocalOpenSettings = staticCompositionLocalOf<() -> Unit> { {} }

/**
 * The whole app: the first start until this device holds a song list, and the tabs from then on.
 * [retry] opens the session again, after it could not be opened.
 */
@Composable
fun RootView(store: RemoteStore, openSettings: () -> Unit = {}, retry: () -> Unit = {}) {
    CompositionLocalProvider(LocalStore provides store, LocalOpenSettings provides openSettings) {
        FavoritesHost(store)
        val isOpen = store.phase == RemoteStore.Phase.Open
        val hasTabs = isOpen && store.hasSongs
        val hasSidebar = hasTabs && hasRoomForSidebar
        var showsPlayer by rememberSaveable { mutableStateOf(false) }
        // Without the sidebar the player is a tab.
        val isPlayerOpen = hasSidebar && showsPlayer
        // The same card would stand over itself.
        LaunchedEffect(store.tab) { if (store.tab == AppTab.Now) showsPlayer = false }
        Scaffold(
            Modifier.fillMaxSize(),
            bottomBar = {
                if (hasSidebar) PlayerAlong(store) { showsPlayer = true } else if (hasTabs) TabBar(store)
            },
            // Each screen draws up to the edges, and keeps its own words away from them.
            contentWindowInsets = WindowInsets(),
        ) { inside ->
            Row(Modifier.fillMaxSize().padding(inside).consumeWindowInsets(inside)) {
                if (hasSidebar) Sidebar(store)
                // The sidebar is between the screens and that edge.
                val edge = WindowInsets.safeDrawing.only(WindowInsetsSides.Start)
                val taken = if (hasSidebar) edge else WindowInsets()
                Box(Modifier.weight(1f).fillMaxHeight().consumeWindowInsets(taken)) {
                    Content(store, hasTabs, hasSidebar, retry)
                    if (!isPlayerOpen) {
                        // With the sidebar the player's bar says it, and the first start says it on the screen.
                        Notices(store, Modifier.align(Alignment.BottomCenter), saysAway = hasTabs && !hasSidebar)
                    }
                }
            }
        }
        if (isPlayerOpen) PlayerSheet(store) { showsPlayer = false }
    }
}

/**
 * What is beside the sidebar and above the bar. It stands at one place in both layouts, so a tablet that is
 * turned keeps what is on its screen.
 */
@Composable
private fun BoxScope.Content(store: RemoteStore, hasTabs: Boolean, hasSidebar: Boolean, retry: () -> Unit) {
    when (val phase = store.phase) {
        // Opening takes no time worth a word.
        RemoteStore.Phase.Opening -> {}
        is RemoteStore.Phase.Failed -> EmptyState(
            R.drawable.icon_alert,
            phase.sentence,
            Modifier
                .align(Alignment.Center)
                .windowInsetsPadding(WindowInsets.safeDrawing)
                .verticalScroll(rememberScrollState()),
            offer = Offer(store.words("native-try-again"), retry),
        )
        RemoteStore.Phase.Open -> if (hasTabs) {
            CompositionLocalProvider(LocalHasSidebar provides hasSidebar) { TabScreen(store) }
        } else {
            FirstStartScreen()
        }
    }
}

/**
 * The snackbar, above the navigation bar and above the keyboard: a refusal must be seen in a search.
 * [saysAway] is whether it also says, once, that the machine went away.
 */
@Composable
internal fun Notices(store: RemoteStore, modifier: Modifier, saysAway: Boolean = false) {
    val notices = remember { SnackbarHostState() }
    val count = store.noticeCount
    LaunchedEffect(count) {
        store.notice?.let { notices.show(it) }
        store.noticeShown(count)
    }
    val isAway = saysAway && store.awayReason != null
    // Saved, or each rotation would say it again.
    var wasSaid by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(isAway) {
        // The other screens have nothing else to show, and say it themselves.
        val isNews = isAway && !wasSaid && (store.tab == AppTab.Songs || store.tab == AppTab.Setup)
        wasSaid = isAway
        if (!isNews) return@LaunchedEffect
        // It goes early when the machine is back, because this effect ends then.
        val answer = notices.showSnackbar(Notice(store.lostReason, Notice.Level.Alert, store.words("native-try-again")))
        if (answer == SnackbarResult.ActionPerformed) store.tryAgain()
    }
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal)
    NoticeHost(notices, modifier.windowInsetsPadding(edges))
}

/** The tabs of a phone. On its side they are lower, with the names beside the icons. */
@Composable
private fun TabBar(store: RemoteStore) {
    val press = { tab: AppTab ->
        if (tab == store.tab && tab == AppTab.Songs) store.songs.home() else store.show(tab)
    }
    val icon = @Composable { tab: AppTab ->
        val count = store.queueCount
        BadgedBox({
            if (tab == AppTab.Queue && count > 0) Count(count)
            // The screen behind this tab says why, and can try again.
            if (tab == AppTab.Now && store.awayReason != null) {
                Badge(containerColor = palette.alert, contentColor = palette.onAlert) { Text("!") }
            }
        }) { Mark(tab.icon, size = 24.dp) }
    }
    val isLow = LocalWindowInfo.current.containerDpSize.height < 480.dp
    if (isLow && !largeText) {
        ShortNavigationBar {
            store.tabs.forEach { tab ->
                ShortNavigationBarItem(
                    selected = tab == store.tab,
                    onClick = { press(tab) },
                    icon = { icon(tab) },
                    label = { Text(tab.title(store.words)) },
                    iconPosition = NavigationItemIconPosition.Start,
                )
            }
        }
    } else {
        val tabs = store.tabs
        val width = LocalWindowInfo.current.containerDpSize.width
        // Material keeps eight between the tabs, and a name touches neither the next one nor the edge.
        val room = (width - 12.dp - 8.dp * (tabs.size - 1)) / tabs.size - 10.dp
        val style = nameStyle(tabs.map { it.title(store.words) }, room)
        // The names of the first and the last tab stand at the edges of the screen.
        NavigationBar(windowInsets = NavigationBarDefaults.windowInsets.add(WindowInsets(left = 6.dp, right = 6.dp))) {
            tabs.forEach { tab ->
                NavigationBarItem(
                    selected = tab == store.tab,
                    onClick = { press(tab) },
                    icon = { icon(tab) },
                    label = { Text(tab.title(store.words), maxLines = 1, style = style) },
                )
            }
        }
    }
}

/**
 * The style of names under icons, small enough that the longest of them has one line in [room]. They all
 * have one size. A long name would break inside the word, because five tabs leave it less than its width.
 */
@Composable
internal fun nameStyle(names: List<String>, room: Dp): TextStyle {
    // Without the space that the style adds between letters, a long name keeps more of its size.
    val style = MaterialTheme.typography.labelMedium.copy(letterSpacing = 0.sp)
    val measurer = rememberTextMeasurer()
    val longest = names.maxOf { measurer.measure(it, style, maxLines = 1).size.width }
    val share = with(LocalDensity.current) { room.toPx() / longest }.coerceAtMost(1f)
    return style.copy(fontSize = style.fontSize * share)
}

/** How many songs are in the queue. In the app's color: red would say that something is wrong. */
@Composable
internal fun Count(songs: Int) = Badge(containerColor = palette.action, contentColor = palette.onAction) {
    Text(songs.toString())
}

@Composable
private fun TabScreen(store: RemoteStore) {
    val tab = store.tab
    // As in every Android app with such a bar: back leads to the first tab, and from there out.
    BackHandler(tab != AppTab.Songs) { store.show(AppTab.Songs) }
    // Each tab is where it was left.
    val places = rememberSaveableStateHolder()
    places.SaveableStateProvider(tab) {
        when (tab) {
            AppTab.Songs -> SongsScreen()
            AppTab.Now -> NowScreen()
            AppTab.Queue -> QueueScreen()
            AppTab.Host -> HostScreen()
            AppTab.Setup -> SetupScreen()
        }
    }
}
