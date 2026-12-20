package fr.waddev.music.ui.search

import fr.waddev.music.ui.player.LocalPlaybackController
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import fr.waddev.music.R
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.ui.common.SongRow

@Composable
fun SearchScreen(client: SubsonicClient) {
    val playback = LocalPlaybackController.current
    val model: SearchViewModel = viewModel(factory = object : androidx.lifecycle.ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : androidx.lifecycle.ViewModel> create(modelClass: Class<T>): T = SearchViewModel(client) as T
    })
    var query by remember { mutableStateOf("") }
    val state by model.results.collectAsState()
    Column(Modifier.fillMaxSize().padding(16.dp)) {
        OutlinedTextField(query, { query = it; model.onQuery(it) },
            label = { Text(stringResource(R.string.search)) }, modifier = Modifier.fillMaxWidth())
        when (val current = state) {
            SearchState.Loading -> CircularProgressIndicator()
            is SearchState.Error -> Text(current.message)
            is SearchState.Results -> LazyColumn {
                items(current.value.artists) { Text(it.name, Modifier.padding(12.dp)) }
                items(current.value.albums) { Text(it.name, Modifier.padding(12.dp)) }
                items(current.value.songs) { song ->
                    val artwork = remember(song.id, song.coverArt) { song.coverArt?.let { client.coverUrl(it, 96).toString() } }
                    SongRow(song, artwork) { playback.play(current.value.songs, current.value.songs.indexOf(song)) }
                }
            }
            SearchState.Empty -> Unit
        }
    }
}
