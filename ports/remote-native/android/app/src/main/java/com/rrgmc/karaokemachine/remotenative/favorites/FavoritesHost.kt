package com.rrgmc.karaokemachine.remotenative.favorites

import android.content.ActivityNotFoundException
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts.CreateDocument
import androidx.activity.result.contract.ActivityResultContracts.OpenDocument
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.launch

/** What stands over the tabs about the favorites. It is there at all times, and mostly draws nothing. */
@Composable
fun FavoritesHost(store: RemoteStore) {
    store.favorites.filing?.let { FilingSheet(it, store) }
    store.favorites.unfiling?.let { RemoveQuestion(it, store) }
    BackupFiles(store)
}

/** The folders for one song, as the star opens them. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun FilingSheet(model: FilingModel, store: RemoteStore) {
    // Reading them takes no time worth a wheel, and a sheet that grows after it opened jumps.
    if (model.picker == null && model.problem == null) return
    val words = store.words
    val sheet = rememberBottomSheetState(SheetValue.Hidden, setOf(SheetValue.Hidden, SheetValue.Expanded))
    LaunchedEffect(model.isDone) {
        if (model.isDone) {
            sheet.hide()
            store.favorites.closeFiling()
        }
    }
    ModalBottomSheet(store.favorites::closeFiling, sheetState = sheet, containerColor = palette.raised) {
        val inside = Modifier.verticalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, bottom = 16.dp)
        val picker = model.picker
        if (picker == null) {
            EmptyState(R.drawable.icon_close, model.problem.orEmpty(), inside)
        } else {
            FolderPicker(
                picker.title,
                picker.artist,
                picker.folders.map { Folder(it.id, it.name, it.holds, it.songs) },
                FolderPickerLabels(
                    newFolder = words("folder-new"),
                    newFolderName = words("folder-new-name"),
                    add = words("folder-add"),
                    more = words("song-more-folders"),
                    done = words("folder-done"),
                    close = words("folder-close"),
                ),
                model.name,
                { model.name = it },
                toggle = { store.scope.launch { model.toggle(it.id) } },
                make = { store.scope.launch { model.make() } },
                more = { model.isMany = true },
                close = store.favorites::closeFiling,
                modifier = inside,
                isMany = model.isMany,
                problem = model.problem,
            )
        }
    }
}

/** Taking a song out of the folder that lists it. */
@Composable
private fun RemoveQuestion(asked: FavoritesModel.Unfiling, store: RemoteStore) = AlertDialog(
    store.favorites::keep,
    confirmButton = {
        TextButton(
            { store.scope.launch { store.favorites.remove() } },
            colors = ButtonDefaults.textButtonColors(contentColor = palette.alert),
        ) { Text(store.words("song-unfavorite")) }
    },
    dismissButton = { TextButton(store.favorites::keep) { Text(store.words("ask-again-no")) } },
    text = { Text(asked.question) },
)

/** The endings and types that a backup arrives with. A file that came through a chat may have lost its own. */
private val backupTypes = arrayOf("application/json", "text/*", "application/octet-stream")

/**
 * Android's own screens for files. **They are here and not in the steps that ask for them**, because
 * Android may end the app while one is open. It then starts the app again, and gives the answer to
 * whoever asked at the same place on the screen.
 */
@Composable
private fun BackupFiles(store: RemoteStore) {
    val files = LocalContext.current.contentResolver
    val backup = store.favorites.backup
    val saver = rememberLauncherForActivityResult(CreateDocument("application/json")) { place ->
        if (place != null) store.scope.launch { backup.save { files.openOutputStream(place, "wt") } }
    }
    val opener = rememberLauncherForActivityResult(OpenDocument()) { place ->
        if (place != null) store.scope.launch { backup.restoreFrom { files.openInputStream(place) } }
    }
    LaunchedEffect(backup.question) {
        when (val question = backup.question) {
            is BackupModel.Question.WhereTo -> saver.launchOrSay(question.name, store)
            BackupModel.Question.WhichOne -> opener.launchOrSay(backupTypes, store)
            null -> return@LaunchedEffect
        }
        backup.asked()
    }
}

/** Some devices have no app for files. */
private fun <Input> ActivityResultLauncher<Input>.launchOrSay(input: Input, store: RemoteStore) = try {
    launch(input)
} catch (_: ActivityNotFoundException) {
    store.say(Said(Tone.BAD, store.words("error-failed")))
}
