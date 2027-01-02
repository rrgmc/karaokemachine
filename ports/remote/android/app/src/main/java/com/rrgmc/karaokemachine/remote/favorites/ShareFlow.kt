package com.rrgmc.karaokemachine.remotenative.favorites

import android.content.ClipData
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalOpenSettings
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.StepScreen
import com.rrgmc.karaokemachine.remotenative.app.StepStack
import com.rrgmc.karaokemachine.remotenative.core.FolderCode
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.QrCard
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** A step together with its share, which a page that slides away still draws. */
private data class SharePage(val share: ShareModel, val step: ShareModel.Step)

/**
 * The [folder] with the steps of its [share] over it. [back] goes one step back. The ✕ is on every step,
 * because they run several deep, and [close] leads to the folder.
 */
@Composable
fun ShareStack(share: ShareModel?, back: () -> Unit, close: () -> Unit, folder: @Composable () -> Unit) = StepStack(
    share?.steps.orEmpty().map { SharePage(checkNotNull(share), it) },
    back,
    base = folder,
) { page ->
    val words = LocalStore.current.words
    val model = page.share
    val title = when (page.step) {
        ShareModel.Step.Start -> words("share-title", "folder" to model.name)
        ShareModel.Step.Send -> words("share-send")
        ShareModel.Step.Receive, ShareModel.Step.Confirm, ShareModel.Step.Done -> words("share-receive")
    }
    StepScreen(
        title,
        back = back.takeIf { page.step != ShareModel.Step.Start },
        actions = {
            IconButton(close, Modifier.semantics { contentDescription = words("folder-close") }) {
                Mark(R.drawable.icon_close, size = 24.dp)
            }
        },
    ) { height ->
        when (page.step) {
            ShareModel.Step.Start -> Start(model)
            ShareModel.Step.Send -> Send(model, height)
            ShareModel.Step.Receive -> Receive(model, height)
            ShareModel.Step.Confirm -> Confirm(model)
            ShareModel.Step.Done -> Done(model, close)
        }
    }
}

/** The side of a square that is on the screen as a whole, once somebody scrolls to it. */
private fun whole(height: Dp) = (height - 16.dp).coerceAtLeast(160.dp)

/** Which of the two devices this is comes first. A screen with both halves would never ask it. */
@Composable
private fun Start(model: ShareModel) {
    val words = LocalStore.current.words
    BigChoice(
        R.drawable.icon_send,
        words("share-send"),
        words("share-send-sub"),
        { model.open(ShareModel.Step.Send) },
    )
    BigChoice(
        R.drawable.icon_receive,
        words("share-receive"),
        words("share-receive-sub", "folder" to model.name),
        { model.open(ShareModel.Step.Receive) },
    )
    StepNote(words("share-one-way", "folder" to model.name))
}

/** The folder's code, for the other device's camera, and as text for one that has none. */
@Composable
private fun Send(model: ShareModel, height: Dp) {
    val store = LocalStore.current
    val words = store.words
    LaunchedEffect(model) { store.scope.launch { model.makeCode() } }
    when (val code = model.code) {
        is FolderCode.Ready -> {
            StepNote("${code.count}. ${words("share-code-hint")}")
            val picture = code.picture
            if (picture != null) {
                // On a phone held sideways too, all of it is on the screen at once, or no camera reads it.
                Box(Modifier.fillMaxWidth(), Alignment.Center) {
                    QrCard(
                        remember(picture) { picture.asQrCode() },
                        words("share-code-alt", "folder" to model.name),
                        Modifier.widthIn(max = whole(height)),
                    )
                }
            } else {
                StepNote(words("share-too-dense"), isWarning = true)
            }
            Fallback(words("share-cant-scan"), model.isTyping, { model.isTyping = it }) { Digits(code.code) }
        }
        is FolderCode.Refused -> EmptyState(R.drawable.icon_folder, code.why)
        null -> model.problem?.let { EmptyState(R.drawable.icon_alert, it) }
    }
}

@Composable
private fun Digits(code: String) {
    val words = LocalStore.current.words
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    var isCopied by rememberSaveable(code) { mutableStateOf(false) }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        StepNote(words("share-code-copy"))
        Surface(Modifier.fillMaxWidth(), MaterialTheme.shapes.medium, palette.surface, palette.text) {
            Text(
                code,
                Modifier.padding(12.dp),
                fontFamily = FontFamily.Monospace,
                // Thousands of digits, for a full folder. The button takes all of them.
                maxLines = 4,
                overflow = TextOverflow.Ellipsis,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        RemoteButton(
            if (isCopied) words("native-code-copied") else words("native-copy-code"),
            {
                scope.launch {
                    clipboard.setClipEntry(ClipEntry(ClipData.newPlainText(null, code)))
                    isCopied = true
                }
            },
        )
    }
}

/** The camera, and the box for a code that somebody pastes. */
@Composable
private fun Receive(model: ShareModel, height: Dp) {
    val store = LocalStore.current
    val words = store.words
    val haptics = LocalHapticFeedback.current
    // With the box open, it stands there.
    model.problem?.let { if (!model.isTyping) StepNote(it, isWarning = true) }
    // Somebody on this screen came for the camera.
    val feed = LocalCodeCamera.current { code ->
        haptics.performHapticFeedback(HapticFeedbackType.Confirm)
        store.scope.launch { model.read(code) }
    }
    CameraPanel(
        feed,
        CameraLabels(
            starting = words("share-camera-starting"),
            refused = words("share-camera-refused"),
            missing = words("share-camera-none"),
            failed = words("share-camera-failed"),
            openSettings = words("native-open-settings"),
        ),
        LocalOpenSettings.current,
        whole(height),
    )
    StepNote(words("share-point-at", "folder" to model.name))
    Fallback(words("share-cant-scan"), model.isTyping, { model.isTyping = it }) {
        PasteBox(
            model.typed,
            { model.typed = it },
            words("share-paste-hint"),
            words("share-continue"),
            model.problem,
        ) { store.scope.launch { model.read(model.typed) } }
    }
}

/** What was read, before anything is written. The name shows a code scanned by mistake. */
@Composable
private fun Confirm(model: ShareModel) {
    val store = LocalStore.current
    val words = store.words
    val reading = model.reading ?: return
    Outcome(reading.name, reading.count)
    reading.mismatch?.let { StepNote(it) }
    model.problem?.let { StepNote(it, isWarning = true) }
    Wide(words("share-confirm-add", "folder" to model.name), ButtonKind.Main) {
        store.scope.launch { model.merge() }
    }
    Wide(words("share-scan-another"), ButtonKind.Plain, model::scanAnother)
}

@Composable
private fun Done(model: ShareModel, close: () -> Unit) {
    val words = LocalStore.current.words
    val merged = model.merged ?: return
    Outcome(model.name, merged.outcome)
    merged.leftOut?.let { StepNote(it) }
    Wide(words("share-open-folder", "folder" to model.name), ButtonKind.Main, close)
    // A merge goes one way, and half of the songs would be missing on the other device.
    StepNote(words("share-return-leg"))
    Wide(words("share-show-code"), ButtonKind.Soft) { model.open(ShareModel.Step.Send) }
}

@Composable
internal fun Wide(text: String, kind: ButtonKind, onClick: () -> Unit) =
    RemoteButton(text, onClick, Modifier.fillMaxWidth(), kind)
