package com.rrgmc.karaokemachine.remotenative.stage

import com.rrgmc.karaokemachine.remotenative.MainActivity
import com.rrgmc.karaokemachine.remotenative.core.SessionConfig

/**
 * The real app, with a machine to use and a folder of its own, so that a try leaves the app's own data
 * alone. Inside the emulator, this computer is `10.0.2.2`:
 *
 *     adb shell am start -n <app>/.stage.TryActivity --es machine 10.0.2.2:<port> --es folder <name>
 *
 * The process keeps the session that it opened first, so stop the app before another folder.
 */
class TryActivity : MainActivity() {
    override val config: SessionConfig
        get() = super.config.let { standard ->
            standard.copy(
                dataFolder = intent.getStringExtra("folder")?.let { cacheDir.resolve(it).path } ?: standard.dataFolder,
                machine = intent.getStringExtra("machine"),
            )
        }
}
