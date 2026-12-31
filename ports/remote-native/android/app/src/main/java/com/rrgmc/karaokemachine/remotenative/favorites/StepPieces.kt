package com.rrgmc.karaokemachine.remotenative.favorites

import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.largeText
import com.rrgmc.karaokemachine.remotenative.pieces.withText
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** One of the few things that a step offers, as wide as the screen. */
@Composable
fun BigChoice(
    @DrawableRes icon: Int,
    name: String,
    detail: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        onClick,
        modifier.fillMaxWidth().semantics { role = Role.Button },
        shape = MaterialTheme.shapes.large,
        color = palette.surface,
        contentColor = palette.text,
    ) {
        Row(
            Modifier.padding(16.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Mark(icon, size = 24.dp, tint = palette.action)
            Column(Modifier.weight(1f), Arrangement.spacedBy(2.dp)) {
                Text(name, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.titleMedium)
                Text(detail, color = palette.textDim, style = MaterialTheme.typography.bodyMedium)
            }
            if (!largeText) Mark(R.drawable.icon_right, size = 16.dp, tint = palette.textDim)
        }
    }
}

/** What a step did or read, beside a green check. */
@Composable
fun Outcome(name: String?, detail: String) {
    Row(
        Modifier.fillMaxWidth().semantics(mergeDescendants = true) { liveRegion = LiveRegionMode.Polite },
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(40.dp.withText()).background(palette.goodSoft, CircleShape), Alignment.Center) {
            Mark(R.drawable.icon_check, tint = palette.good)
        }
        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            if (name != null) {
                Text(name, fontWeight = FontWeight.SemiBold, style = MaterialTheme.typography.titleLarge)
            }
            Text(detail, color = palette.textDim, style = MaterialTheme.typography.bodyLarge)
        }
    }
}

/** A sentence between the controls of a step. [isWarning] is for the reason that nothing happened. */
@Composable
fun StepNote(text: String, isWarning: Boolean = false) = Text(
    text,
    if (isWarning) Modifier.semantics { liveRegion = LiveRegionMode.Polite } else Modifier,
    color = if (isWarning) palette.alert else palette.textDim,
    style = MaterialTheme.typography.bodyMedium,
)

/** The way for whoever cannot take the ordinary one. It is folded until somebody asks for it. */
@Composable
fun Fallback(title: String, isOpen: Boolean, onOpen: (Boolean) -> Unit, content: @Composable () -> Unit) {
    Column(Modifier.fillMaxWidth()) {
        RemoteButton(
            title,
            { onOpen(!isOpen) },
            kind = ButtonKind.Plain,
            icon = if (isOpen) R.drawable.icon_unfolded else R.drawable.icon_folded,
        )
        AnimatedVisibility(isOpen) { Box(Modifier.padding(top = 8.dp)) { content() } }
    }
}

/**
 * A box for a long [text] that somebody pastes, and the button that reads it. [problem] is why the last
 * one was refused. The text stays in the box, so it can be corrected.
 */
@Composable
fun PasteBox(
    text: String,
    onChange: (String) -> Unit,
    hint: String,
    button: String,
    problem: String?,
    send: () -> Unit,
) {
    val focus = LocalFocusManager.current
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        StepNote(hint)
        OutlinedTextField(
            text,
            onChange,
            Modifier.fillMaxWidth().height(144.dp).semantics { contentDescription = hint },
            textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
            keyboardOptions = KeyboardOptions(KeyboardCapitalization.None, autoCorrectEnabled = false),
            shape = MaterialTheme.shapes.medium,
        )
        if (problem != null) StepNote(problem, isWarning = true)
        RemoteButton(
            button,
            onClick = {
                // The keyboard would cover the answer.
                focus.clearFocus()
                send()
            },
            kind = ButtonKind.Main,
            enabled = text.isNotBlank(),
        )
    }
}
