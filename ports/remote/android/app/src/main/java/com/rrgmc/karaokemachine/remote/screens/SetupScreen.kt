package com.rrgmc.karaokemachine.remote.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remote.app.LocalStore
import com.rrgmc.karaokemachine.remote.app.ScrollingColumn
import com.rrgmc.karaokemachine.remote.app.TabPage
import com.rrgmc.karaokemachine.remote.favorites.BackupSection
import com.rrgmc.karaokemachine.remote.favorites.BackupStack
import com.rrgmc.karaokemachine.remote.machine.LanguageSection
import com.rrgmc.karaokemachine.remote.machine.LicensesStack
import com.rrgmc.karaokemachine.remote.machine.MachineSection
import com.rrgmc.karaokemachine.remote.machine.UpdatesSection
import com.rrgmc.karaokemachine.remote.machine.VersionLine
import com.rrgmc.karaokemachine.remote.sing.AccessSection
import com.rrgmc.karaokemachine.remote.sing.SingerSection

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
