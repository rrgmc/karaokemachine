package com.rrgmc.karaokemachine.remotenative.stage

import com.rrgmc.karaokemachine.remotenative.app.MachineConnection
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.core.Browse
import com.rrgmc.karaokemachine.remotenative.core.BrowseRequest
import com.rrgmc.karaokemachine.remotenative.core.CodeAnswer
import com.rrgmc.karaokemachine.remotenative.core.Control
import com.rrgmc.karaokemachine.remotenative.core.ControlAnswer
import com.rrgmc.karaokemachine.remotenative.core.FoundMachine
import com.rrgmc.karaokemachine.remotenative.core.HostAnswer
import com.rrgmc.karaokemachine.remotenative.core.LanguageChoice
import com.rrgmc.karaokemachine.remotenative.core.ListPlace
import com.rrgmc.karaokemachine.remotenative.core.MachineAnswer
import com.rrgmc.karaokemachine.remotenative.core.MachineCard
import com.rrgmc.karaokemachine.remotenative.core.NamingAnswer
import com.rrgmc.karaokemachine.remotenative.core.NewerVersion
import com.rrgmc.karaokemachine.remotenative.core.PhoneSingers
import com.rrgmc.karaokemachine.remotenative.core.QueueAnswer
import com.rrgmc.karaokemachine.remotenative.core.QueueMove
import com.rrgmc.karaokemachine.remotenative.core.RequestChange
import com.rrgmc.karaokemachine.remotenative.core.Rows
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import com.rrgmc.karaokemachine.remotenative.core.SessionListener
import com.rrgmc.karaokemachine.remotenative.core.SingerChange
import com.rrgmc.karaokemachine.remotenative.core.SongAction
import com.rrgmc.karaokemachine.remotenative.core.SongAnswer
import com.rrgmc.karaokemachine.remotenative.core.TagChoice
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.UpdatesCard
import com.rrgmc.karaokemachine.remotenative.core.Words
import java.lang.reflect.Proxy
import kotlinx.coroutines.awaitCancellation

/** What a fake answers to a call that nobody wrote an answer for: it fails, and says which. */
private val unwritten = Proxy.newProxyInstance(
    SessionInterface::class.java.classLoader,
    arrayOf(SessionInterface::class.java),
) { _, method, _ -> error("the fake session has no answer to ${method.name}") } as SessionInterface

/**
 * A session with no Rust core behind it, for a test or a picture.
 *
 * **It answers only what is written here.** A screen that calls something new gets another override.
 */
open class FakeSession(private val words: Words) : SessionInterface by unwritten {
    var held = MachineConnection(false, null, null, "Looking for a karaoke machine…", false, false)
    var how: String? = null
    var canSearch = true
    var inSight: List<FoundMachine> = emptyList()

    /** Whether this device has the songs. */
    var isCopied = false

    var startingPlace: ListPlace? = null
    var reader: suspend (BrowseRequest) -> Browse = { Made.browse() }

    /** What a search, an address or a copy answers with. Without one, the step never answers. */
    var machineAnswer: (() -> MachineAnswer)? = null

    // What each press answers with. Without one, it fails and says so.
    var added: suspend (Int, SongAction, Boolean) -> SongAnswer = { _, _, _ -> error("no answer to add") }
    var pressed: suspend (Control) -> ControlAnswer = { error("no answer to $it") }
    var moved: suspend (Long, QueueMove) -> QueueAnswer = { _, _ -> error("no answer to a move") }
    var named: suspend (String) -> NamingAnswer = { error("no answer to a name") }
    var chosen: suspend (Long) -> PhoneSingers = { error("no answer to a choice") }
    var coded: suspend (String) -> CodeAnswer = { error("no answer to a code") }
    var hosted: suspend (HostPress) -> HostAnswer = { error("no answer to $it") }
    var hostFound: suspend (String) -> List<SongRecord> = { error("no answer to a host's search") }
    var hostAdded: suspend (Int, String) -> Said = { _, _ -> error("no answer to a host's song") }

    /** What Setup says about newer releases. None as in an app from Google Play. */
    var updates: UpdatesCard? = null

    /** What a check finds. Without one, it never ends. */
    var checked: (() -> UpdatesCard)? = null

    /** The language that somebody chose. */
    var language: String? = null
        private set

    /** Whether the song lists show the extra buttons, as the phone remembers it. */
    var showsExtras = false

    /** How often a screen was opened. */
    var opens = 0
        private set

    /** Each place that was kept, oldest first. */
    val places = mutableListOf<ListPlace>()
    var resumes = 0
        private set
    private var listener: SessionListener? = null

    val card
        get() = MachineCard(
            held, how, false, "394 songs saved on this device", canSearch, webPage = held.address, songBook = null,
        )

    /** Tells the store something, as the core does. */
    suspend fun tell(update: Update) {
        if (update is Update.Connection) held = update.connection
        listener?.changed(update)
    }

    override fun words() = words
    override fun connection() = held
    override fun follow(listener: SessionListener) {
        this.listener = listener
    }
    override fun resume() {
        resumes += 1
    }
    override suspend fun hasSongs() = isCopied
    override suspend fun machine() = card
    override fun machinesInSight() = inSight
    override suspend fun search() = answer()
    override suspend fun connect(address: String) = answer()
    override suspend fun useMachine(address: String) = answer()
    override suspend fun copySongs() = answer()
    override suspend fun browse(request: BrowseRequest) = reader(request)
    override fun place() = startingPlace
    override suspend fun keepPlace(request: BrowseRequest, row: Int) {
        places += ListPlace(request, row)
    }

    override fun extraActions() = showsExtras
    override suspend fun showExtraActions(shown: Boolean) {
        showsExtras = shown
    }

    override fun screenOpened() {
        opens += 1
    }
    override suspend fun addSong(number: Int, action: SongAction, sure: Boolean) = added(number, action, sure)
    override suspend fun control(control: Control) = pressed(control)
    override suspend fun changeQueue(entry: Long, change: QueueMove) = moved(entry, change)
    override suspend fun nameSinger(name: String) = named(name)
    override suspend fun addSinger(name: String) = named(name)
    override suspend fun chooseSinger(id: Long) = chosen(id)
    override suspend fun enterCode(code: String) = coded(code)
    override suspend fun changeRequest(request: Long, change: RequestChange) =
        hosted(HostPress.Request(request, change))
    override suspend fun changeSinger(singer: Long, change: SingerChange) = hosted(HostPress.Singer(singer, change))
    override suspend fun acceptRequests(accepting: Boolean) = hosted(HostPress.Accept(accepting))
    override suspend fun continueEvening() = hosted(HostPress.GoOn)
    override suspend fun newEvening() = hosted(HostPress.New)
    override suspend fun hostSongs(text: String) = hostFound(text)
    override suspend fun hostAdd(number: Int, singer: String) = hostAdded(number, singer)
    override fun chosenLanguage() = language
    override suspend fun setLanguage(tag: String?) {
        language = tag
    }

    override fun updates() = updates
    override suspend fun checkForUpdates(): UpdatesCard? {
        updates = checked?.invoke() ?: awaitCancellation()
        return updates
    }
    override suspend fun checkDaily(on: Boolean): UpdatesCard? {
        updates = updates?.copy(automatic = on)
        return updates
    }
    override suspend fun skipVersion(version: String): UpdatesCard? {
        updates = updates?.copy(newer = null)
        return updates
    }

    private suspend fun answer() = machineAnswer?.invoke() ?: awaitCancellation()
}

/** A press of the host's that changes the evening. */
sealed interface HostPress {
    data class Request(val id: Long, val change: RequestChange) : HostPress
    data class Singer(val id: Long, val change: SingerChange) : HostPress
    data class Accept(val accepting: Boolean) : HostPress
    data object GoOn : HostPress
    data object New : HostPress
}

/** Invented records. */
object Made {
    val home = MachineConnection(true, "http://192.168.1.5:8177", "Living Room", null, true, false)
    val gone = home.copy(online = false, reason = null)

    fun browse(
        songs: List<SongRecord> = emptyList(),
        more: Boolean = false,
        languages: List<LanguageChoice> = emptyList(),
        tags: List<TagChoice> = emptyList(),
    ) = Browse(
        rows = Rows.Songs(songs),
        more = more,
        total = null,
        summary = "${songs.size} songs",
        empty = "Nothing matches.",
        folderName = null,
        notHere = emptyList(),
        languages = languages,
        tagChoices = tags,
        offersInitials = true,
        packageProblems = emptyList(),
    )

    /** What Setup says with a newer release out, or without one. */
    fun updates(newer: Boolean = true) = UpdatesCard(
        automatic = true,
        declined = false,
        outcome = null,
        checkedOn = if (newer) "Last checked on 2026-12-10." else null,
        newer = if (newer) {
            NewerVersion("9.0.0", "Version 9.0.0 is out.", "https://example.invalid/tag/v9.0.0")
        } else {
            null
        },
    )

    fun song(number: Int, title: String) =
        SongRecord(number, title, "The Tin Sparrows", "3:45", "en", emptyList(), false, null)
}
