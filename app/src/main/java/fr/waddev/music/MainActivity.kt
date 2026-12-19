package fr.waddev.music

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import fr.waddev.music.data.settings.EncryptedCredentialStore
import fr.waddev.music.ui.AppNav

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val store = EncryptedCredentialStore(this)
        setContent { WaddevMusicApp(store) }
    }
}

@Composable
private fun WaddevMusicApp(store: EncryptedCredentialStore) {
    MaterialTheme {
        Surface { AppNav(store) }
    }
}
