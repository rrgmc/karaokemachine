package com.rrgmc.karaokemachine.remotenative.songs

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.BackButton
import com.rrgmc.karaokemachine.remotenative.app.ListWidth
import com.rrgmc.karaokemachine.remotenative.app.LocalHasSidebar
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.StepStack
import com.rrgmc.karaokemachine.remotenative.app.Wording
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.favorites.ShareButton
import com.rrgmc.karaokemachine.remotenative.favorites.ShareStack
import com.rrgmc.karaokemachine.remotenative.pieces.SearchField
import com.rrgmc.karaokemachine.remotenative.pieces.SegmentSwitch
import com.rrgmc.karaokemachine.remotenative.sing.SingerChooser
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The songs, the artists or the folders, and the songs of one artist or folder over them. */
@Composable
fun SongsScreen() {
    val store = LocalStore.current
    val model = store.songs
    val hasSidebar = LocalHasSidebar.current
    LaunchedEffect(model) {
        model.start()
        model.followPlace()
    }
    LaunchedEffect(store.songsVersion) { model.songsChanged() }
    LaunchedEffect(model.opened?.isGone) { if (model.opened?.isGone == true) model.close() }

    StepStack(
        listOfNotNull(model.opened),
        model::close,
        base = {
            ListPage(model, model.list) {
                // The sidebar has an entry for each of the three.
                if (!hasSidebar) ModeSwitch(model.list)
                Chooser()
            }
        },
    ) { opened ->
        ShareStack(model.share, model::shareBack, model::closeShare) {
            ListPage(model, opened, model::close) { Chooser() }
        }
    }
}

/** The search box stays at the top: finding a song is what the tab is for. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ListPage(
    model: SongsModel,
    list: BrowseList,
    back: (() -> Unit)? = null,
    header: @Composable () -> Unit = {},
) {
    val words = LocalStore.current.words
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom)
    val top = WindowInsets.safeDrawing.only(WindowInsetsSides.Top)
    Column(Modifier.background(palette.screen)) {
        if (back != null) {
            TopAppBar(
                { Text(list.artist ?: list.page?.folderName.orEmpty()) },
                navigationIcon = { BackButton(back) },
                actions = { if (list.page?.folderName != null) ShareButton(model::openShare) },
            )
        }
        Box((if (back == null) Modifier.windowInsetsPadding(top) else Modifier).windowInsetsPadding(edges)) {
            ListWidth { side ->
                Column {
                    SearchField(
                        list.filters.text,
                        when {
                            list.artist != null || list.folder != null -> words("search-placeholder-songs")
                            list.mode == BrowseMode.ARTISTS -> words("search-placeholder-artists")
                            list.mode == BrowseMode.FAVORITES -> words("search-placeholder-favorites")
                            else -> words("search-placeholder-songs")
                        },
                        words("search-clear"),
                        { text -> list.narrow { it.copy(text = text) } },
                        Modifier.padding(side + 16.dp, 8.dp),
                    )
                    BrowseListView(list, model::openArtist, model::openFolder, side = side, header = header)
                }
            }
        }
    }
}

/** Whom the `+` asks for, on a phone that may ask. */
@Composable
private fun Chooser() {
    if (LocalStore.current.offers.askForSongs) SingerChooser()
}

fun BrowseMode.title(words: Wording): String = when (this) {
    BrowseMode.SONGS -> words("mode-songs")
    BrowseMode.ARTISTS -> words("mode-artists")
    BrowseMode.FAVORITES -> words("mode-favorites")
}

/** Songs, artists or favorites. */
@Composable
private fun ModeSwitch(list: BrowseList) {
    val words = LocalStore.current.words
    SegmentSwitch(BrowseMode.entries.map { it to it.title(words) }, list.mode, list::show)
}
