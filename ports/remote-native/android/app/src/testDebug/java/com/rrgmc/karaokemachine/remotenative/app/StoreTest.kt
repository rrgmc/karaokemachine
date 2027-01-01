package com.rrgmc.karaokemachine.remotenative.app

import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.closedStore
import com.rrgmc.karaokemachine.remotenative.core.AccessLevel
import com.rrgmc.karaokemachine.remotenative.core.AccessState
import com.rrgmc.karaokemachine.remotenative.core.BrowseMode
import com.rrgmc.karaokemachine.remotenative.core.CopyProgress
import com.rrgmc.karaokemachine.remotenative.core.FaultKind
import com.rrgmc.karaokemachine.remotenative.core.Said
import com.rrgmc.karaokemachine.remotenative.core.SessionException
import com.rrgmc.karaokemachine.remotenative.core.Tone
import com.rrgmc.karaokemachine.remotenative.core.Update
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.pieces.MachineGap
import com.rrgmc.karaokemachine.remotenative.pieces.Notice
import com.rrgmc.karaokemachine.remotenative.pieces.RowAnswer
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import com.rrgmc.karaokemachine.remotenative.stage.now
import com.rrgmc.karaokemachine.remotenative.stage.queue
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.delay
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The store, told things by a session that the test writes. */
class StoreTest {
    private val session = FakeSession(Keys)

    @Test
    fun theFirstStartEndsWhenTheSongsAreThere() = onMain {
        val store = opened(session)
        assertFalse(store.hasSongs)
        session.tell(Update.Copying(CopyProgress.Songs(10, 20)))
        assertFalse(store.hasSongs)
        session.tell(Update.Copying(CopyProgress.Done(20, true)))
        assertTrue(store.hasSongs)
        assertEquals(1, store.songsVersion)
        session.tell(Update.Copying(CopyProgress.Done(20, false)))
        assertEquals("the same songs are not read again", 1, store.songsVersion)
    }

    @Test
    fun aListOnTheDeviceNeedsNoMachine() = onMain {
        session.isCopied = true
        assertTrue(opened(session).hasSongs)
    }

    @Test
    fun theExtraButtonsAreAsThePhoneRemembersThem() = onMain {
        val store = opened(session)
        assertFalse("none on a new phone", store.showsExtras)
        store.showExtras(true)
        assertTrue(store.showsExtras)
        eventually("the phone keeps it") { session.showsExtras }
        assertTrue("and has it when the app opens again", opened(session).showsExtras)
    }

    @Test
    fun aSessionThatDoesNotOpenSaysWhy() = onMain {
        val store = closedStore()
        store.open { throw SessionException.Failed(FaultKind.BROKEN, Said(Tone.BAD, "No room.")) }
        assertEquals(RemoteStore.Phase.Failed("No room."), store.phase)
        assertFalse("it may be tried again", store.isOpening)
        store.open { session }
        assertEquals(RemoteStore.Phase.Open, store.phase)
    }

    @Test
    fun aShortSilenceShowsNothing() = onMain {
        val store = opened(session, RemoteStore.Waits(trying = 80.milliseconds))
        session.tell(Update.Connection(Made.gone))
        session.tell(Update.Connection(Made.home))
        delay(160)
        assertNull(store.gap)
    }

    @Test
    fun aMachineThatIsGoneIsReportedAndThenQuiet() = onMain {
        val store = opened(session, RemoteStore.Waits(trying = 20.milliseconds, lost = 60.milliseconds))
        session.tell(Update.Connection(Made.gone))
        eventually("reported") {
            store.gap == MachineGap.Lost("banner-unreachable", "banner-retrying Living Room")
        }
        eventually("quiet") { store.gap == MachineGap.Trying("reconnecting") }
        session.tell(Update.Connection(Made.home))
        assertNull(store.gap)
    }

    @Test
    fun comingBackHidesAnOldReportAndTriesAgain() = onMain {
        val store = opened(session, RemoteStore.Waits(trying = 20.milliseconds))
        session.tell(Update.Connection(Made.gone))
        eventually("a report") { store.gap != null }
        store.resume()
        assertNotNull("a rotation is no coming back", store.gap)
        store.leave()
        store.resume()
        assertNull(store.gap)
        assertEquals(1, session.resumes)
        eventually("the report again, for the machine is still away") { store.gap != null }
    }

    @Test
    fun aNoticeGoesWhenItWasShownAndNoOther() = onMain {
        val store = opened()
        store.say(Said(Tone.GOOD, "one"))
        val first = store.noticeCount
        store.say(Said(Tone.BAD, "two"))
        store.noticeShown(first)
        assertEquals(Notice("two", Notice.Level.Alert), store.notice)
        store.noticeShown(store.noticeCount)
        assertNull(store.notice)
    }

    @Test
    fun aBadgeStaysOnItsRowAndGoes() = onMain {
        val store = opened(waits = RemoteStore.Waits(badge = 30.milliseconds))
        store.mark(1001, RowAnswer("queued"))
        assertNotNull(store.badges[1001])
        assertNull(store.badges[1002])
        eventually("gone") { store.badges.isEmpty() }
    }

    @Test
    fun aFailedCallIsSaid() = onMain {
        val store = opened()
        val answer = store.ask<Int> {
            throw SessionException.Failed(FaultKind.QUEUE_FULL, Said(Tone.BAD, "The queue is full."))
        }
        assertNull(answer)
        assertEquals("The queue is full.", store.notice?.text)
    }

    @Test
    fun theHostTabFollowsTheAccessLevel() = onMain {
        val store = opened(session)
        assertEquals(listOf(AppTab.Songs, AppTab.Now, AppTab.Queue, AppTab.Setup), store.tabs)
        store.show(AppTab.Host)
        assertEquals("no tab that this phone does not have", AppTab.Songs, store.tab)
        session.tell(Update.Access(access(runsTheNight = true)))
        assertEquals(AppTab.entries, store.tabs)
        store.show(AppTab.Host)
        assertEquals(AppTab.Host, store.tab)
        session.tell(Update.Access(access(runsTheNight = false)))
        assertEquals("a tab that is gone is left", AppTab.Songs, store.tab)
    }

    @Test
    fun theHostTabIsThereAgainAfterAndroidEndedTheApp() = onMain {
        val store = opened(session)
        store.restore(AppTab.Host)
        assertEquals("nobody said yet who may use it", AppTab.Host, store.tab)
        assertTrue(AppTab.Host in store.tabs)
        session.tell(Update.Access(access(runsTheNight = true)))
        assertEquals(AppTab.Host, store.tab)
    }

    @Test
    fun aHostTabThatIsBackIsLeftWhenTheMachineRefusesIt() = onMain {
        val store = opened(session)
        store.restore(AppTab.Host)
        session.tell(Update.Access(access(runsTheNight = false)))
        assertEquals(AppTab.Songs, store.tab)
        assertFalse(AppTab.Host in store.tabs)
    }

    @Test
    fun aMachineThatIsAwayKeepsWhatItOffered() = onMain {
        val store = opened(session, RemoteStore.Waits(trying = 60.milliseconds))
        session.tell(Update.Connection(Made.gone))
        session.tell(Update.Access(access(runsTheNight = false).copy(remembered = true)))
        assertTrue("also before any machine answered", store.offers.askForSongs)

        session.tell(Update.Connection(Made.home))
        session.tell(Update.Now(Made.now()))
        session.tell(Update.Access(access(runsTheNight = true)))
        assertEquals(null, store.awayReason)
        store.show(AppTab.Host)
        session.tell(Update.Connection(Made.gone))
        session.tell(Update.Now(Made.now().copy(online = false)))
        session.tell(Update.Access(access(runsTheNight = true).copy(remembered = true)))
        assertEquals("a short gap changes nothing", null, store.awayReason)
        assertEquals("what the machine said counts until it is reported gone", false, store.access?.remembered)
        eventually("the reason") { store.awayReason == "banner-unreachable" }
        assertEquals("the host's tab stays", AppTab.Host, store.tab)
        assertTrue(store.offers.runTheNight)

        session.tell(Update.Connection(Made.home))
        session.tell(Update.Now(Made.now()))
        assertEquals(null, store.awayReason)
    }

    @Test
    fun theSidebarHasTheListsAndTheScreens() {
        assertEquals(
            BrowseMode.entries.map { SidebarEntry.Songs(it) } +
                listOf(AppTab.Now, AppTab.Queue, AppTab.Host, AppTab.Setup).map { SidebarEntry.Screen(it) },
            SidebarEntry.of(AppTab.entries),
        )
        assertEquals(SidebarEntry.Songs(BrowseMode.ARTISTS), SidebarEntry.shown(AppTab.Songs, BrowseMode.ARTISTS))
        assertEquals(SidebarEntry.Screen(AppTab.Now), SidebarEntry.shown(AppTab.Now, BrowseMode.SONGS))
    }

    @Test
    fun anotherListIsAnotherScreen() = onMain {
        val store = opened(session)
        store.show(BrowseMode.ARTISTS)
        assertEquals(1, session.opens)
        assertEquals(BrowseMode.ARTISTS, store.songs.list.mode)
        store.show(AppTab.Setup)
        store.show(BrowseMode.FAVORITES)
        assertEquals(AppTab.Songs, store.tab)
        assertEquals(3, session.opens)
    }

    @Test
    fun theQueueIsNotCountedWhileTheMachineIsAway() = onMain {
        val store = opened(session, RemoteStore.Waits(trying = 20.milliseconds))
        session.tell(Update.Connection(Made.home))
        session.tell(Update.Now(Made.now()))
        session.tell(Update.Queue(Made.queue("One", "Two")))
        assertEquals(2, store.queueCount)
        session.tell(Update.Connection(Made.gone))
        eventually("the count goes with the queue") { store.queueCount == 0 }
    }

    @Test
    fun anotherLanguageReadsTheListsAgain() = onMain {
        val store = opened(session)
        val lists = store.songsVersion
        store.setLanguage("pt-BR")
        assertEquals("pt-BR", session.language)
        assertTrue(store.songsVersion > lists)
    }

    @Test
    fun aRefusedNetworkIsSaidAndAnAllowedOneIsTriedAtOnce() = onMain {
        val store = opened(session, RemoteStore.Waits(trying = 20.milliseconds))
        store.networkIs(NetworkAccess.Refused)
        assertTrue(store.isNetworkDenied)
        session.tell(Update.Connection(Made.gone))
        eventually("the reason") { store.gap == MachineGap.Lost("native-network-denied") }
        store.networkIs(NetworkAccess.Allowed)
        assertFalse(store.isNetworkDenied)
        assertEquals(1, session.resumes)
    }

    private fun access(runsTheNight: Boolean) = AccessState(
        if (runsTheNight) AccessLevel.HOST else AccessLevel.REQUEST,
        "",
        AccessLevel.REQUEST,
        NoOffers.copy(askForSongs = true, runTheNight = runsTheNight),
        true,
    )
}
