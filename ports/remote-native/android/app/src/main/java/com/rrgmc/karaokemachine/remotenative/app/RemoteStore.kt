package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.core.AccessState
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.HostLists
import com.rrgmc.karaokemachine.remotenative.core.MySongs
import com.rrgmc.karaokemachine.remotenative.core.NowCard
import com.rrgmc.karaokemachine.remotenative.core.Offers
import com.rrgmc.karaokemachine.remotenative.core.PhoneSingers
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import com.rrgmc.karaokemachine.remotenative.core.SessionListener
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.core.WaitingSong
import com.rrgmc.karaokemachine.remotenative.machine.MachineModel
import com.rrgmc.karaokemachine.remotenative.pieces.Connection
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

    /** How long things wait. */
    data class Waits(
        /**
         * Before a machine that does not answer is worth a word. A phone that comes back to the front is
         * offline for less than a second.
         */
        val trying: Duration = 5.seconds,
        /** The strip is red for this long, and quiet after it. */
        val lost: Duration = 8.seconds,
        val badge: Duration = RowAnswer.MILLISECONDS.milliseconds,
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
    var now by mutableStateOf<NowCard?>(null)
        private set
    var position by mutableStateOf<PositionRecord?>(null)
        private set
    var queue by mutableStateOf<List<QueueRecord>>(emptyList())
        private set
    var waiting by mutableStateOf<List<WaitingSong>>(emptyList())
        private set
    var singers by mutableStateOf<PhoneSingers?>(null)
        private set
    var mySongs by mutableStateOf<MySongs?>(null)
        private set
    var host by mutableStateOf<HostLists?>(null)
        private set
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

    /** The tab on the screen. */
    var tab by mutableStateOf(AppTab.Songs)
        private set

    /** Here and not in their screens, so that they outlive a rotation, which makes each screen anew. */
    val songs = SongsModel(this)
    val machine = MachineModel(this)
    private var isAway = false

    /** The last sentence, until it was shown. [noticeCount] tells two equal ones apart. */
    var notice by mutableStateOf<Notice?>(null)
        private set
    var noticeCount by mutableIntStateOf(0)
        private set

    /** The strip at the top of the tabs, or none while the machine answers. */
    var strip by mutableStateOf<Connection?>(null)
        private set
    private var stripMoves: Job? = null

    /** The answer on each row that was just pressed, by the song's number. */
    val badges: Map<Int, RowAnswer> get() = shownBadges
    private val shownBadges = mutableStateMapOf<Int, RowAnswer>()
    private val badgesEnd = mutableMapOf<Int, Job>()

    // -- Opening ---------------------------------------------------------------------------------

    /** Opens the session and follows it. The screens are there before any machine is found. */
    suspend fun open(opening: suspend () -> SessionInterface) {
        isOpening = true
        phase = Phase.Opening
        try {
            val session = opening()
            hasSongs = session.packages().isNotEmpty()
            sessionWords = Wording(session.words())
            connection = session.connection()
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
        // What was on the strip is as old as the moment the app went away.
        settleStrip()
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

    /**
     * Makes every list of songs read its rows again: after another package choice, a favorite or a
     * language.
     */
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

    // -- What this phone may do ------------------------------------------------------------------

    val offers: Offers get() = access?.offers ?: NoOffers

    /** The tabs that this phone's access level reaches. */
    val tabs: List<AppTab> get() = AppTab.entries.filter { it != AppTab.Host || offers.runTheNight }

    fun show(tab: AppTab) {
        this.tab = if (tab in tabs) tab else AppTab.Songs
    }

    // -- The connection --------------------------------------------------------------------------

    /** What Android says about the home network, after a question or a look at the settings. */
    fun networkIs(access: NetworkAccess) {
        if (network == access) return
        network = access
        if (access == NetworkAccess.Allowed) session?.resume()
        refreshStrip()
    }

    private fun connectionChanged() {
        if (connection.online) {
            settleStrip()
        } else if (stripMoves == null) {
            stripMoves = after(waits.trying) {
                strip = lostStrip()
                stripMoves = after(waits.lost) { strip = quietStrip() }
            }
        } else {
            refreshStrip()
        }
    }

    /** The reason or the address changed under it. */
    private fun refreshStrip() {
        strip = when (strip) {
            null -> null
            is Connection.Lost -> lostStrip()
            is Connection.Trying -> quietStrip()
        }
    }

    private fun settleStrip() {
        stripMoves?.cancel()
        stripMoves = null
        strip = null
    }

    private fun lostStrip(): Connection {
        if (isNetworkDenied) return Connection.Lost(words("native-network-denied"))
        val place = connection.place ?: return quietStrip()
        return Connection.Lost(
            connection.reason ?: words("banner-unreachable"),
            "${words("banner-retrying")} $place",
        )
    }

    private fun quietStrip(): Connection = Connection.Trying(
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
                connection = update.connection
                connectionChanged()
            }
            is Update.Now -> {
                now = update.now
                // The card holds a newer position than the last one told.
                position = update.now.position
            }
            is Update.Position -> position = update.position
            is Update.Queue -> queue = update.queue
            is Update.Waiting -> waiting = update.waiting
            is Update.Singers -> singers = update.singers
            is Update.MySongs -> mySongs = update.mine
            is Update.Host -> host = update.host
            is Update.Access -> {
                access = update.access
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
