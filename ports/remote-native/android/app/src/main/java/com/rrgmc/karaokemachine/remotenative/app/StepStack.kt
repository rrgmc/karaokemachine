package com.rrgmc.karaokemachine.remotenative.app

import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.SeekableTransitionState
import androidx.compose.animation.core.rememberTransition
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.RowScope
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
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.coroutines.cancellation.CancellationException

/** A step and how deep it is, because a step can be in the way twice. */
private data class Place<out Step>(val step: Step?, val depth: Int)

/**
 * Pages that open over each other inside one tab: the [base], and over it the last of the [steps]. The
 * finger that swipes back pulls that page aside, and what is under it is already there.
 */
@Composable
fun <Step : Any> StepStack(
    steps: List<Step>,
    back: () -> Unit,
    base: @Composable () -> Unit,
    page: @Composable (Step) -> Unit,
) {
    val here = Place(steps.lastOrNull(), steps.size)
    val shown = remember { SeekableTransitionState(here) }
    LaunchedEffect(here) { shown.animateTo(here) }
    PredictiveBackHandler(steps.isNotEmpty()) { swipe ->
        val before = Place(steps.getOrNull(steps.size - 2), steps.size - 1)
        try {
            swipe.collect { shown.seekTo(it.progress, before) }
            back()
        } catch (letGo: CancellationException) {
            shown.animateTo(here)
            throw letGo
        }
    }
    // The base is where it was left. A step that was left starts anew.
    val places = rememberSaveableStateHolder()
    rememberTransition(shown, "steps").AnimatedContent(
        Modifier.fillMaxSize(),
        // The page lies on what is under it, which stays where it is.
        transitionSpec = {
            if (targetState.depth > initialState.depth) {
                (slideInHorizontally { it } togetherWith ExitTransition.KeepUntilTransitionsFinished)
                    .apply { targetContentZIndex = targetState.depth.toFloat() }
            } else {
                (EnterTransition.None togetherWith slideOutHorizontally { it })
                    .apply { targetContentZIndex = targetState.depth.toFloat() }
            }
        },
    ) { place ->
        Box(Modifier.fillMaxSize().background(palette.screen)) {
            if (place.step == null) places.SaveableStateProvider("base", base) else page(place.step)
        }
    }
}

/** The mark that leads back from a page. */
@Composable
fun BackButton(back: () -> Unit) {
    val label = LocalStore.current.words("step-back")
    IconButton(back, Modifier.semantics { contentDescription = label }) {
        Mark(R.drawable.icon_left, size = 24.dp)
    }
}

/** One page of a [StepStack]: a title with the way back, and the [content] under it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun StepFrame(
    title: String,
    back: (() -> Unit)?,
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable BoxWithConstraintsScope.() -> Unit,
) {
    Column {
        TopAppBar({ Text(title) }, navigationIcon = { if (back != null) BackButton(back) }, actions = actions)
        BoxWithConstraints(
            Modifier
                .fillMaxSize()
                // The keyboard too, which would cover the box that somebody types in.
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom),
                ),
            content = content,
        )
    }
}

/**
 * One page of a [StepStack]: a title with the way back, and one column that scrolls. The [content] is told
 * how much height is visible at once, for what is of use only as a whole.
 */
@Composable
fun StepScreen(
    title: String,
    back: (() -> Unit)?,
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable ColumnScope.(height: Dp) -> Unit,
) = StepFrame(title, back, actions) {
    val height = maxHeight
    Column(
        Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .wrapContentWidth()
            .widthIn(max = 560.dp)
            .fillMaxWidth()
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
        horizontalAlignment = Alignment.Start,
    ) { content(height) }
}
