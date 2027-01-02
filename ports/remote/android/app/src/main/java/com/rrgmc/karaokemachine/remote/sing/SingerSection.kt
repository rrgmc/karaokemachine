package com.rrgmc.karaokemachine.remotenative.sing

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.SectionTitle
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteField
import com.rrgmc.karaokemachine.remotenative.pieces.Singer
import com.rrgmc.karaokemachine.remotenative.pieces.SingerMenu
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

/** Setup's part about the people on this phone: who is singing, and another singer. */
@Composable
fun SingerSection() {
    val store = LocalStore.current
    val words = store.words
    val name = store.singers?.singingAs.orEmpty()
    var isNaming by rememberSaveable { mutableStateOf(false) }
    var isAdding by rememberSaveable { mutableStateOf(false) }
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        SectionTitle(words("singing-as"))
        if (name.isEmpty() || isNaming) {
            // Folded away once there is a name, so that a stray tap does not edit it.
            OneFieldForm(
                words("singer-name"), words("singer-placeholder"), words("machine-save"), start = name,
            ) { typed -> store.nameSinger(typed).also { if (it) isNaming = false } }
        } else {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    name,
                    Modifier.weight(1f),
                    fontWeight = FontWeight.SemiBold,
                    style = MaterialTheme.typography.titleMedium,
                )
                RemoteButton(words("singer-change"), { isNaming = true }, kind = ButtonKind.Plain)
            }
        }
        SingerChooser()
        if (store.singers?.singers?.isNotEmpty() == true) {
            UnfoldingForm(words("singer-add"), isAdding, { isAdding = it }) {
                OneFieldForm(
                    words("singer-add"), words("singer-add-placeholder"), words("singer-add-use"),
                ) { typed -> store.addSinger(typed).also { if (it) isAdding = false } }
            }
        }
    }
}

/**
 * What this phone may do, and the box for a code that raises it. A machine that is away takes no code, and what
 * it said last is not said as the present.
 */
@Composable
fun AccessSection() {
    val store = LocalStore.current
    val words = store.words
    val access = store.access ?: return
    val isPresent = !access.remembered && store.awayReason == null
    // Few guests ever type a code, and an open box reads as a step that everybody must take.
    var isEntering by rememberSaveable { mutableStateOf(false) }
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            SectionTitle(words("access-level"))
            Text(
                if (isPresent) access.label else store.awayReason ?: words("reconnecting"),
                color = if (isPresent) Color.Unspecified else palette.textDim,
                style = MaterialTheme.typography.bodyLarge,
            )
        }
        if (!isPresent) return@Column
        if (access.level != access.room) {
            // An empty code takes back what a code gave.
            RemoteButton(
                words("native-code-forget"),
                { store.scope.launch { store.enterCode("") } },
                kind = ButtonKind.Plain,
            )
        } else if (access.takesACode) {
            UnfoldingForm(words("access-code-open"), isEntering, { isEntering = it }) {
                OneFieldForm(
                    words("access-code"), words("access-code-placeholder"), words("access-code-use"),
                    isSecret = true,
                ) { code -> store.enterCode(code).also { if (it) isEntering = false } }
            }
        }
    }
}

/** Whom the `+` on a song asks for, on a phone that several people sing with. One singer needs no choice. */
@Composable
fun SingerChooser(modifier: Modifier = Modifier) {
    val store = LocalStore.current
    val singers = store.singers?.singers.orEmpty()
    if (singers.size < 2) return
    SingerMenu(
        store.words("singer-choose"),
        singers.map { Singer(it.label, it.color) },
        singers.indexOfFirst { it.current },
        { index -> store.scope.launch { store.chooseSinger(singers[index].id) } },
        modifier,
    )
}

/** A form that few people need, behind a button that says what it is for. */
@Composable
private fun UnfoldingForm(
    title: String,
    isOpen: Boolean,
    setOpen: (Boolean) -> Unit,
    form: @Composable () -> Unit,
) {
    Column {
        RemoteButton(
            title,
            { setOpen(!isOpen) },
            kind = ButtonKind.Plain,
            icon = if (isOpen) R.drawable.icon_unfolded else R.drawable.icon_folded,
        )
        AnimatedVisibility(isOpen) { Box(Modifier.padding(top = 8.dp)) { form() } }
    }
}

/** One box with its button under it. [send] answers whether the box is done with, which empties it. */
@Composable
private fun OneFieldForm(
    label: String,
    example: String,
    button: String,
    start: String = "",
    isSecret: Boolean = false,
    send: suspend (String) -> Boolean,
) {
    val scope = LocalStore.current.scope
    val focus = LocalFocusManager.current
    // Not kept for later: it may be a code.
    var text by remember { mutableStateOf(start) }
    var isSending by remember { mutableStateOf(false) }
    var isTyping by remember { mutableStateOf(false) }
    val form = remember { BringIntoViewRequester() }
    val keyboard = WindowInsets.ime
    val density = LocalDensity.current
    LaunchedEffect(isTyping) {
        if (!isTyping) return@LaunchedEffect
        // The box alone comes above the keyboard, and leaves its button under it.
        snapshotFlow { keyboard.getBottom(density) }.collectLatest {
            // Until the keyboard and the page have stopped moving.
            delay(100.milliseconds)
            form.bringIntoView()
        }
    }
    val act: () -> Unit = {
        if (!isSending) {
            isSending = true
            // The keyboard would cover the answer and the tabs.
            focus.clearFocus()
            scope.launch {
                val isDone = send(text)
                // A code is never shown, so one that was refused cannot be corrected, only typed again.
                if (isDone || isSecret) text = ""
                isSending = false
            }
        }
    }
    Column(Modifier.bringIntoViewRequester(form), Arrangement.spacedBy(8.dp)) {
        RemoteField(
            text,
            { text = it },
            Modifier.fillMaxWidth().onFocusChanged { isTyping = it.isFocused },
            label = label,
            placeholder = example,
            visualTransformation = if (isSecret) PasswordVisualTransformation() else VisualTransformation.None,
            keyboardOptions = KeyboardOptions(
                if (isSecret) KeyboardCapitalization.None else KeyboardCapitalization.Words,
                autoCorrectEnabled = false,
                keyboardType = if (isSecret) KeyboardType.Password else KeyboardType.Text,
                imeAction = ImeAction.Done,
            ),
            keyboardActions = KeyboardActions { act() },
        )
        RemoteButton(button, act, kind = ButtonKind.Main, enabled = !isSending, isBusy = isSending)
    }
}
