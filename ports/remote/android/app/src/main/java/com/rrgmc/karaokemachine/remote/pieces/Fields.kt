package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.theme.palette

/**
 * A box to type in: filled, with round corners, and with an edge while somebody types in it. [label] stands
 * over it and [hint] under it, and TalkBack says them as one. One that is not a [singleLine] has the height of [modifier].
 */
@Composable
fun RemoteField(
    text: String,
    onChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    placeholder: String = "",
    hint: String? = null,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    singleLine: Boolean = true,
    visualTransformation: VisualTransformation = VisualTransformation.None,
    style: TextStyle = MaterialTheme.typography.bodyLarge,
    start: (@Composable () -> Unit)? = null,
    end: (@Composable () -> Unit)? = null,
) {
    val interactions = remember { MutableInteractionSource() }
    val isTyping by interactions.collectIsFocusedAsState()
    val colors = topColors
    BasicTextField(
        text,
        onChange,
        modifier,
        textStyle = style.copy(color = palette.text),
        keyboardOptions = keyboardOptions,
        keyboardActions = keyboardActions,
        singleLine = singleLine,
        visualTransformation = visualTransformation,
        interactionSource = interactions,
        cursorBrush = SolidColor(palette.action),
    ) { typed ->
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            if (label != null) {
                Text(label, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
            }
            Row(
                (if (singleLine) Modifier else Modifier.weight(1f))
                    .fillMaxWidth()
                    .heightIn(min = 46.dp)
                    .background(if (isTyping) palette.screen else colors.field, FieldShape)
                    .then(if (isTyping) Modifier.border(2.dp, colors.edge, FieldShape) else Modifier)
                    .padding(start = 12.dp, end = if (end == null) 12.dp else 6.dp),
                Arrangement.spacedBy(10.dp),
                if (singleLine) Alignment.CenterVertically else Alignment.Top,
            ) {
                start?.invoke()
                Box(Modifier.weight(1f).padding(vertical = 8.dp)) {
                    if (text.isEmpty()) {
                        Text(
                            placeholder,
                            color = palette.textDim,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            style = style,
                        )
                    }
                    typed()
                }
                end?.invoke()
            }
            if (hint != null) Text(hint, color = palette.textDim, style = MaterialTheme.typography.bodySmall)
        }
    }
}

/**
 * The search box over a list. The list under it is the result, so it opens no page of its own. [clear] is
 * what TalkBack says for the button that empties it.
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
    RemoteField(
        text,
        onChange,
        modifier.fillMaxWidth().semantics { contentDescription = prompt },
        placeholder = prompt,
        keyboardOptions = KeyboardOptions(
            KeyboardCapitalization.None,
            autoCorrectEnabled = false,
            imeAction = ImeAction.Search,
        ),
        keyboardActions = KeyboardActions { focus.clearFocus() },
        start = { Mark(R.drawable.icon_search, tint = palette.textDim) },
        end = if (text.isEmpty()) null else ({ RowButton(clear, R.drawable.icon_close, { onChange("") }) }),
    )
}
