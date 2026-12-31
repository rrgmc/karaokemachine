package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.RoundButton
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.TouchTarget
import com.rrgmc.karaokemachine.remotenative.pieces.largeText
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** A folder that a song can go in. [holds] is whether the song is in it. */
data class Folder(val id: Long, val name: String, val holds: Boolean, val songs: Int)

class FolderPickerLabels(
    val newFolder: String,
    /** What TalkBack says for the box. */
    val newFolderName: String,
    val add: String,
    val more: String,
    val done: String,
    val close: String,
)

/**
 * Which folders a song goes in: each folder with a star, and a box for the [name] of a new one.
 *
 * One tap files the song, and the same tap takes it out again. The list closes after it, unless somebody
 * asked for more folders, which is [isMany]. [problem] is why nothing was filed.
 */
@Composable
fun FolderPicker(
    title: String,
    artist: String?,
    folders: List<Folder>,
    labels: FolderPickerLabels,
    name: String,
    onName: (String) -> Unit,
    toggle: (Folder) -> Unit,
    make: () -> Unit,
    more: () -> Unit,
    close: () -> Unit,
    modifier: Modifier = Modifier,
    isMany: Boolean = false,
    problem: String? = null,
) {
    Column(modifier.fillMaxWidth(), Arrangement.spacedBy(12.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Column(Modifier.weight(1f).semantics(mergeDescendants = true) { heading() }) {
                Text(title, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.titleMedium)
                artist?.let { Text(it, color = palette.textDim, style = MaterialTheme.typography.bodyMedium) }
            }
            RoundButton(labels.close, R.drawable.icon_close, close)
        }
        if (problem != null) {
            Text(
                problem,
                Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                color = palette.alert,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        Column {
            folders.forEach { folder ->
                FolderChoice(folder) { toggle(folder) }
                RowLine()
            }
        }
        val add = @Composable { RemoteButton(labels.add, make) }
        if (largeText) {
            NewFolder(name, onName, labels, make)
            add()
        } else {
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                NewFolder(name, onName, labels, make, Modifier.weight(1f))
                add()
            }
        }
        if (isMany) {
            RemoteButton(labels.done, close, kind = ButtonKind.Main)
        } else {
            RemoteButton(labels.more, more, kind = ButtonKind.Plain)
        }
    }
}

@Composable
private fun FolderChoice(folder: Folder, toggle: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .toggleable(folder.holds, role = Role.Checkbox) { toggle() }
            .heightIn(min = TouchTarget)
            .padding(vertical = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Mark(
            if (folder.holds) R.drawable.icon_star_on else R.drawable.icon_star,
            size = 24.dp,
            tint = if (folder.holds) palette.nowMark else palette.textDim,
        )
        Text(
            folder.name,
            Modifier.weight(1f),
            fontWeight = if (folder.holds) FontWeight.SemiBold else null,
            style = MaterialTheme.typography.bodyLarge,
        )
        Text(folder.songs.toString(), color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
private fun NewFolder(
    name: String,
    onName: (String) -> Unit,
    labels: FolderPickerLabels,
    make: () -> Unit,
    modifier: Modifier = Modifier,
) = OutlinedTextField(
    name,
    onName,
    modifier.fillMaxWidth().semantics { contentDescription = labels.newFolderName },
    placeholder = { Text(labels.newFolder) },
    keyboardOptions = KeyboardOptions(KeyboardCapitalization.Sentences, imeAction = ImeAction.Done),
    keyboardActions = KeyboardActions { make() },
    singleLine = true,
    shape = MaterialTheme.shapes.medium,
)
