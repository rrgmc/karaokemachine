package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.RowAction
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** What a folder holds and this machine cannot play. Without it, a folder would seem to have lost songs. */
@Composable
fun NotHere(lines: List<String>) {
    if (lines.isEmpty()) return
    Surface(
        Modifier.fillMaxWidth().semantics(mergeDescendants = true) {},
        shape = MaterialTheme.shapes.medium,
        color = palette.surface,
        contentColor = palette.text,
    ) {
        Column(Modifier.padding(12.dp), Arrangement.spacedBy(4.dp)) {
            lines.forEach { Text(it, style = MaterialTheme.typography.bodyMedium) }
        }
    }
}

/** The entry of a song's ⋯ menu that takes it out of the [folder] that lists it. */
fun RemoteStore.removal(song: SongRecord, folder: Long) =
    RowAction(words("song-unfavorite"), R.drawable.icon_close, isDestructive = true) {
        favorites.askToRemove(song, folder)
    }

/** Opens the share of a folder. It is there inside a folder alone, so that no step has to ask which one. */
@Composable
fun ShareButton(share: () -> Unit) {
    val label = LocalStore.current.words("share-link")
    IconButton(share, Modifier.semantics { contentDescription = label }) {
        Mark(R.drawable.icon_share, size = 24.dp, tint = palette.action)
    }
}
