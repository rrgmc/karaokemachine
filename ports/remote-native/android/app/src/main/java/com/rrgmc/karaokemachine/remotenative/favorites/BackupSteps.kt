package com.rrgmc.karaokemachine.remotenative.favorites

import android.content.ClipData
import android.content.Context
import android.content.Intent
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.FileProvider
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.StepScreen
import com.rrgmc.karaokemachine.remotenative.app.StepStack
import com.rrgmc.karaokemachine.remotenative.core.BackupFile
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Setup's part about the backup, which opens it. */
@Composable
fun BackupSection() {
    val store = LocalStore.current
    BigChoice(
        R.drawable.icon_download,
        store.words("backup-link"),
        store.words("backup-setup-sub"),
        { store.favorites.backup.open(BackupModel.Step.Choices) },
    )
}

/** The Setup tab with the steps of the backup, which open over it. */
@Composable
fun BackupStack(setup: @Composable () -> Unit) {
    val store = LocalStore.current
    val model = store.favorites.backup
    val words = store.words
    StepStack(model.steps, model::back, setup) { step ->
        StepScreen(
            if (step == BackupModel.Step.Choices) words("backup-title") else words("backup-restore-title"),
            model::back,
        ) {
            when (step) {
                BackupModel.Step.Choices -> Choices(model)
                BackupModel.Step.Restore -> Restore(model)
                BackupModel.Step.Done -> Done(model)
            }
        }
    }
}

@Composable
private fun Choices(model: BackupModel) {
    val store = LocalStore.current
    val words = store.words
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    LaunchedEffect(store.songsVersion) { model.look() }
    model.contents?.let { contents ->
        if (contents.any) {
            BigChoice(
                R.drawable.icon_download,
                words("backup-save"),
                contents.holds,
                { store.scope.launch { model.askWhereTo() } },
            )
            BigChoice(
                R.drawable.icon_send,
                words("native-backup-send"),
                words("native-backup-send-sub"),
                // Not the store's scope: with this screen gone, nobody waits for Android's.
                { scope.launch { model.write()?.let { context.send(it) } } },
            )
        } else {
            StepNote(words("backup-nothing"))
        }
    }
    BigChoice(
        R.drawable.icon_upload,
        words("backup-restore"),
        words("backup-restore-sub"),
        { model.open(BackupModel.Step.Restore) },
    )
    StepNote(words("backup-add-only"))
}

@Composable
private fun Restore(model: BackupModel) {
    val store = LocalStore.current
    val words = store.words
    model.problem?.let { if (!model.isPasting) StepNote(it, isWarning = true) }
    StepNote(words("backup-choose-hint"))
    Wide(words("backup-restore"), ButtonKind.Main, model::askWhichOne)
    Fallback(words("backup-paste"), model.isPasting, { model.isPasting = it }) {
        PasteBox(
            model.pasted,
            { model.pasted = it },
            words("backup-paste-hint"),
            words("backup-restore-button"),
            model.problem,
        ) { store.scope.launch { model.restore(model.pasted) } }
    }
}

@Composable
private fun Done(model: BackupModel) {
    val store = LocalStore.current
    val words = store.words
    val restored = model.restored ?: return
    Outcome(restored.added, restored.detail)
    restored.notes.forEach { StepNote(it) }
    Wide(words("backup-open-favorites"), ButtonKind.Main) {
        model.close()
        store.show(BrowseMode.FAVORITES)
    }
    StepNote(words("backup-unchanged"))
}

/** Hands the file to another app, through Android's share sheet. */
private suspend fun Context.send(backup: BackupFile) {
    val file = withContext(Dispatchers.IO) {
        val folder = cacheDir.resolve("backup")
        // An older one would stay, because its name has another day.
        folder.deleteRecursively()
        folder.mkdirs()
        folder.resolve(backup.name).apply { writeText(backup.text) }
    }
    val place = FileProvider.getUriForFile(this, "$packageName.files", file)
    val sending = Intent(Intent.ACTION_SEND)
        .setType("application/json")
        .putExtra(Intent.EXTRA_STREAM, place)
        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    // The share sheet shows the file's name from this.
    sending.clipData = ClipData.newUri(contentResolver, backup.name, place)
    startActivity(Intent.createChooser(sending, null))
}
