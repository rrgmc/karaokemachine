package com.rrgmc.karaokemachine.remotenative.app

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LargeTopAppBar
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.theme.palette

/** A tablet, or a phone on its side. */
val isWide: Boolean
    @Composable get() = LocalWindowInfo.current.containerDpSize.width >= 600.dp

/**
 * A screen with a title: large on a phone, where it folds as the screen scrolls. On a tablet it stands
 * over the column, which is in the middle there.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TitledScreen(title: String, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    val isWide = isWide
    val scroll =
        if (isWide) TopAppBarDefaults.pinnedScrollBehavior() else TopAppBarDefaults.exitUntilCollapsedScrollBehavior()
    // The strip above it does not change its color, so neither does the bar.
    val colors = TopAppBarDefaults.topAppBarColors(scrolledContainerColor = palette.screen)
    Column(modifier.fillMaxSize().nestedScroll(scroll.nestedScrollConnection)) {
        if (isWide) {
            CenterAlignedTopAppBar({ Text(title) }, scrollBehavior = scroll, colors = colors)
        } else {
            LargeTopAppBar({ Text(title) }, scrollBehavior = scroll, colors = colors)
        }
        Column(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom),
                ),
        ) { content() }
    }
}

/** A [TitledScreen] whose content is one column that scrolls, no wider than [maxWidth]. */
@Composable
fun ColumnScreen(title: String, maxWidth: Dp, spacing: Dp = 16.dp, content: @Composable ColumnScope.() -> Unit) {
    TitledScreen(title) {
        Column(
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
    }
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

/** A tab whose screen is not built yet. */
@Composable
fun NotReadyScreen(tab: AppTab) {
    val words = LocalStore.current.words
    ColumnScreen(tab.title(words), maxWidth = 560.dp) {
        EmptyState(tab.icon, words("native-not-ready"), hint = words("native-not-ready-hint"))
    }
}
