package fr.waddev.music.ui.detail

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import fr.waddev.music.ui.player.LocalPlaybackController
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fr.waddev.music.R
import fr.waddev.music.data.SubsonicRepository
import fr.waddev.music.data.subsonic.Song
import fr.waddev.music.ui.common.SongRow

@Composable
fun PlaylistScreen(repository: SubsonicRepository, id: String, onBack: () -> Unit) {
    val playback = LocalPlaybackController.current
    val songs = remember(id) { mutableStateOf<List<Song>>(emptyList()) }
    LaunchedEffect(id) { runCatching { repository.playlist(id) }.onSuccess { songs.value = it } }
    Column(Modifier.fillMaxSize().padding(16.dp)) {
        Button(onClick = onBack) { Text("←") }
        Button(onClick = { playback.play(songs.value) }, enabled = songs.value.isNotEmpty()) { Text(stringResource(R.string.play_all)) }
        LazyColumn { items(songs.value) { song ->
            SongRow(song, repository.coverUrl(song.coverArt)) {
                playback.play(songs.value, songs.value.indexOf(song))
            }
        } }
    }
}
