package com.rrgmc.karaokemachine.remotenative.songs

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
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
import com.rrgmc.karaokemachine.remotenative.pieces.FixedTop
import com.rrgmc.karaokemachine.remotenative.pieces.SearchField
import com.rrgmc.karaokemachine.remotenative.pieces.SegmentSwitch
import com.rrgmc.karaokemachine.remotenative.pieces.TopTheme
import com.rrgmc.karaokemachine.remotenative.pieces.topColors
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
            // The sidebar has an entry for each of the three.
            ListPage(model, model.list) { if (!hasSidebar) ModeSwitch(model.list) }
        },
    ) { opened ->
        ShareStack(model.share, model::shareBack, model::closeShare) {
            ListPage(model, opened, model::close)
        }
    }
}

/**
 * One list, under everything that chooses what it shows. That part stays while the rows scroll: finding a song
 * is what the tab is for.
 */
@Composable
private fun ListPage(
    model: SongsModel,
    list: BrowseList,
    back: (() -> Unit)? = null,
    header: @Composable () -> Unit = {},
) {
    val sides = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal)
    TopTheme(list.mode == BrowseMode.FAVORITES) {
        val colors = topColors
        Column(Modifier.background(palette.screen)) {
            Spacer(
                Modifier
                    .fillMaxWidth()
                    .background(colors.ground)
                    .windowInsetsTopHeight(WindowInsets.safeDrawing.only(WindowInsetsSides.Top)),
            )
            FixedTop(
                list.top,
                {
                    Column(Modifier.background(colors.ground)) {
                        if (back != null) OpenedBar(model, list, back)
                        Box(Modifier.windowInsetsPadding(sides)) {
                            ListWidth { side -> ListTop(list, side, header) }
                        }
                        if (list.mode == BrowseMode.FAVORITES) {
                            HorizontalDivider(thickness = 2.dp, color = palette.nowFill)
                        }
                    }
                },
                Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom)),
            ) {
                Box(Modifier.windowInsetsPadding(sides)) {
                    ListWidth { side -> BrowseListView(list, model::openArtist, model::openFolder, side = side) }
                }
            }
        }
    }
}

/** The name of the artist or the folder that is open, and the way back. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun OpenedBar(model: SongsModel, list: BrowseList, back: () -> Unit) = TopAppBar(
    {
        Text(
            list.artist ?: list.page?.folderName.orEmpty(),
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.titleMedium,
        )
    },
    navigationIcon = { BackButton(back) },
    actions = { if (list.page?.folderName != null) ShareButton(model::openShare) },
    expandedHeight = 52.dp,
    windowInsets = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal),
    colors = TopAppBarDefaults.topAppBarColors(containerColor = Color.Transparent),
)

/** The [header], the search box, the pickers, and whom the `+` asks for. */
@Composable
private fun ListTop(list: BrowseList, side: Dp, header: @Composable () -> Unit) = Column(
    Modifier.padding(start = side + 16.dp, end = side + 16.dp, top = 8.dp, bottom = 10.dp),
    Arrangement.spacedBy(8.dp),
) {
    val words = LocalStore.current.words
    header()
    SearchField(
        list.filters.text,
        when {
            list.isOfSongs -> words("search-placeholder-songs")
            list.mode == BrowseMode.ARTISTS -> words("search-placeholder-artists")
            else -> words("search-placeholder-favorites")
        },
        words("search-clear"),
        { text -> list.narrow { it.copy(text = text) } },
    )
    ListFilters(list)
    Chooser()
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
    SegmentSwitch(
        BrowseMode.entries.map { it to it.title(words) }, list.mode, list::show, starred = BrowseMode.FAVORITES,
    )
}
