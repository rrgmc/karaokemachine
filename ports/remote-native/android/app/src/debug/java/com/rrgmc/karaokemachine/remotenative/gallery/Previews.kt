package com.rrgmc.karaokemachine.remotenative.gallery

import android.content.res.Configuration
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme

/** The three looks that every piece is checked in. */
@Preview(name = "Light")
@Preview(name = "Dark", uiMode = Configuration.UI_MODE_NIGHT_YES)
@Preview(name = "Largest text", fontScale = 2f)
private annotation class Looks

@Preview(name = "Wide, light", widthDp = 1000)
@Preview(name = "Wide, dark", widthDp = 1000, uiMode = Configuration.UI_MODE_NIGHT_YES)
private annotation class WideLooks

/** A page's samples, on the app's ground. */
@Composable
internal fun GalleryPage.Samples(modifier: Modifier = Modifier) {
    Surface(modifier) {
        Box(if (inset) Modifier.padding(16.dp) else Modifier) { samples() }
    }
}

@Composable
private fun Page(page: GalleryPage) = RemoteTheme { page.Samples() }

@Looks @Composable
private fun ButtonsPreview() = Page(GalleryPage.Buttons)

@Looks @Composable
private fun SongsPreview() = Page(GalleryPage.Songs)

@Looks @Composable
private fun QueuePreview() = Page(GalleryPage.Queue)

@Looks @Composable
private fun NamesPreview() = Page(GalleryPage.Names)

@Looks @Composable
private fun FiltersPreview() = Page(GalleryPage.Filters)

@Looks @Composable
private fun BannersPreview() = Page(GalleryPage.Banners)

@Looks @Composable
private fun PlayerPreview() = Page(GalleryPage.Player)

@Looks @Composable
private fun TransportPreview() = Page(GalleryPage.Transport)

@Looks @WideLooks @Composable
private fun BarPreview() = Page(GalleryPage.Bar)

@Looks @Composable
private fun StatesPreview() = Page(GalleryPage.States)

@Looks @Composable
private fun QrPreview() = Page(GalleryPage.Qr)

@Looks @Composable
private fun FoldersPreview() = Page(GalleryPage.Folders)

@Looks @Composable
private fun StepsPreview() = Page(GalleryPage.Steps)

@Looks @Composable
private fun CameraPreview() = Page(GalleryPage.Camera)

@Looks @Composable
private fun ScreenPreview() = Page(GalleryPage.Screen)
