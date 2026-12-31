package com.rrgmc.karaokemachine.remotenative.songs

import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.SeekableTransitionState
import androidx.compose.animation.core.rememberTransition
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.IconButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.SearchField
import com.rrgmc.karaokemachine.remotenative.sing.SingerChooser
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.coroutines.cancellation.CancellationException

/** The songs or the artists, and the songs of one artist over them. */
@Composable
fun SongsScreen() {
    val store = LocalStore.current
    val model = store.songs
    LaunchedEffect(model) {
        model.start()
        model.followPlace()
    }
    LaunchedEffect(store.songsVersion) { model.songsChanged() }

    val shown = remember(model) { SeekableTransitionState(model.artist) }
    LaunchedEffect(model.artist) { shown.animateTo(model.artist) }
    // The finger that swipes back pulls the artist's page aside, and the list is there under it.
    PredictiveBackHandler(model.artist != null) { swipe ->
        try {
            swipe.collect { shown.seekTo(it.progress, targetState = null) }
            model.close()
        } catch (letGo: CancellationException) {
            shown.animateTo(model.artist)
            throw letGo
        }
    }
    rememberTransition(shown, "songs").AnimatedContent(
        Modifier.fillMaxSize(),
        // The artist's page lies on the list, which stays where it is.
        transitionSpec = {
            if (targetState != null) {
                (slideInHorizontally { it } togetherWith ExitTransition.KeepUntilTransitionsFinished)
                    .apply { targetContentZIndex = 1f }
            } else {
                EnterTransition.None togetherWith slideOutHorizontally { it }
            }
        },
    ) { artist ->
        if (artist == null) {
            ListPage(model.list, model::open) {
                ModeSwitch(model.list)
                Chooser()
            }
        } else {
            ListPage(artist, model::open, model::close) { Chooser() }
        }
    }
}

/** The search box stays at the top: finding a song is what the tab is for. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ListPage(
    list: BrowseList,
    openArtist: (String) -> Unit,
    back: (() -> Unit)? = null,
    header: @Composable () -> Unit = {},
) {
    val words = LocalStore.current.words
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom)
    val top = WindowInsets.safeDrawing.only(WindowInsetsSides.Top)
    Column(Modifier.background(palette.screen)) {
        if (back != null) {
            TopAppBar(
                { Text(list.artist.orEmpty()) },
                navigationIcon = {
                    IconButton(back, Modifier.semantics { contentDescription = words("step-back") }) {
                        Mark(R.drawable.icon_left, size = 24.dp)
                    }
                },
            )
        }
        Column((if (back == null) Modifier.windowInsetsPadding(top) else Modifier).windowInsetsPadding(edges)) {
            SearchField(
                list.filters.text,
                if (list.mode == BrowseMode.ARTISTS && list.artist == null) {
                    words("search-placeholder-artists")
                } else {
                    words("search-placeholder-songs")
                },
                words("search-clear"),
                { text -> list.narrow { it.copy(text = text) } },
                Modifier.padding(16.dp, 8.dp),
            )
            BrowseListView(list, openArtist, header = header)
        }
    }
}

/** Whom the `+` asks for, on a phone that may ask. */
@Composable
private fun Chooser() {
    if (LocalStore.current.offers.askForSongs) SingerChooser()
}

/** Songs or artists. Milestone 8 adds the favorites here. */
@Composable
private fun ModeSwitch(list: BrowseList) {
    val words = LocalStore.current.words
    val modes = listOf(BrowseMode.SONGS to words("mode-songs"), BrowseMode.ARTISTS to words("mode-artists"))
    SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
        modes.forEachIndexed { index, (mode, title) ->
            SegmentedButton(
                selected = list.mode == mode,
                onClick = { list.show(mode) },
                shape = SegmentedButtonDefaults.itemShape(index, modes.size),
                label = { Text(title) },
            )
        }
    }
}
