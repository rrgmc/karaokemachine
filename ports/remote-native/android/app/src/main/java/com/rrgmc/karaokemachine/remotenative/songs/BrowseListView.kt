package com.rrgmc.karaokemachine.remotenative.songs

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.app.isWide
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.FolderRow
import com.rrgmc.karaokemachine.remotenative.core.Offers
import com.rrgmc.karaokemachine.remotenative.core.SongAction
import com.rrgmc.karaokemachine.remotenative.favorites.NotHere
import com.rrgmc.karaokemachine.remotenative.favorites.removal
import com.rrgmc.karaokemachine.remotenative.host.addForSinger
import com.rrgmc.karaokemachine.remotenative.pieces.AddFilterMenu
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.ExtraSwitch
import com.rrgmc.karaokemachine.remotenative.pieces.FilterChips
import com.rrgmc.karaokemachine.remotenative.pieces.FilterMenu
import com.rrgmc.karaokemachine.remotenative.pieces.FilterOption
import com.rrgmc.karaokemachine.remotenative.pieces.NameKind
import com.rrgmc.karaokemachine.remotenative.pieces.NameRow
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.PickerLines
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.RowQuestion
import com.rrgmc.karaokemachine.remotenative.pieces.Song
import com.rrgmc.karaokemachine.remotenative.pieces.SongRow
import com.rrgmc.karaokemachine.remotenative.pieces.SongRowLabels
import com.rrgmc.karaokemachine.remotenative.pieces.TouchTarget
import com.rrgmc.karaokemachine.remotenative.sing.add
import com.rrgmc.karaokemachine.remotenative.sing.answerQuestion
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** How far before the end the next page is read, so that nobody meets the end. */
private const val AHEAD = 15

/**
 * The rows of one list, the count above them, and what an empty list says. It scrolls on by itself.
 *
 * **It reads nothing that changes with every row that goes by**, so a scroll composes the new rows alone.
 */
@Composable
fun BrowseListView(
    list: BrowseList,
    openArtist: (String) -> Unit,
    openFolder: (FolderRow) -> Unit,
    modifier: Modifier = Modifier,
    side: Dp = 0.dp,
) {
    val focus = LocalFocusManager.current
    // The keyboard goes away when somebody looks through the rows.
    LaunchedEffect(list) {
        snapshotFlow { list.scroll.isScrollInProgress }.collect { isScrolling -> if (isScrolling) focus.clearFocus() }
    }
    LazyColumn(modifier.fillMaxSize(), list.scroll, PaddingValues(horizontal = side)) {
        item(contentType = "head") {
            Column(
                Modifier.padding(start = 16.dp, end = 16.dp, top = 6.dp, bottom = 4.dp),
                Arrangement.spacedBy(4.dp),
            ) {
                Around(list)
            }
        }
        // By place and not by number: a list that is read again may have moved a song.
        items(list.count, contentType = { "row" }) { row ->
            if (row >= list.count - AHEAD) LaunchedEffect(list.count) { list.more() }
            list.songs.getOrNull(row)?.let { SongLine(it, list.folder) }
            list.artists.getOrNull(row)?.let { artist ->
                NameRow(NameKind.Artist, artist.name, artist.count, { openArtist(artist.name) })
            }
            list.folders.getOrNull(row)?.let { folder ->
                NameRow(NameKind.Folder, folder.name, folder.count, { openFolder(folder) })
            }
            RowLine()
        }
        item(contentType = "end") { End(list) }
    }
}

/** The count, the packages that the machine refused, or why there is nothing. */
@Composable
private fun Around(list: BrowseList) {
    val page = list.page ?: return
    page.packageProblems.forEach { Text(it, color = palette.now, style = MaterialTheme.typography.bodyMedium) }
    NotHere(page.notHere)
    if (list.count > 0) {
        Text(page.summary, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
    } else if (list.failure == null) {
        EmptyState(if (list.mode == BrowseMode.FAVORITES) R.drawable.icon_star else R.drawable.icon_search, page.empty)
    }
}

@Composable
private fun End(list: BrowseList) {
    val failure = list.failure
    if (failure != null) {
        EmptyState(
            R.drawable.icon_alert,
            failure,
            offer = Offer(LocalStore.current.words("native-try-again")) {
                if (list.count > 0) list.more() else list.again()
            },
        )
    } else if (list.page?.more == true) {
        Box(Modifier.fillMaxWidth().heightIn(min = TouchTarget).padding(8.dp), Alignment.Center) {
            CircularProgressIndicator()
        }
    }
}

private val initials = listOf("#") + ('A'..'Z').map(Char::toString)

/**
 * What narrows a list, and the ⋯ that shows the extra buttons of its rows. Each is there only where there is
 * something to choose. On a phone the pickers fill the width, in as many lines as they need.
 */
@Composable
fun ListFilters(list: BrowseList) {
    // None of them narrows the folders, and they are back with the songs.
    if (list.mode == BrowseMode.FAVORITES && list.folder == null) return
    val store = LocalStore.current
    val words = store.words
    PickerLines(
        fills = !isWide,
        switch = {
            if (list.isOfSongs && store.offers.extraSteps) {
                ExtraSwitch(words("row-actions-extra"), store.showsExtras, store::showExtras)
            }
        },
    ) { Pickers(list) }
    FilterChips(
        list.filters.tags,
        words("filter-tag-remove"),
        words("filter-tags-clear"),
        remove = { tag -> list.narrow { it.copy(tags = it.tags - tag) } },
        removeAll = { list.narrow { it.copy(tags = emptyList()) } },
    )
}

/** The language, the first letter and the tags. */
@Composable
private fun Pickers(list: BrowseList) {
    val words = LocalStore.current.words
    val page = list.page ?: return
    if (page.languages.isNotEmpty()) {
        FilterMenu(
            words("filter-language"),
            all = words("filter-language"),
            page.languages.map { FilterOption(it.code, "${it.name} (${it.songs})") },
            list.filters.language,
            choose = { language -> list.narrow { it.copy(language = language) } },
        )
    }
    if (page.offersInitials) {
        FilterMenu(
            words("filter-initial"),
            all = "A–Z",
            initials.map { FilterOption(it, if (it == "#") "0–9" else it) },
            list.filters.initial,
            choose = { initial -> list.narrow { it.copy(initial = initial) } },
        )
    }
    if (page.tagChoices.isNotEmpty()) {
        AddFilterMenu(
            words("filter-tag-add"),
            page.tagChoices.map { FilterOption(it.tag, "${it.tag} (${it.songs})") },
            add = { tag -> list.narrow { it.copy(tags = it.tags + tag) } },
        )
    }
}

/** Whether this phone may do one of the steps that [extras] offers. */
private val Offers.extraSteps get() = interrupt || addWithoutASinger || runTheNight

/** One song of a list, with what this phone may do with it. [folder] is the one that lists it. */
@Composable
private fun SongLine(song: SongRecord, folder: Long?) {
    val store = LocalStore.current
    val words = store.words
    val links = LocalUriHandler.current
    SongRow(
        Song(song.title, song.artist, "#${song.number}", song.duration, isFavorite = song.starred),
        SongRowLabels(
            words("song-queue"), words("song-favorite"), words("song-favorited"), words("youtube-link"),
        ),
        badge = store.badges[song.number],
        question = store.questions[song.number]?.let { question ->
            RowQuestion(question, words("ask-again-anyway"), words("ask-again-no")) { isSure ->
                store.answerQuestion(song.number, isSure)
            }
        },
        queue = if (store.offers.askForSongs) store.adder(song, SongAction.ASK) else null,
        star = { store.favorites.file(song) },
        link = song.youtubeUrl?.let { link -> { links.openUri(link) } },
        extras = if (store.showsExtras) store.extras(song) else emptyList(),
        // With the ⋯ off as well: a folder is this phone's own list, and nobody's turn depends on it.
        removal = folder?.let { store.removal(song, it) },
    )
}

private fun RemoteStore.adder(song: SongRecord, action: SongAction): () -> Unit =
    { scope.launch { add(song.number, action) } }

/** The steps past the line or past this phone's own singer, by what this phone may do. */
private fun RemoteStore.extras(song: SongRecord): List<RowAction> {
    // The machine is asked by each of these.
    val away = if (reach == RemoteStore.Reach.Lost) words("banner-unreachable") else null
    fun step(title: String, icon: Int, action: SongAction) =
        RowAction(title, icon, unavailable = away, perform = adder(song, action))
    return buildList {
        if (offers.runTheNight) {
            add(
                RowAction(words("song-for-singer"), R.drawable.icon_person, unavailable = away) {
                    addForSinger(song)
                },
            )
        }
        if (offers.addWithoutASinger) add(step(words("song-plain"), R.drawable.icon_plus_ring, SongAction.PLAIN))
        if (offers.interrupt) {
            add(step(words("song-play-next"), R.drawable.icon_up, SongAction.NEXT))
            add(step(words("song-play-now"), R.drawable.icon_play, SongAction.NOW))
        }
    }
}
