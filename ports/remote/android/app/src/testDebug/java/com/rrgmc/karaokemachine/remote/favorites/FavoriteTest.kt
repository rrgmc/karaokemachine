package com.rrgmc.karaokemachine.remotenative.favorites

import com.google.zxing.RGBLuminanceSource
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.Encoder
import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.closedStore
import com.rrgmc.karaokemachine.remotenative.core.BackupFile
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.BrowseRequest
import com.rrgmc.karaokemachine.remotenative.core.CodePicture
import com.rrgmc.karaokemachine.remotenative.core.CodeReading
import com.rrgmc.karaokemachine.remotenative.core.FolderChoice
import com.rrgmc.karaokemachine.remotenative.core.FolderCode
import com.rrgmc.karaokemachine.remotenative.core.FolderRow
import com.rrgmc.karaokemachine.remotenative.core.ListPlace
import com.rrgmc.karaokemachine.remotenative.core.MergeAnswer
import com.rrgmc.karaokemachine.remotenative.core.RestoreAnswer
import com.rrgmc.karaokemachine.remotenative.core.Rows
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.pieces.Notice
import com.rrgmc.karaokemachine.remotenative.stage.FakeFavorites
import com.rrgmc.karaokemachine.remotenative.stage.Made
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.FileNotFoundException
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The star, the folders, and the two ways that favorites travel. */
class FavoriteTest {
    private val session = FakeFavorites(Keys)
    private val song = Made.song(1001, "Paper Lanterns")

    private fun choice(id: Long, name: String) = FolderChoice(id, name, false, 3)

    // The star

    @Test
    fun oneTapFilesASongAndClosesTheList() = onMain {
        session.choices = listOf(choice(1, "Duets"), choice(2, "Friday"))
        val store = opened(session)
        store.favorites.file(song)
        val model = checkNotNull(store.favorites.filing)
        eventually("the folders are there") { model.picker != null }
        model.toggle(2)
        assertTrue(model.isDone)
        assertEquals(listOf(false, true), model.picker?.folders?.map { it.holds })
        assertEquals("Added to Friday.", store.notice?.text)
        model.toggle(2)
        assertEquals("a second tap does not take it out", true, model.picker?.starred)
        assertEquals("the rows wait until the list is gone", 0, store.songsVersion)
        store.favorites.closeFiling()
        assertNull(store.favorites.filing)
        assertEquals(1, store.songsVersion)
    }

    @Test
    fun theListStaysForMoreFolders() = onMain {
        session.choices = listOf(choice(1, "Duets"), choice(2, "Friday"))
        val model = FilingModel(1001, opened(session))
        model.open()
        model.isMany = true
        model.toggle(1)
        model.toggle(2)
        assertFalse(model.isDone)
        assertEquals(listOf(true, true), model.picker?.folders?.map { it.holds })
    }

    @Test
    fun aFolderWithNoNameLeavesTheListOpenWithTheReason() = onMain {
        val store = opened(session)
        val model = FilingModel(1001, store)
        model.open()
        model.name = " "
        model.make()
        assertFalse(model.isDone)
        assertEquals("Enter a name.", model.problem)
        assertEquals("what was typed stays", " ", model.name)
        assertNull("a snackbar would be behind the list", store.notice)
        model.name = "Duets"
        model.make()
        assertTrue(model.isDone)
        assertNull(model.problem)
        assertEquals("", model.name)
    }

    @Test
    fun aSongLeavesItsFolderAfterAQuestion() = onMain {
        val store = opened(session)
        store.favorites.askToRemove(song, 7)
        assertEquals("Remove “Paper Lanterns” from this folder?", store.favorites.unfiling?.question)
        store.favorites.keep()
        store.favorites.remove()
        assertTrue(session.taken.isEmpty())
        store.favorites.askToRemove(song, 7)
        store.favorites.remove()
        assertEquals(listOf("7 1001"), session.taken)
        assertNull(store.favorites.unfiling)
        assertEquals(1, store.songsVersion)
    }

    // The folders in the Songs tab

    private fun folderPage(name: String?) = Made.browse(listOf(song)).copy(
        rows = if (name == null) Rows.Folders(listOf(FolderRow(1, "Duets", "3 songs"))) else Rows.Songs(listOf(song)),
        folderName = name,
    )

    @Test
    fun theTabOpensInTheFolderWhereItWasLeft() = onMain {
        session.startingPlace = ListPlace(BrowseRequest(BrowseMode.FAVORITES, folder = 7, count = 50), 0)
        session.reader = { folderPage(if (it.folder == null) null else "Duets") }
        val songs = opened(session).songs
        songs.start()
        assertEquals("the way back leads to the folders", BrowseMode.FAVORITES, songs.list.mode)
        eventually("the folder is read") { songs.opened?.page?.folderName == "Duets" }
        assertEquals(false, songs.opened?.isGone)
        songs.keepPlace()
        assertEquals(7L, session.places.last().request.folder)

        songs.openShare()
        assertEquals("Duets", songs.share?.name)
        songs.home()
        assertNull("pressed again, the tab closes the share", songs.share)
        assertNotNull(songs.opened)
        songs.home()
        assertNull("and then the folder", songs.opened)
        eventually("the folders are read") { songs.list.folders.map { it.name } == listOf("Duets") }
    }

    @Test
    fun aFolderThatIsGoneSaysSo() = onMain {
        session.reader = { folderPage(null) }
        val songs = opened(session).songs
        songs.openFolder(FolderRow(7, "Duets", ""))
        eventually("it is gone") { songs.opened?.isGone == true }
    }

    @Test
    fun openFavoritesWinsOverThePlaceThatWasKept() = onMain {
        session.startingPlace = ListPlace(BrowseRequest(BrowseMode.ARTISTS, artist = "Copper Lake", count = 50), 0)
        val store = opened(session)
        store.show(AppTab.Setup)
        store.show(BrowseMode.FAVORITES)
        store.songs.start()
        assertEquals(AppTab.Songs, store.tab)
        assertEquals(BrowseMode.FAVORITES, store.songs.list.mode)
        assertNull(store.songs.opened)
    }

    // The code

    private suspend fun share(store: RemoteStore? = null) = ShareModel(1, "Duets", store ?: opened(session))

    @Test
    fun aRefusedCodeStaysAtTheCamera() = onMain {
        val model = share()
        model.open(ShareModel.Step.Receive)
        model.isTyping = true
        model.typed = "https://example.com"
        model.read(model.typed)
        assertEquals(listOf(ShareModel.Step.Start, ShareModel.Step.Receive), model.steps)
        assertEquals("That is not a favorites code.", model.problem)
        assertEquals("it can be corrected", "https://example.com", model.typed)
        model.merge()
        assertTrue("nothing was read, so nothing is added", session.taken.isEmpty())
        assertTrue(model.back())
        assertNull(model.problem)
        assertEquals("another visit has an empty box", "", model.typed)
        assertFalse("the first step leads out", model.back())
    }

    @Test
    fun aCodeIsShownBeforeItsSongsAreAdded() = onMain {
        session.readingAnswer = CodeReading.Folder("Friday", "18 songs", "Another name.")
        session.mergeAnswer = MergeAnswer.Merged("18 songs added", null)
        val store = opened(session)
        val model = share(store)
        model.open(ShareModel.Step.Receive)
        model.read(" 123\n")
        assertEquals(ShareModel.Step.Confirm, model.steps.last())
        assertEquals("Friday", model.reading?.name)
        session.readingAnswer = CodeReading.Folder("Saturday", "2 songs", null)
        model.read("456")
        assertEquals("a later code does not change what is asked", "Friday", model.reading?.name)
        assertTrue(session.taken.isEmpty())
        model.merge()
        assertEquals(listOf("123"), session.taken)
        assertEquals(
            "the way back does not lead to a code that was used",
            listOf(ShareModel.Step.Start, ShareModel.Step.Done),
            model.steps,
        )
        assertEquals(1, store.songsVersion)
    }

    @Test
    fun aCodeThatComesAfterSomebodyWentBackOpensNothing() = onMain {
        session.readingAnswer = CodeReading.Folder("Friday", "18 songs", null)
        val model = share()
        model.read("123")
        assertEquals(listOf(ShareModel.Step.Start), model.steps)
    }

    @Test
    fun aFolderTooLargeForAPictureShowsItsDigits() = onMain {
        session.codeAnswer = FolderCode.Ready("123", null, "9000 songs")
        val model = share()
        model.open(ShareModel.Step.Send)
        model.makeCode()
        assertTrue(model.isTyping)
    }

    /** The squares as the core gives them, drawn as the card draws them, are read again. */
    @Test
    fun theCodeThatIsDrawnIsTheCodeThatIsRead() {
        // As dense as a full folder's.
        val text = "0123456789".repeat(700)
        val matrix = Encoder.encode(text, ErrorCorrectionLevel.L).matrix
        val side = matrix.width
        assertTrue("$side", side >= 173)
        val code = CodePicture(side, ByteArray(side * side) { matrix[it % side, it / side] }).asQrCode()
        // Six dots for each square, as a camera sees it across its whole height.
        val square = 6
        val width = (side + 8) * square
        val isDark = { x: Int, y: Int ->
            val (column, row) = x / square - 4 to y / square - 4
            column in 0..<side && row in 0..<side && code.squares[row * side + column]
        }
        val dots = IntArray(width * width) { if (isDark(it % width, it / width)) 0x101010 else 0xF0F0F0 }
        assertEquals(text, CodeReader.read(RGBLuminanceSource(width, width, dots)))
        // A camera's lines may be longer than its picture.
        val stride = width + 32
        val brightness = ByteArray(stride * width - 32) { at ->
            if (at % stride < width && !isDark(at % stride, at / stride)) 200.toByte() else 20
        }
        assertEquals(text, CodeReader.read(brightness, stride, width, width))
        assertNull(CodeReader.read(ByteArray(640 * 480) { (it * 7 % 251).toByte() }, 640, 640, 480))
    }

    // The file

    @Test
    fun theFileIsWrittenWhereSomebodyChose() = onMain {
        session.backup = BackupFile("km-favorites-2026-12-30.json", "{\"é\": 1}")
        val store = opened(session)
        val model = store.favorites.backup
        model.askWhereTo()
        assertEquals(BackupModel.Question.WhereTo("km-favorites-2026-12-30.json"), model.question)
        model.asked()
        assertNull("a rotation does not ask again", model.question)
        val file = ByteArrayOutputStream()
        model.save { file }
        assertEquals("{\"é\": 1}", file.toByteArray().decodeToString())
        assertEquals("native-backup-saved", store.notice?.text)
        model.save { throw FileNotFoundException() }
        assertEquals(Notice.Level.Alert, store.notice?.level)
    }

    private val restoredAnswer = RestoreAnswer.Restored(
        added = "18 songs added",
        detail = "18 read from 2 folders",
        leftOut = "One was left out.",
        unplaced = listOf("It is in a package."),
        unreadable = null,
        formatNote = "A newer version made it.",
    )

    @Test
    fun aFileIsReadAndItsReportIsShown() = onMain {
        session.restoreAnswer = restoredAnswer
        val store = opened(session)
        val model = store.favorites.backup
        model.open(BackupModel.Step.Choices)
        model.open(BackupModel.Step.Restore)
        model.restoreFrom { ByteArrayInputStream("the text é".encodeToByteArray()) }
        assertEquals(listOf("the text é"), session.taken)
        assertEquals(listOf(BackupModel.Step.Choices, BackupModel.Step.Done), model.steps)
        assertEquals(
            listOf("One was left out.", "It is in a package.", "A newer version made it."),
            model.restored?.notes,
        )
        assertEquals(1, store.songsVersion)
    }

    /** Android ends the app behind its own screen for files, and starts it again with the answer. */
    @Test
    fun aFileThatComesBeforeTheSessionIsReadAfterIt() = onMain {
        session.restoreAnswer = restoredAnswer
        val store = closedStore()
        val model = store.favorites.backup
        val reading = launch { model.restoreFrom { ByteArrayInputStream(byteArrayOf(65)) } }
        store.open { session }
        eventually("it is read") { session.taken == listOf("A") }
        reading.join()
        assertEquals(BackupModel.Step.Done, model.steps.last())
    }

    @Test
    fun aFileThatIsNoBackupIsRefused() = onMain {
        val model = opened(session).favorites.backup
        model.restoreFrom { throw FileNotFoundException() }
        assertEquals("the core says what is wrong with it", listOf(""), session.taken)
        assertEquals(listOf(BackupModel.Step.Choices, BackupModel.Step.Restore), model.steps)
        assertEquals("That is not a favorites file.", model.problem)
        model.back()
        assertNull(model.problem)
    }
}
