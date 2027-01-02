package com.rrgmc.karaokemachine.remotenative.gallery

import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

/**
 * Every shared piece with its samples.
 *
 * **A new piece gets an entry here**, and then the pictures and the accessibility test include it.
 * `inset` is false for a piece that brings its own margin, as a row does.
 */
internal enum class GalleryPage(val inset: Boolean = true, val samples: @Composable () -> Unit) {
    Buttons(samples = { ButtonSamples() }),
    Songs(inset = false, { SongRowSamples() }),
    Queue(inset = false, { QueueRowSamples() }),
    Names(inset = false, { NameRowSamples() }),
    Filters(samples = { FilterSamples() }),
    Search(samples = { SearchSamples() }),
    Banners(samples = { BannerSamples() }),
    Player(samples = { PlayerSamples() }),
    Transport(samples = { MiniTransportSamples() }),
    Bar(inset = false, { PlayerBarSamples() }),
    States(samples = { StateSamples() }),
    Qr(samples = { QrSamples() }),
    Folders(samples = { FolderPickerSamples() }),
    Steps(samples = { StepSamples() }),
    Camera(samples = { CameraSamples() }),
    Screen(inset = false, { ScreenSample(Modifier.height(760.dp)) }),
}
