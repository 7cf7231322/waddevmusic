package fr.waddev.music.ui.detail

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fr.waddev.music.data.SubsonicRepository
import fr.waddev.music.data.subsonic.Album

@Composable
fun ArtistScreen(repository: SubsonicRepository, id: String, onBack: () -> Unit) {
    val albums = remember(id) { mutableStateOf<List<Album>>(emptyList()) }
    val selected = remember { mutableStateOf<String?>(null) }
    if (selected.value != null) { AlbumScreen(repository, selected.value!!) { selected.value = null }; return }
    LaunchedEffect(id) { runCatching { repository.artist(id) }.onSuccess { albums.value = it } }
    Column(Modifier.fillMaxSize().padding(16.dp)) {
        Button(onClick = onBack) { Text("←") }
        LazyColumn { items(albums.value) { album ->
            Text(album.name, Modifier.clickable { selected.value = album.id }.padding(12.dp))
        } }
    }
}
