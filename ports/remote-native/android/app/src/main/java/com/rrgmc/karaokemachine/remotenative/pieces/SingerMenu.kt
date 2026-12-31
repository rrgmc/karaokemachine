package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** The choice between the singers of one phone. [label] is such as *Singing now*. */
@Composable
fun SingerMenu(
    label: String,
    singers: List<Singer>,
    current: Int,
    choose: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    var isOpen by remember { mutableStateOf(false) }
    val shown = singers.getOrNull(current) ?: Singer("–", null)
    FlowRow(
        modifier,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            label,
            Modifier.clearAndSetSemantics {},
            color = palette.textDim,
            style = MaterialTheme.typography.bodyMedium,
        )
        Box {
            Button(
                onClick = { isOpen = true },
                Modifier.semantics {
                    contentDescription = label
                    stateDescription = shown.name
                    role = Role.DropdownList
                },
                colors = ButtonKind.Plain.colors(),
            ) {
                Text(name(shown))
                Mark(R.drawable.icon_folded, Modifier.padding(start = 6.dp), size = 14.dp)
            }
            DropdownMenu(isOpen, onDismissRequest = { isOpen = false }) {
                singers.forEachIndexed { index, singer ->
                    DropdownMenuItem(
                        text = { Text(name(singer)) },
                        onClick = {
                            isOpen = false
                            choose(index)
                        },
                        modifier = Modifier.semantics { selected = index == current },
                        trailingIcon = if (index == current) {
                            { Mark(R.drawable.icon_check, tint = palette.action) }
                        } else {
                            null
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun name(singer: Singer) = buildAnnotatedString { append(singer, palette) }
