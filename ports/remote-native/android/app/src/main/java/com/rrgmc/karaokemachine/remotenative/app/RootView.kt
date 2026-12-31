package com.rrgmc.karaokemachine.remotenative.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.favorites.FavoritesHost
import com.rrgmc.karaokemachine.remotenative.machine.FirstStartScreen
import com.rrgmc.karaokemachine.remotenative.pieces.ConnectionBanner
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.NoticeHost
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.show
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
        // The first start says it on the screen itself.
        ConnectionBanner(if (hasTabs) store.strip else null, Modifier.fillMaxSize()) {
            Scaffold(
                bottomBar = { if (hasTabs) TabBar(store) },
                // Each screen draws up to the edges, and keeps its own words away from them.
                contentWindowInsets = WindowInsets(),
            ) { inside ->
                Box(Modifier.fillMaxSize().padding(inside).consumeWindowInsets(inside)) {
                    when (val phase = store.phase) {
                        // Opening takes no time worth a word.
                        RemoteStore.Phase.Opening -> {}
                        is RemoteStore.Phase.Failed -> EmptyState(
                            R.drawable.icon_close,
                            phase.sentence,
                            Modifier
                                .align(Alignment.Center)
                                .windowInsetsPadding(WindowInsets.safeDrawing)
                                .verticalScroll(rememberScrollState()),
                            offer = Offer(store.words("native-try-again"), retry),
                        )
                        RemoteStore.Phase.Open -> if (hasTabs) TabScreen(store) else FirstStartScreen()
                    }
                    Notices(store, Modifier.align(Alignment.BottomCenter))
                }
            }
        }
    }
}

/** The snackbar, above the navigation bar and above the keyboard: a refusal must be seen in a search. */
@Composable
private fun Notices(store: RemoteStore, modifier: Modifier) {
    val notices = remember { SnackbarHostState() }
    val count = store.noticeCount
    LaunchedEffect(count) {
        store.notice?.let { notices.show(it) }
        store.noticeShown(count)
    }
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal)
    NoticeHost(notices, modifier.windowInsetsPadding(edges))
}

@Composable
private fun TabBar(store: RemoteStore) {
    val count = if (store.reach == RemoteStore.Reach.Here) store.queue.size else 0
    NavigationBar {
        store.tabs.forEach { tab ->
            NavigationBarItem(
                selected = tab == store.tab,
                onClick = { if (tab == store.tab && tab == AppTab.Songs) store.songs.home() else store.show(tab) },
                icon = {
                    BadgedBox({ if (tab == AppTab.Queue && count > 0) Count(count) }) {
                        Mark(tab.icon, size = 24.dp)
                    }
                },
                label = { Text(tab.title(store.words), textAlign = TextAlign.Center) },
            )
        }
    }
}

/** How many songs are in the queue. In the app's color: red would say that something is wrong. */
@Composable
private fun Count(songs: Int) = Badge(containerColor = palette.action, contentColor = palette.onAction) {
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
            AppTab.Host -> NotReadyScreen(tab)
            AppTab.Setup -> SetupScreen()
        }
    }
}
