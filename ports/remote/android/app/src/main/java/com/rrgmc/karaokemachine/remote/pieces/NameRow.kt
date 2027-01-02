package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

enum class NameKind { Artist, Folder }

/** An artist or a favorites folder: a name, and how many songs it holds, such as `12 songs`. */
@Composable
fun NameRow(
    kind: NameKind,
    name: String,
    count: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val countText = @Composable {
        Text(count, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
    }
    ListItem(
        onClick,
        modifier,
        leadingContent = if (kind == NameKind.Folder) {
            { Mark(R.drawable.icon_folder, size = 24.dp, tint = palette.nowMark) }
        } else {
            null
        },
        supportingContent = if (largeText) countText else null,
        trailingContent = if (largeText) null else countText,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(name, style = MaterialTheme.typography.bodyLarge, fontWeight = FontWeight.SemiBold)
    }
}
