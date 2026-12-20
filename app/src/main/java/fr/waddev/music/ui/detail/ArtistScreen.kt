package fr.waddev.music.ui.detail

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import fr.waddev.music.ui.player.LocalPlaybackController
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.CancellationException
import androidx.compose.ui.res.stringResource
import fr.waddev.music.R
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fr.waddev.music.data.SubsonicRepository
import fr.waddev.music.data.subsonic.Album
import fr.waddev.music.ui.common.Cover

@Composable
fun ArtistScreen(repository: SubsonicRepository, id: String, onBack: () -> Unit) {
    val playback = LocalPlaybackController.current
    val scope = rememberCoroutineScope()
    val loading = remember { mutableStateOf(false) }
    val failed = remember { mutableStateOf(false) }
    val albums = remember(id) { mutableStateOf<List<Album>>(emptyList()) }
    val selected = remember { mutableStateOf<String?>(null) }
    if (selected.value != null) { AlbumScreen(repository, selected.value!!) { selected.value = null }; return }
    LaunchedEffect(id) { runCatching { repository.artist(id) }.onSuccess { albums.value = it } }
    Column(Modifier.fillMaxSize().padding(16.dp)) {
        Button(onClick = onBack) { Text("←") }
        Button(onClick = {
            loading.value = true
            failed.value = false
            scope.launch {
                try { playback.play(albums.value.flatMap { repository.album(it.id).second }) }
                catch (e: CancellationException) { throw e }
                catch (_: Exception) { failed.value = true }
                finally { loading.value = false }
            }
        }, enabled = albums.value.isNotEmpty() && !loading.value) { Text(stringResource(R.string.play_all)) }
        if (failed.value) Text(stringResource(R.string.playback_error))
        LazyColumn { items(albums.value) { album ->
            Row(Modifier.clickable { selected.value = album.id }.padding(12.dp)) {
                Cover(repository.coverUrl(album.coverArt), 48.dp, album.name)
                Text(album.name, Modifier.padding(12.dp))
            }
        } }
    }
}
