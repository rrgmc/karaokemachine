package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.rrgmc.karaokemachine.remotenative.app.NetworkAccess
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.core.FoundMachine
import com.rrgmc.karaokemachine.remotenative.core.MachineAnswer
import com.rrgmc.karaokemachine.remotenative.core.MachineCard
import com.rrgmc.karaokemachine.remotenative.core.SessionInterface
import com.rrgmc.karaokemachine.remotenative.core.Tone
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/** Finding, naming and copying from the machine, for the first start and for the Setup screen. */
@Stable
class MachineModel(private val store: RemoteStore) {
    enum class Work { Searching, Connecting, Copying }

    /** The machine as it is now, or none before it was read. */
    var card by mutableStateOf<MachineCard?>(null)
        private set

    /** The other machines that a search found, for the person to pick from. */
    var others by mutableStateOf<List<FoundMachine>>(emptyList())
        private set
    var work by mutableStateOf<Work?>(null)
        private set

    /** What is typed in the address box. */
    var address by mutableStateOf("")

    /** An address that somebody asked for, until its turn comes. */
    private var wanted by mutableStateOf<String?>(null)
    private val turn = Mutex()
    val isConnecting: Boolean get() = work == Work.Connecting || wanted != null

    /** Whether the first start has looked for a machine, and may say that it found none. */
    var hasLooked by mutableStateOf(false)
        private set

    val canSearch: Boolean get() = card?.canSearch ?: false

    suspend fun read() {
        store.ask { it.machine() }?.let { card = it }
    }

    /**
     * The first start's own look, until a machine is in hand. The session goes on looking by itself, and
     * tells nobody that it found nothing or that it found several.
     */
    suspend fun lookForFirst() {
        read()
        var seconds = 0
        while (store.connection.address == null) {
            if (store.network == NetworkAccess.Allowed) {
                lookAround()
                if (!canSearch) hasLooked = true
                if (seconds == FIRST_LOOK && !hasLooked && others.isEmpty()) {
                    act(Work.Searching) { it.search() }
                    hasLooked = true
                }
                seconds += 1
            }
            delay(1.seconds)
        }
    }

    /** Reads which machines the session has seen by itself. It takes none of several. */
    fun lookAround() {
        if (work != null) return
        val seen = store.session?.machinesInSight() ?: return
        if (seen.size > 1) others = seen
    }

    fun search() = start(Work.Searching) { it.search() }

    /**
     * Uses the address in the box, and empties the box when somebody answers there. **It waits for a step
     * that is running**, because a search that ended later could move away from this address.
     */
    fun connect() {
        val isWaiting = wanted != null
        wanted = address
        if (isWaiting) return
        store.scope.launch {
            turn.withLock {
                val typed = wanted ?: return@withLock
                wanted = null
                perform(Work.Connecting) { it.connect(typed) }
                val isThere = card?.connection?.online == true || store.hasSongs
                // Unless somebody typed another in the meantime.
                if (isThere && address == typed) address = ""
            }
        }
    }

    fun use(machine: FoundMachine) = start(Work.Connecting) { it.useMachine(machine.address) }

    fun copySongs() = start(Work.Copying) { it.copySongs() }

    /** On the store's scope, because a step goes on when its screen is gone. */
    private fun start(work: Work, step: suspend (SessionInterface) -> MachineAnswer) {
        store.scope.launch { act(work, step) }
    }

    /** Does nothing while another step is running. The buttons are off then. */
    private suspend fun act(work: Work, step: suspend (SessionInterface) -> MachineAnswer) {
        if (!turn.tryLock()) return
        try {
            perform(work, step)
        } finally {
            turn.unlock()
        }
    }

    private suspend fun perform(work: Work, step: suspend (SessionInterface) -> MachineAnswer) {
        this.work = work
        // The first start shows what a step came to, so that only a refusal needs the snackbar.
        val screenTells = !store.hasSongs
        try {
            val answer = store.ask(step) ?: return
            card = answer.card
            others = answer.others
            if (!screenTells || answer.said.tone == Tone.WARN || answer.said.tone == Tone.BAD) store.say(answer.said)
        } finally {
            this.work = null
        }
    }

    private companion object {
        /** How many seconds the session looks by itself before the first start searches. */
        const val FIRST_LOOK = 3
    }
}
