package com.rrgmc.karaokemachine.remotenative.pieces

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlin.math.floor

/** The squares of a QR code. The Rust core makes them, because it chooses how a folder is packed. */
data class QrCode(
    /** How many squares a side has, without the border. */
    val side: Int,
    /** Row by row from the top left, `side * side` of them. `true` is dark. */
    val squares: List<Boolean>,
)

/** The white border that a reader needs, in squares. The standard asks for four. */
private const val BORDER = 4

/**
 * A code for another device's camera. **Black on white in the dark set too**: a code is dark on light,
 * and many readers find no other kind. [label] is what TalkBack says, such as `Code for Duets`.
 */
@Composable
fun QrCard(code: QrCode, label: String, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth(), Alignment.Center) {
        Surface(
            Modifier
                .widthIn(max = 352.dp)
                .aspectRatio(1f)
                .semantics {
                    contentDescription = label
                    role = Role.Image
                },
            shape = MaterialTheme.shapes.medium,
            color = Color.White,
            border = BorderStroke(1.dp, palette.divider),
        ) {
            Canvas(Modifier.fillMaxSize()) {
                // Whole pixels, or a dense code gets lines between its squares.
                val square = floor(size.width / (code.side + 2 * BORDER))
                val edge = floor((size.width - square * code.side) / 2)
                code.squares.forEachIndexed { index, isDark ->
                    if (isDark) {
                        drawRect(
                            Color.Black,
                            Offset(edge + index % code.side * square, edge + index / code.side * square),
                            Size(square, square),
                        )
                    }
                }
            }
        }
    }
}
