package com.rrgmc.karaokemachine.remotenative.machine

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.LocalStore
import com.rrgmc.karaokemachine.remotenative.app.StepFrame
import com.rrgmc.karaokemachine.remotenative.app.StepStack
import com.rrgmc.karaokemachine.remotenative.core.License
import com.rrgmc.karaokemachine.remotenative.core.licenses
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.TouchTarget
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** The pages with the licenses of what is in the app. They outlive a rotation. */
@Stable
class LicensesModel {
    sealed interface Step {
        data object Every : Step
        data class One(val license: License) : Step
    }

    /** The way to the page on the screen, inside Setup. */
    var steps by mutableStateOf(emptyList<Step>())
        private set
    var licenses by mutableStateOf(emptyList<License>())
        private set

    fun open() {
        steps = listOf(Step.Every)
    }

    fun open(license: License) {
        steps = listOf(Step.Every, Step.One(license))
    }

    fun back() {
        steps = steps.dropLast(1)
    }

    /** They are in the library, so this needs no session and no network. */
    suspend fun read() {
        if (licenses.isEmpty()) licenses = withContext(Dispatchers.Default) { licenses() }
    }
}

/** The Setup tab with the licenses, which open over it. */
@Composable
fun LicensesStack(setup: @Composable () -> Unit) {
    val store = LocalStore.current
    val model = store.licenses
    val title = store.words("licenses-link")
    StepStack(model.steps, model::back, setup) { step ->
        StepFrame(title, model::back) {
            when (step) {
                LicensesModel.Step.Every -> Names(model)
                is LicensesModel.Step.One -> OneLicense(step.license)
            }
        }
    }
}

@Composable
private fun Names(model: LicensesModel) {
    val about = LocalStore.current.words("native-licenses-about")
    LaunchedEffect(Unit) { model.read() }
    Lines {
        item {
            Text(
                about,
                Modifier.padding(bottom = 8.dp),
                color = palette.textDim,
                style = MaterialTheme.typography.bodyMedium,
            )
        }
        items(model.licenses) { license ->
            Row(
                Modifier
                    .fillMaxWidth()
                    .clickable(role = Role.Button) { model.open(license) }
                    .heightIn(min = TouchTarget)
                    .padding(vertical = 8.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(license.title, Modifier.weight(1f))
                Mark(R.drawable.icon_right, size = 16.dp, tint = palette.textDim)
            }
            RowLine()
        }
    }
}

@Composable
private fun OneLicense(license: License) {
    val paragraphs = remember(license) { license.text.split("\n\n") }
    Lines {
        item {
            Text(
                license.names ?: license.title,
                Modifier.padding(bottom = 16.dp).semantics { heading() },
                fontWeight = FontWeight.SemiBold,
                style = MaterialTheme.typography.titleMedium,
            )
        }
        items(paragraphs) { Text(it, Modifier.padding(bottom = 12.dp), style = MaterialTheme.typography.bodyMedium) }
    }
}

/** A list in a column as wide as the other pages over Setup, which scrolls from edge to edge. */
@Composable
private fun Lines(content: LazyListScope.() -> Unit) = Box(Modifier.fillMaxSize(), Alignment.TopCenter) {
    LazyColumn(Modifier.widthIn(max = 560.dp).fillMaxWidth(), contentPadding = PaddingValues(16.dp), content = content)
}
