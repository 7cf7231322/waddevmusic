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
import fr.waddev.music.data.subsonic.Album
import fr.waddev.music.data.subsonic.Song
import fr.waddev.music.ui.common.Cover
import fr.waddev.music.ui.common.SongRow

@Composable
fun AlbumScreen(repository: SubsonicRepository, id: String, onBack: () -> Unit) {
    val playback = LocalPlaybackController.current
    val detail = remember(id) { mutableStateOf<Pair<Album, List<Song>>?>(null) }
    LaunchedEffect(id) { runCatching { repository.album(id) }.onSuccess { detail.value = it } }
    Column(Modifier.fillMaxSize().padding(16.dp)) {
        Button(onClick = onBack) { Text("←") }
        Text(detail.value?.first?.name.orEmpty())
        Cover(repository.coverUrl(detail.value?.first?.coverArt, 600), 160.dp, detail.value?.first?.name)
        Button(onClick = { playback.play(detail.value?.second.orEmpty()) }, enabled = !detail.value?.second.isNullOrEmpty()) { Text(stringResource(R.string.play_all)) }
        LazyColumn { items(detail.value?.second.orEmpty()) { song ->
            SongRow(song, repository.coverUrl(song.coverArt)) {
                val songs = detail.value?.second.orEmpty()
                playback.play(songs, songs.indexOf(song))
            }
        } }
    }
}
