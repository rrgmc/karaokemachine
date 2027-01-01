package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.core.AccessState
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.Control
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.HostAnswer
import com.rrgmc.karaokemachine.remotenative.core.HostLists
import com.rrgmc.karaokemachine.remotenative.core.MySongs
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.core.Offers
import com.rrgmc.karaokemachine.remotenative.core.PhoneSingers
import com.rrgmc.karaokemachine.remotenative.core.QueueMove
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import com.rrgmc.karaokemachine.remotenative.core.SessionListener
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.WaitingSong
import com.rrgmc.karaokemachine.remotenative.favorites.FavoritesModel
import com.rrgmc.karaokemachine.remotenative.host.HostModel
import com.rrgmc.karaokemachine.remotenative.machine.MachineModel
import com.rrgmc.karaokemachine.remotenative.pieces.MachineGap
import com.rrgmc.karaokemachine.remotenative.pieces.Notice
import com.rrgmc.karaokemachine.remotenative.pieces.RowAnswer
import com.rrgmc.karaokemachine.remotenative.songs.SongsModel
import kotlin.coroutines.cancellation.CancellationException
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Whether Android lets this app use the home network. Before Android 17, it always does. */
enum class NetworkAccess { Allowed, NotAsked, Refused }

/**
 * Everything that the screens read. It holds the one session, and turns each of its updates into state
 * on the main thread.
 *
 * **There is one for the process, and every screen reads it**, from [LocalStore]. A screen that appears
 * asks for nothing that is here. What only one screen shows, such as a page of songs, that screen's own
 * model reads through [ask].
 *
 * [main] is the main thread, where everything here happens. [spareWords] are for the moments before
 * there is a session.
 */
@Stable
class RemoteStore(
    private val main: CoroutineDispatcher,
    private val waits: Waits = Waits(),
    spareWords: () -> Wording,
) : SessionListener {
    sealed interface Phase {
        data object Opening : Phase

        /** The session did not open, and why. */
        data class Failed(val sentence: String) : Phase
        data object Open : Phase
    }

    /** Whether *Now* and *Queue* have something true to show. */
    enum class Reach {
        /** The machine answers, or was silent for less than [Waits.trying]. */
        Here,

        /** Nothing is known yet, or it is tried again after it was lost. */
        Trying,
        Lost,
    }

    /** How long things wait. */
    data class Waits(
        /**
         * Before a machine that does not answer is worth a word. A phone that comes back to the front is
         * offline for less than a second.
         */
        val trying: Duration = 5.seconds,
        /** The reason is shown for this long, and a quiet line after it. */
        val lost: Duration = 8.seconds,
        val badge: Duration = RowAnswer.MILLISECONDS.milliseconds,
        /** After the answer to a press, for the updates that were on their way. See [Held]. */
        val settling: Duration = 500.milliseconds,
    )

    /** For work that goes on when the screen that asked is gone. */
    val scope = CoroutineScope(SupervisorJob() + main)

    var phase by mutableStateOf<Phase>(Phase.Opening)
        private set

    /** Whether the session is there or on its way. */
    var isOpening = false
        private set
    var session: SessionInterface? = null
        private set
    private val spareWords by lazy(spareWords)
    private var sessionWords by mutableStateOf<Wording?>(null)
    val words: Wording get() = sessionWords ?: spareWords

    // What the session tells, each the newest.
    var connection by mutableStateOf(MachineConnection(false, null, null, null, false, false))
        private set
    private val card = Held<NowCard?>(null)
    val now: NowCard? get() = card.shown
    var position by mutableStateOf<PositionRecord?>(null)
        private set
    private val line = Held<List<QueueRecord>>(emptyList())
    val queue: List<QueueRecord> get() = line.shown
    var waiting by mutableStateOf<List<WaitingSong>>(emptyList())
        private set
    var singers by mutableStateOf<PhoneSingers?>(null)
        private set
    var mySongs by mutableStateOf<MySongs?>(null)
        private set
    private val evening = Held<HostLists?>(null)

    /** The evening as the host sees it. None below the host level. */
    val host: HostLists? get() = evening.shown
    var access by mutableStateOf<AccessState?>(null)
        private set
    var copying by mutableStateOf<CopyProgress>(CopyProgress.Idle)
        private set

    /** Whether this device holds a song list. Without one, the app shows the first start. */
    var hasSongs by mutableStateOf(false)
        private set

    /** Another number whenever a list of songs has to be read again. See [songsChanged]. */
    var songsVersion by mutableIntStateOf(0)
        private set
    var network by mutableStateOf(NetworkAccess.Allowed)
        private set
    val isNetworkDenied: Boolean get() = network == NetworkAccess.Refused

    /** Whether the rows of the song lists show their extra buttons. This phone remembers it. */
    var showsExtras by mutableStateOf(false)
        private set

    /** The tab on the screen. */
    var tab by mutableStateOf(AppTab.Songs)
        private set

    /** Here and not in their screens, so that they outlive a rotation, which makes each screen anew. */
    val songs = SongsModel(this)
    val machine = MachineModel(this)
    val favorites = FavoritesModel(this)
    val hosting = HostModel(this)
    private var isAway = false

    /** The last sentence, until it was shown. [noticeCount] tells two equal ones apart. */
    var notice by mutableStateOf<Notice?>(null)
        private set
    var noticeCount by mutableIntStateOf(0)
        private set

    /** What is said while the machine does not answer, or none while it does. */
    var gap by mutableStateOf<MachineGap?>(null)
        private set
    private var gapMoves: Job? = null

    /** The answer on each row that was just pressed, by the song's number. */
    val badges: Map<Int, RowAnswer> get() = shownBadges
    private val shownBadges = mutableStateMapOf<Int, RowAnswer>()
    private val badgesEnd = mutableMapOf<Int, Job>()

    /** The question on each row whose song is in the queue already. It stays until somebody answers. */
    val questions = mutableStateMapOf<Int, String>()

    /** The songs that are being added, so that a second tap on a row adds nothing twice. */
    val adding = mutableSetOf<Int>()

    /** From the moment it is said until the machine answers again. */
    private var isLost by mutableStateOf(false)

    // -- Opening ---------------------------------------------------------------------------------

    /** Opens the session and follows it. The screens are there before any machine is found. */
    suspend fun open(opening: suspend () -> SessionInterface) {
        isOpening = true
        phase = Phase.Opening
        try {
            val session = opening()
            hasSongs = session.hasSongs()
            sessionWords = Wording(session.words())
            connection = session.connection()
            showsExtras = session.extraActions()
            this.session = session
            session.follow(this)
            phase = Phase.Open
            connectionChanged()
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (error: Exception) {
            isOpening = false
            phase = Phase.Failed(sentence(error).text)
        }
    }

    /** The app leaves the screen. A rotation is no such moment. */
    fun leave() {
        isAway = true
        scope.launch { songs.keepPlace() }
    }

    /** The app is on the screen again. */
    fun resume() {
        if (!isAway) return
        isAway = false
        val session = session ?: return
        // What was said is as old as the moment the app went away.
        settleGap()
        connectionChanged()
        session.resume()
    }

    // -- Asking ----------------------------------------------------------------------------------

    /** Asks the session for something, and shows the sentence when it fails. */
    suspend fun <Answer : Any> ask(work: suspend (SessionInterface) -> Answer): Answer? {
        val session = session ?: return null
        return try {
            work(session)
        } catch (stopped: CancellationException) {
            throw stopped
        } catch (error: Exception) {
            say(sentence(error))
            null
        }
    }

    /** The sentence of any failure. Every one of the session's has its own. */
    fun sentence(error: Throwable): Said =
        (error as? SessionException.Failed)?.said ?: Said(Tone.BAD, words("error-failed"))

    /** Makes every list of songs read its rows again: after another favorite or language. */
    fun songsChanged() {
        songsVersion += 1
    }

    // -- Saying ----------------------------------------------------------------------------------

    /** Shows a sentence in the snackbar. A newer one takes its place. */
    fun say(said: Said) {
        notice = said.asNotice()
        noticeCount += 1
    }

    /** The sentence was on the screen for its time. */
    fun noticeShown(count: Int) {
        if (count == noticeCount) notice = null
    }

    /** Shows the answer to a press on a song's own row. */
    fun mark(number: Int, answer: RowAnswer) {
        shownBadges[number] = answer
        badgesEnd.remove(number)?.cancel()
        badgesEnd[number] = after(waits.badge) {
            shownBadges -= number
            badgesEnd -= number
        }
    }

    // -- Pressing --------------------------------------------------------------------------------

    /** A press on the key, the tempo, the volume or the melody. The card stands still until it is over. */
    suspend fun adjust(control: Control) {
        card.press()
        val answer = ask { it.control(control) }
        // A machine that did not answer sends an empty card. [gap] says it better.
        answer?.now?.takeIf { it.online }?.let(card::answer)
        answer?.said?.let(::say)
        after(waits.settling, card::release)
    }

    /** Moves or removes a song of the queue. [expected] is the queue as somebody dragged it. */
    suspend fun change(entry: Long, change: QueueMove, expected: List<QueueRecord>? = null) {
        val before = queue
        line.press(expected)
        val answer = ask { it.changeQueue(entry, change) }
        // No answer, or one from a machine that is gone, leaves the queue as it was.
        line.answer(answer?.queue?.takeIf { connection.online } ?: before)
        answer?.said?.let(::say)
        after(waits.settling, line::release)
    }

    /** A press of the host's. [expected] is the evening that it leads to, where that is known already. */
    suspend fun changeEvening(
        expected: HostLists? = null,
        work: suspend (SessionInterface) -> HostAnswer,
    ): HostAnswer? {
        val before = host
        evening.press(expected)
        val answer = ask(work)
        evening.answer(answer?.lists?.takeIf { connection.online } ?: before)
        answer?.said?.let(::say)
        after(waits.settling, evening::release)
        return answer
    }

    // -- What this phone may do ------------------------------------------------------------------

    /**
     * While the machine is away, what it offered last. A control then stays in its place, disabled with
     * [awayReason].
     */
    val offers: Offers get() = access?.offers ?: NoOffers

    /**
     * Why a control that asks the machine can do nothing now, or none. It comes and goes with [gap], and
     * not at each short gap in the connection.
     */
    val awayReason: String? get() = if (reach == Reach.Lost) words("banner-unreachable") else null

    /** The same with the reason that is known, for a sentence of its own on the screen. */
    val lostReason: String
        get() = if (isNetworkDenied) words("native-network-denied") else connection.reason ?: words("banner-unreachable")

    /** Which machine is tried again: its name, or its address while it has told no name. */
    val retrying: String?
        get() = (connection.name ?: connection.place)
            ?.takeIf { !isNetworkDenied }?.let { "${words("banner-retrying")} $it" }

    /** The tabs that this phone's access level reaches. */
    val tabs: List<AppTab> get() = AppTab.entries.filter { it != AppTab.Host || offers.runTheNight || isWaitingForHost }

    /** The Host tab is there again after Android ended the app, and no machine has said yet who may use it. */
    private val isWaitingForHost get() = tab == AppTab.Host && access == null

    fun show(tab: AppTab) {
        val before = this.tab
        this.tab = if (tab in tabs) tab else AppTab.Songs
        if (this.tab != before) screenOpened()
    }

    /** Goes back to the [tab] of an activity that Android ended, perhaps with the whole app. */
    fun restore(tab: AppTab) {
        if (access == null) this.tab = tab else show(tab)
    }

    /** Another screen is in front. The machine is asked again what this phone may do. */
    fun screenOpened() {
        session?.screenOpened()
    }

    /** Opens the Songs tab on one of its three lists. */
    fun show(list: BrowseMode) {
        songs.show(list)
        // Another list on the same tab is another screen too.
        if (tab == AppTab.Songs) screenOpened() else show(AppTab.Songs)
    }

    /**
     * Chooses the app's language, or follows the device with none. The session tells everything that holds
     * a sentence again.
     */
    suspend fun setLanguage(tag: String?) {
        val session = session ?: return
        ask { it.setLanguage(tag) } ?: return
        sessionWords = Wording(session.words())
        songsChanged()
    }

    /** Shows or hides the extra buttons on the rows of every song list. */
    fun showExtras(shown: Boolean) {
        showsExtras = shown
        scope.launch { ask { it.showExtraActions(shown) } }
    }

    /** The length of the queue, for the mark at its tab. None while the queue itself is not shown. */
    val queueCount: Int get() = if (reach == Reach.Here) queue.size else 0

    // -- The connection --------------------------------------------------------------------------

    val reach: Reach
        get() = when {
            !isLost && now?.online == true -> Reach.Here
            gap == null -> Reach.Trying
            else -> Reach.Lost
        }

    /** *Try again*, on a screen that has nothing to show. */
    fun tryAgain() {
        settleGap()
        connectionChanged()
        session?.resume()
    }

    /** What Android says about the home network, after a question or a look at the settings. */
    fun networkIs(access: NetworkAccess) {
        if (network == access) return
        network = access
        if (access == NetworkAccess.Allowed) session?.resume()
        refreshGap()
    }

    private fun connectionChanged() {
        if (connection.online) {
            settleGap()
            isLost = false
        } else if (gapMoves == null) {
            gapMoves = after(waits.trying) {
                gap = lostGap()
                isLost = true
                gapMoves = after(waits.lost) { gap = quietGap() }
            }
        } else {
            refreshGap()
        }
    }

    /** The reason or the address changed under it. */
    private fun refreshGap() {
        gap = when (gap) {
            null -> null
            is MachineGap.Lost -> lostGap()
            is MachineGap.Trying -> quietGap()
        }
    }

    private fun settleGap() {
        gapMoves?.cancel()
        gapMoves = null
        gap = null
    }

    private fun lostGap(): MachineGap {
        if (isNetworkDenied) return MachineGap.Lost(lostReason)
        if (connection.address == null) return quietGap()
        return MachineGap.Lost(lostReason, retrying)
    }

    private fun quietGap(): MachineGap = MachineGap.Trying(
        when {
            isNetworkDenied -> words("native-network-denied")
            connection.address == null -> words("connection-looking")
            else -> words("reconnecting")
        },
    )

    private fun after(wait: Duration, act: () -> Unit): Job = scope.launch {
        delay(wait)
        act()
    }

    // -- What the session tells ------------------------------------------------------------------

    override suspend fun changed(update: Update) = withContext(main) { take(update) }

    /** The same for an answer that holds what an update would tell. */
    fun take(update: Update) {
        when (update) {
            is Update.Connection -> {
                val isBack = update.connection.online && !connection.online
                connection = update.connection
                connectionChanged()
                // The first copy failed while the machine was out of reach. Nobody else tries it again.
                if (isBack && !hasSongs && copying is CopyProgress.Failed) machine.copySongs()
            }
            is Update.Now -> {
                card.hear(update.now)
                // The card holds a newer position than the last one told.
                position = update.now.position
            }
            is Update.Position -> position = update.position
            is Update.Queue -> line.hear(update.queue)
            is Update.Waiting -> waiting = update.waiting
            is Update.Singers -> singers = update.singers
            is Update.MySongs -> mySongs = update.mine
            is Update.Host -> evening.hear(update.host)
            is Update.Access -> {
                val held = access
                val told = update.access
                // The same as before, from a machine that is away: [reach] says so, after a moment.
                if (told.remembered && held != null && !held.remembered &&
                    held.level == told.level && held.room == told.room
                ) {
                    return
                }
                access = told
                show(tab)
            }
            is Update.Copying -> {
                copying = update.progress
                val done = update.progress as? CopyProgress.Done ?: return
                hasSongs = true
                if (done.changed) songsChanged()
            }
        }
    }
}
