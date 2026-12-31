package com.rrgmc.karaokemachine.remotenative.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.favorites.BigChoice
import com.rrgmc.karaokemachine.remotenative.favorites.CameraFeed
import com.rrgmc.karaokemachine.remotenative.favorites.CameraLabels
import com.rrgmc.karaokemachine.remotenative.favorites.CameraPanel
import com.rrgmc.karaokemachine.remotenative.favorites.CameraPhase
import com.rrgmc.karaokemachine.remotenative.favorites.Fallback
import com.rrgmc.karaokemachine.remotenative.favorites.Folder
import com.rrgmc.karaokemachine.remotenative.favorites.FolderPicker
import com.rrgmc.karaokemachine.remotenative.favorites.FolderPickerLabels
import com.rrgmc.karaokemachine.remotenative.favorites.NotHere
import com.rrgmc.karaokemachine.remotenative.favorites.Outcome
import com.rrgmc.karaokemachine.remotenative.favorites.PasteBox
import com.rrgmc.karaokemachine.remotenative.favorites.StepNote
import com.rrgmc.karaokemachine.remotenative.pieces.QrCard
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine

@Composable
internal fun FolderPickerSamples() {
    val labels = FolderPickerLabels(
        newFolder = "New folder…",
        newFolderName = "New folder name",
        add = "Add",
        more = "Add to more folders…",
        done = "Done",
        close = "Close",
    )

    @Composable
    fun picker(title: String, artist: String, start: List<Folder>, startsMany: Boolean, problem: String?) {
        var folders by remember { mutableStateOf(start) }
        var name by remember { mutableStateOf("") }
        var isMany by remember { mutableStateOf(startsMany) }
        FolderPicker(
            title,
            artist,
            folders,
            labels,
            name,
            { name = it },
            toggle = { held -> folders = folders.map { if (it == held) it.copy(holds = !it.holds) else it } },
            make = {},
            more = { isMany = true },
            close = { isMany = false },
            isMany = isMany,
            problem = problem,
        )
    }

    Column(verticalArrangement = Arrangement.spacedBy(40.dp)) {
        picker(
            "Paper Lanterns",
            "The Tin Sparrows",
            listOf(
                Folder(1, "Duets", false, 12),
                Folder(2, "Para cantar em dupla", true, 8),
                Folder(3, "Friday", false, 41),
            ),
            startsMany = false,
            problem = null,
        )
        picker(
            Samples.LONG_TITLE,
            Samples.LONG_ARTIST,
            listOf(Folder(4, "Songs that everybody at the table knows by heart", false, 1134)),
            startsMany = true,
            problem = "Enter a name.",
        )
    }
}

@Composable
internal fun StepSamples() {
    var isOpen by remember { mutableStateOf(true) }
    var text by remember { mutableStateOf("40718250139") }
    Column(verticalArrangement = Arrangement.spacedBy(20.dp)) {
        BigChoice(R.drawable.icon_send, "Send", "Show a code for the other device to read", {})
        BigChoice(
            R.drawable.icon_upload,
            "Restaurar de um arquivo",
            "Adicionar o conteúdo de um backup salvo às suas favoritas",
            {},
        )
        Outcome("Songs that everybody at the table knows by heart", "18 songs added, 4 already here")
        Outcome(null, "12 músicas")
        StepNote("Songs are only added, never removed, and scanning the same code twice does nothing.")
        NotHere(
            listOf(
                "3 songs in this folder are not on this machine.",
                "2 songs come from a package this device does not have: 5kq1, 5kq2.",
            ),
        )
        Fallback("Can't scan it?", isOpen, { isOpen = it }) {
            PasteBox(
                text,
                { text = it },
                "Paste the text shown under the code on the other device.",
                "Continue",
                problem = "That code is damaged. Scan or copy it again.",
                send = {},
            )
        }
    }
}

@Composable
internal fun CameraSamples() {
    val labels = CameraLabels(
        starting = "Starting the camera…",
        refused = "The camera is not allowed. Turn it on in the settings, or use “Can't scan it?” below.",
        missing = "Nenhuma câmera foi encontrada. Use “Não consegue ler?” abaixo.",
        failed = "The camera could not be started. Use “Can't scan it?” below.",
        openSettings = "Open Settings",
    )
    val code = remember { Samples.qrCode("KM Native") }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        CameraPhase.entries.forEach { phase ->
            CameraPanel(CameraFeed(phase) { QrCard(code, "", it.padding(40.dp)) }, labels, openSettings = {})
            RowLine()
        }
    }
}
