package com.rrgmc.karaokemachine.remotenative

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import com.rrgmc.karaokemachine.remotenative.theme.RemoteTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            RemoteTheme {
                // The screens go here with the Rust core. Until then only the gallery shows something.
                Surface(Modifier.fillMaxSize()) {}
            }
        }
    }
}
