package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

/**
 * The search box over a list, in the shape of Material's search bar. That one opens a page of its own
 * for the results, and here the list under the box is the result.
 *
 * [clear] is what TalkBack says for the button that empties it.
 */
@Composable
fun SearchField(
    text: String,
    prompt: String,
    clear: String,
    onChange: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val focus = LocalFocusManager.current
    TextField(
        text,
        onChange,
        modifier.fillMaxWidth().semantics { contentDescription = prompt },
        placeholder = { Text(prompt, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        leadingIcon = { Mark(R.drawable.icon_search, tint = palette.textDim) },
        trailingIcon = if (text.isEmpty()) {
            null
        } else {
            {
                IconButton({ onChange("") }, Modifier.semantics { contentDescription = clear }) {
                    Mark(R.drawable.icon_close, size = 16.dp, tint = palette.textDim)
                }
            }
        },
        keyboardOptions = KeyboardOptions(
            KeyboardCapitalization.None,
            autoCorrectEnabled = false,
            imeAction = ImeAction.Search,
        ),
        keyboardActions = KeyboardActions { focus.clearFocus() },
        singleLine = true,
        shape = CircleShape,
        colors = TextFieldDefaults.colors(
            focusedContainerColor = palette.surface,
            unfocusedContainerColor = palette.surface,
            focusedIndicatorColor = Color.Transparent,
            unfocusedIndicatorColor = Color.Transparent,
        ),
    )
}
