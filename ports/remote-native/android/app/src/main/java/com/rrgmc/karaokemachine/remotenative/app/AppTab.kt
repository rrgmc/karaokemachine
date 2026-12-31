package com.rrgmc.karaokemachine.remotenative.app

import androidx.annotation.DrawableRes
import com.rrgmc.karaokemachine.remotenative.R

/** The tabs, in the order of the bar. `RemoteStore.tabs` says which of them this phone shows. */
enum class AppTab(@param:DrawableRes val icon: Int) {
    Songs(R.drawable.icon_search),
    Now(R.drawable.icon_note),
    Queue(R.drawable.icon_queue),
    Host(R.drawable.icon_checklist),
    Setup(R.drawable.icon_gear);

    fun title(words: Wording): String = when (this) {
        Songs -> words("tab-songs")
        Now -> words("tab-now")
        Queue -> words("tab-queue")
        Host -> words("tab-host")
        Setup -> words("tab-setup")
    }
}
