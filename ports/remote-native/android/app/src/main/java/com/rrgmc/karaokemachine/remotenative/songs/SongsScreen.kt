package com.rrgmc.karaokemachine.remotenative.songs

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.BackButton
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.StepStack
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.favorites.ShareButton
import com.rrgmc.karaokemachine.remotenative.favorites.ShareStack
import com.rrgmc.karaokemachine.remotenative.pieces.SearchField
import com.rrgmc.karaokemachine.remotenative.sing.SingerChooser
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The songs, the artists or the folders, and the songs of one artist or folder over them. */
@Composable
fun SongsScreen() {
    val store = LocalStore.current
    val model = store.songs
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
                ModeSwitch(model.list)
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
        Column((if (back == null) Modifier.windowInsetsPadding(top) else Modifier).windowInsetsPadding(edges)) {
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
                Modifier.padding(16.dp, 8.dp),
            )
            BrowseListView(list, model::openArtist, model::openFolder, header = header)
        }
    }
}

/** Whom the `+` asks for, on a phone that may ask. */
@Composable
private fun Chooser() {
    if (LocalStore.current.offers.askForSongs) SingerChooser()
}

/** Songs, artists or favorites. */
@Composable
private fun ModeSwitch(list: BrowseList) {
    val words = LocalStore.current.words
    val modes = listOf(
        BrowseMode.SONGS to words("mode-songs"),
        BrowseMode.ARTISTS to words("mode-artists"),
        BrowseMode.FAVORITES to words("mode-favorites"),
    )
    BoxWithConstraints {
        val style = MaterialTheme.typography.labelLarge
        val measurer = rememberTextMeasurer()
        val widest = modes.maxOf { (_, title) -> measurer.measure(title, style, softWrap = false).size.width }
        val size = with(LocalDensity.current) {
            // Beside the button's edges and its tick. At the largest text a word would break in the middle.
            val room = (maxWidth / modes.size - 50.dp).toPx()
            (style.fontSize.toPx() * (room / widest).coerceAtMost(1f)).toSp()
        }
        SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
            modes.forEachIndexed { index, (mode, title) ->
                SegmentedButton(
                    selected = list.mode == mode,
                    onClick = { list.show(mode) },
                    shape = SegmentedButtonDefaults.itemShape(index, modes.size),
                    label = { Text(title, fontSize = size, softWrap = false) },
                )
            }
        }
    }
}
