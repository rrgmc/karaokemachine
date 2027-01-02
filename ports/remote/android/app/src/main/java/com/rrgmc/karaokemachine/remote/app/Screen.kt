package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** A tablet, or a phone on its side. */
val isWide: Boolean
    @Composable get() = LocalWindowInfo.current.containerDpSize.width >= 600.dp

/**
 * The screen of a tab. **It has no title bar**: the chosen tab names it already, at the bottom or at the side,
 * and on a phone the rows need the height. [title] is what TalkBack says when the screen comes.
 */
@Composable
fun TabPage(title: String, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) = Column(
    modifier.fillMaxSize().semantics { paneTitle = title }.windowInsetsPadding(WindowInsets.safeDrawing),
    content = content,
)

/** One column that scrolls, no wider than [maxWidth]. */
@Composable
fun ScrollingColumn(maxWidth: Dp, spacing: Dp = 16.dp, content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier
        .fillMaxSize()
        .verticalScroll(rememberScrollState())
        .wrapContentWidth()
        .widthIn(max = maxWidth)
        .fillMaxWidth()
        .padding(16.dp),
    verticalArrangement = Arrangement.spacedBy(spacing),
    horizontalAlignment = Alignment.Start,
    content = content,
)

/**
 * A list no wider than is easy to read, because a title and its buttons are at the two ends of a row. The
 * [content] is told what is free at each side, and keeps it inside itself: a finger scrolls there too.
 */
@Composable
fun ListWidth(content: @Composable (side: Dp) -> Unit) = BoxWithConstraints {
    content(((maxWidth - 840.dp) / 2).coerceAtLeast(0.dp))
}

/** The heading of one part of a screen. */
@Composable
fun SectionTitle(text: String) {
    Text(
        text,
        Modifier.semantics { heading() },
        fontWeight = FontWeight.SemiBold,
        style = MaterialTheme.typography.titleLarge,
    )
}
