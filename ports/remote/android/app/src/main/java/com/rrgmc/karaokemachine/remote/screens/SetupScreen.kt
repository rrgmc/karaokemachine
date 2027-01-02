package com.rrgmc.karaokemachine.remotenative.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.ScrollingColumn
import com.rrgmc.karaokemachine.remotenative.app.TabPage
import com.rrgmc.karaokemachine.remotenative.favorites.BackupSection
import com.rrgmc.karaokemachine.remotenative.favorites.BackupStack
import com.rrgmc.karaokemachine.remotenative.machine.LanguageSection
import com.rrgmc.karaokemachine.remotenative.machine.LicensesStack
import com.rrgmc.karaokemachine.remotenative.machine.MachineSection
import com.rrgmc.karaokemachine.remotenative.machine.UpdatesSection
import com.rrgmc.karaokemachine.remotenative.machine.VersionLine
import com.rrgmc.karaokemachine.remotenative.sing.AccessSection
import com.rrgmc.karaokemachine.remotenative.sing.SingerSection

/** The machine, the singers, the access code, the backup, the language, newer releases, the version, the licenses and the privacy policy. */
@Composable
fun SetupScreen() = LicensesStack {
    BackupStack {
        TabPage(LocalStore.current.words("tab-setup")) {
            ScrollingColumn(maxWidth = 640.dp, spacing = 28.dp) {
                MachineSection()
                SingerSection()
                AccessSection()
                BackupSection()
                LanguageSection()
                UpdatesSection()
                VersionLine()
            }
        }
    }
}
