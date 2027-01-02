package com.rrgmc.karaokemachine.remotenative.machine

import com.rrgmc.karaokemachine.remotenative.Keys
import com.rrgmc.karaokemachine.remotenative.eventually
import com.rrgmc.karaokemachine.remotenative.onMain
import com.rrgmc.karaokemachine.remotenative.opened
import com.rrgmc.karaokemachine.remotenative.stage.FakeSession
import com.rrgmc.karaokemachine.remotenative.stage.Made
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The notice about a newer release, with its switch and its check. */
class UpdatesTest {
    private val session = FakeSession(Keys)

    @Test
    fun aCheckFindsARelease() = onMain {
        session.updates = Made.updates(newer = false)
        session.checked = { Made.updates() }
        val model = opened(session).updates
        model.read()
        assertNull(model.card?.newer)
        model.check()
        assertTrue(model.isChecking)
        eventually("found") { model.card?.newer?.version == "9.0.0" && !model.isChecking }
    }

    @Test
    fun aSkippedReleaseIsGoneAndTheSwitchStays() = onMain {
        session.updates = Made.updates()
        val model = opened(session).updates
        model.read()
        model.checkDaily(false)
        assertEquals("at once", false, model.card?.automatic)
        eventually("kept") { session.updates?.automatic == false }
        model.skip("9.0.0")
        eventually("skipped") { model.card?.newer == null }
        assertEquals(false, model.card?.automatic)
    }

    @Test
    fun aCheckThatFailsSaysSoAndEnds() = onMain {
        session.updates = Made.updates(newer = false)
        session.checked = { error("no session") }
        val store = opened(session)
        store.updates.read()
        store.updates.check()
        eventually("said") { store.notice != null }
        assertFalse(store.updates.isChecking)
    }

    @Test
    fun anAppFromAStoreHasNothingToSay() = onMain {
        val model = opened(session).updates
        model.read()
        assertNull(model.card)
    }
}
