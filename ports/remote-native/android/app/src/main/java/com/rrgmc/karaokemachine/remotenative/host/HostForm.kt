package com.rrgmc.karaokemachine.remotenative.host

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.HostSinger
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.RoundButton
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.Song
import com.rrgmc.karaokemachine.remotenative.pieces.SongRow
import com.rrgmc.karaokemachine.remotenative.pieces.SongRowLabels
import kotlinx.coroutines.launch

/** Adds a song for somebody: a name, a song, and the + of a song that was found. */
fun LazyListScope.hostForm(store: RemoteStore, singers: List<HostSinger>) {
    val model = store.hosting
    item("form") { HostBoxes(model, singers) }
    val found = model.found ?: return
    if (found.isEmpty()) {
        item("no-songs") { HostNothing(store.words("host-no-songs")) }
    } else {
        items(found, { "found-${it.number}" }) { song ->
            val words = store.words
            SongRow(
                Song(song.title, song.artist, "#${song.number}", song.duration),
                SongRowLabels(words("host-add"), favorite = "", favorited = "", more = ""),
                queue = { store.scope.launch { model.add(song.number) } },
            )
            RowLine()
        }
    }
}

@Composable
private fun HostBoxes(model: HostModel, singers: List<HostSinger>) {
    val words = LocalStore.current.words
    val focus = LocalFocusManager.current
    val name = remember { FocusRequester() }
    val song = remember { FocusRequester() }
    LaunchedEffect(model.next) {
        when (model.next ?: return@LaunchedEffect) {
            HostModel.Box.Name -> name.requestFocus()
            HostModel.Box.Song -> song.requestFocus()
        }
        model.next = null
    }
    Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp), Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedTextField(
                model.name,
                { model.name = it },
                Modifier.weight(1f).focusRequester(name),
                label = { Text(words("host-singer")) },
                placeholder = { Text(words("host-singer-placeholder")) },
                keyboardOptions = KeyboardOptions(
                    KeyboardCapitalization.Words, autoCorrectEnabled = false, imeAction = ImeAction.Next,
                ),
                keyboardActions = KeyboardActions { song.requestFocus() },
                singleLine = true,
                shape = MaterialTheme.shapes.medium,
            )
            Names(singers.filter { it.named }, model::pick)
        }
        OutlinedTextField(
            model.text,
            model::type,
            Modifier.fillMaxWidth().focusRequester(song),
            label = { Text(words("host-song")) },
            placeholder = { Text(words("host-song-placeholder")) },
            keyboardOptions = KeyboardOptions(
                KeyboardCapitalization.None, autoCorrectEnabled = false, imeAction = ImeAction.Search,
            ),
            keyboardActions = KeyboardActions { focus.clearFocus() },
            singleLine = true,
            shape = MaterialTheme.shapes.medium,
        )
    }
}

/** The evening's singers, so that a name is typed once. */
@Composable
private fun Names(singers: List<HostSinger>, pick: (String) -> Unit) {
    if (singers.isEmpty()) return
    var isOpen by remember { mutableStateOf(false) }
    // Beside the box, whose label stands over its edge.
    Box(Modifier.padding(top = 8.dp)) {
        RoundButton(
            LocalStore.current.words("host-singers"),
            R.drawable.icon_person,
            { isOpen = true },
            kind = ButtonKind.Soft,
        )
        DropdownMenu(isOpen, onDismissRequest = { isOpen = false }) {
            singers.forEach { singer ->
                DropdownMenuItem(
                    text = { Text(singer.label) },
                    onClick = {
                        isOpen = false
                        pick(singer.label)
                    },
                )
            }
        }
    }
}
