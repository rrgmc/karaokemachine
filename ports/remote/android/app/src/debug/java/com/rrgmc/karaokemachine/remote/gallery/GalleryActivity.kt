package com.rrgmc.karaokemachine.remotenative.gallery

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ListItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme

/**
 * Every shared piece on a device. `page` opens one page, and `pictures` saves a picture of each:
 *
 *     adb shell am start -n <app>/.gallery.GalleryActivity --es page Player
 */
class GalleryActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val page = intent.getStringExtra("page")?.let(GalleryPage::valueOf)
        setContent {
            if (intent.getBooleanExtra("pictures", false)) {
                GalleryPictures(onDone = ::finish)
            } else {
                RemoteTheme { Gallery(page) }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Gallery(first: GalleryPage?) {
    var page by rememberSaveable { mutableStateOf(first) }
    // Back from a page that was asked for ends the gallery, as from the list.
    BackHandler(page != null && first == null) { page = null }
    if (page == GalleryPage.Screen) {
        ScreenSample(Modifier.fillMaxSize())
        return
    }
    Scaffold(topBar = { TopAppBar({ Text(page?.name ?: "Gallery") }) }) { inside ->
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(inside).consumeWindowInsets(inside),
        ) {
            page?.Samples() ?: GalleryPage.entries.forEach { entry ->
                ListItem(onClick = { page = entry }) { Text(entry.name) }
            }
        }
    }
}
