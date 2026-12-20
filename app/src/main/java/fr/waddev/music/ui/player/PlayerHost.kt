package fr.waddev.music.ui.player

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.ViewModelStoreOwner
import androidx.lifecycle.viewmodel.compose.LocalViewModelStoreOwner
import fr.waddev.music.R
import fr.waddev.music.data.settings.CredentialStore
import fr.waddev.music.data.settings.SettingsRepository
import fr.waddev.music.ui.settings.SettingsScreen
import fr.waddev.music.ui.settings.SettingsViewModel
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.playback.PlaybackController
import fr.waddev.music.ui.library.LibraryScreen

@Composable
fun PlayerHost(client: SubsonicClient, playback: PlaybackController,
    credentials: CredentialStore, server: String, onLogout: () -> Unit) {
    val model = remember(client, playback) { PlayerViewModel(playback.state, client) }
    val context = LocalContext.current
    val settings = remember(playback) {
        SettingsViewModel(SettingsRepository(context), credentials, playback::stop)
    }
    // The host owns the model; clear its ViewModelStore on disposal.
    val store = remember(model, settings) { androidx.lifecycle.ViewModelStore().apply {
        put("player", model); put("settings", settings)
    } }
    DisposableEffect(store) { onDispose { store.clear() } }
    val owner = remember(store) { object : ViewModelStoreOwner {
        override val viewModelStore = store
    } }
    val state by playback.state.collectAsState()
    var expanded by remember { mutableStateOf(false) }
    var showSettings by remember { mutableStateOf(false) }
    CompositionLocalProvider(LocalViewModelStoreOwner provides owner, LocalPlaybackController provides playback) {
        Scaffold(bottomBar = {
            Column(Modifier.navigationBarsPadding()) {
                MiniPlayer(state, playback) { expanded = true }
                TextButton(onClick = { showSettings = !showSettings }) { Text(stringResource(R.string.settings)) }
            }
        }) { padding ->
            Box(Modifier.padding(padding)) {
                if (showSettings) SettingsScreen(settings, server, onLogout) { showSettings = false }
                else LibraryScreen(client)
            }
        }
        if (expanded) Dialog(onDismissRequest = { expanded = false },
            properties = DialogProperties(usePlatformDefaultWidth = false)) {
            Surface(Modifier.fillMaxSize()) { NowPlayingScreen(model, playback) { expanded = false } }
        }
    }
}
