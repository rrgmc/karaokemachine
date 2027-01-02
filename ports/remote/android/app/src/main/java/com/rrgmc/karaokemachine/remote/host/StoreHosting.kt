package com.rrgmc.karaokemachine.remotenative.host

import com.rrgmc.karaokemachine.remotenative.app.AppTab
import com.rrgmc.karaokemachine.remotenative.app.RemoteStore
import com.rrgmc.karaokemachine.remotenative.app.SongRecord
import com.rrgmc.karaokemachine.remotenative.core.HostSinger
import com.rrgmc.karaokemachine.remotenative.core.RequestChange
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.SingerChange
import com.rrgmc.karaokemachine.remotenative.core.Tone

// What the host's presses do. Each is answered with the lists that the machine then has.

/** Refuses a request, or lets it into the queue before its singer's turn. */
suspend fun RemoteStore.decide(request: Long, change: RequestChange) {
    val expected = host?.let { lists -> lists.copy(waiting = lists.waiting.filter { it.id != request }) }
    changeEvening(expected) { it.changeRequest(request, change) }
}

suspend fun RemoteStore.changeSinger(singer: Long, change: SingerChange) {
    changeEvening { it.changeSinger(singer, change) }
}

/** Takes a singer from its phone, and says what the guest does next: on the other phone, and not here. */
suspend fun RemoteStore.moveToAnotherPhone(singer: HostSinger) {
    val answer = changeEvening { it.changeSinger(singer.id, SingerChange.Reissue) }
    if (answer != null && answer.said == null) {
        say(Said(Tone.INFO, words("native-singer-moved", "name" to singer.label)))
    }
}

suspend fun RemoteStore.acceptRequests(accepting: Boolean) {
    changeEvening(host?.copy(accepting = accepting)) { it.acceptRequests(accepting) }
}

suspend fun RemoteStore.continueEvening() {
    changeEvening { it.continueEvening() }
}

suspend fun RemoteStore.startNewEvening() {
    changeEvening { it.newEvening() }
}

/** Opens the host's form with a song of the Songs tab in it. */
fun RemoteStore.addForSinger(song: SongRecord) {
    hosting.take(song)
    show(AppTab.Host)
}
