package com.rrgmc.karaokemachine.remotenative.stage

import com.rrgmc.karaokemachine.remotenative.app.FolderPickerRecord
import com.rrgmc.karaokemachine.remotenative.core.BackupContents
import com.rrgmc.karaokemachine.remotenative.core.BackupFile
import com.rrgmc.karaokemachine.remotenative.core.CodeReading
import com.rrgmc.karaokemachine.remotenative.core.FilingAnswer
import com.rrgmc.karaokemachine.remotenative.core.FolderAnswer
import com.rrgmc.karaokemachine.remotenative.core.FolderChoice
import com.rrgmc.karaokemachine.remotenative.core.FolderCode
import com.rrgmc.karaokemachine.remotenative.core.MergeAnswer
import com.rrgmc.karaokemachine.remotenative.core.RestoreAnswer
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Words

/** A [FakeSession] that keeps favorites. */
class FakeFavorites(words: Words) : FakeSession(words) {
    /** The folders, and which of them hold the song that is being filed. */
    var choices: List<FolderChoice> = emptyList()
    var codeAnswer: FolderCode = FolderCode.Refused("There are no songs in this folder to share.")
    var readingAnswer: CodeReading = CodeReading.Refused("That is not a favorites code.")
    var mergeAnswer: MergeAnswer = MergeAnswer.Refused("That code is damaged. Scan or copy it again.")
    var backup = BackupFile("km-favorites-2026-12-30.json", "{}")
    var restoreAnswer: RestoreAnswer = RestoreAnswer.Refused("That is not a favorites file.")

    /** The codes that were merged and the texts that were restored, oldest first. */
    val taken = mutableListOf<String>()

    private val folders
        get() = FolderPickerRecord("Paper Lanterns", "The Tin Sparrows", choices.any { it.holds }, choices)

    override suspend fun foldersFor(number: Int) = folders
    override suspend fun toggleFavorite(folder: Long, number: Int): FilingAnswer {
        val old = choices.first { it.id == folder }
        val new = old.copy(holds = !old.holds, songs = old.songs + if (old.holds) -1 else 1)
        choices = choices.map { if (it.id == folder) new else it }
        val text = if (new.holds) "Added to ${old.name}." else "Removed from ${old.name}."
        return FilingAnswer(folders, true, Said(Tone.GOOD, text))
    }
    override suspend fun fileInNewFolder(name: String, number: Int): FilingAnswer {
        if (name.isBlank()) return FilingAnswer(folders, false, Said(Tone.WARN, "Enter a name."))
        choices += FolderChoice(choices.size + 1L, name, true, 1)
        return FilingAnswer(folders, true, Said(Tone.GOOD, "Added to $name."))
    }
    override fun removeFavoriteQuestion(title: String) = "Remove “$title” from this folder?"
    override suspend fun removeFavorite(folder: Long, number: Int): FolderAnswer {
        taken += "$folder $number"
        return FolderAnswer(true, Said(Tone.GOOD, "Removed from Duets."))
    }
    override suspend fun folderCode(folder: Long) = codeAnswer
    override suspend fun readCode(folder: Long, code: String) = readingAnswer
    override suspend fun mergeCode(folder: Long, code: String): MergeAnswer {
        taken += code
        return mergeAnswer
    }
    override suspend fun backupContents() = BackupContents(choices.isNotEmpty(), "18 songs in 2 folders, as one file")
    override suspend fun writeBackup() = backup
    override suspend fun restoreBackup(text: String): RestoreAnswer {
        taken += text
        return restoreAnswer
    }
}
