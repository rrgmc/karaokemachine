package com.rrgmc.karaokemachine.remotenative.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.ColumnScreen
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.favorites.BackupSection
import com.rrgmc.karaokemachine.remotenative.favorites.BackupStack
import com.rrgmc.karaokemachine.remotenative.machine.LanguageSection
import com.rrgmc.karaokemachine.remotenative.machine.MachineSection
import com.rrgmc.karaokemachine.remotenative.machine.PackagesSection
import com.rrgmc.karaokemachine.remotenative.machine.VersionLine
import com.rrgmc.karaokemachine.remotenative.sing.AccessSection
import com.rrgmc.karaokemachine.remotenative.sing.SingerSection

/** The machine, the singers, the access code, the packages, the backup, the language and the version. */
@Composable
fun SetupScreen() = BackupStack {
    ColumnScreen(LocalStore.current.words("tab-setup"), maxWidth = 640.dp, spacing = 28.dp) {
        MachineSection()
        SingerSection()
        AccessSection()
        PackagesSection()
        BackupSection()
        LanguageSection()
        VersionLine()
    }
}
