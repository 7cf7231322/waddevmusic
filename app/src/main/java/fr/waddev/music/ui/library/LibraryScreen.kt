package fr.waddev.music.ui.library

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Tab
import androidx.compose.material3.TabRow
import androidx.compose.material3.Text
import fr.waddev.music.ui.player.LocalPlaybackController
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.paging.compose.collectAsLazyPagingItems
import fr.waddev.music.R
import fr.waddev.music.data.SubsonicRepository
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.ui.common.artistLabel
import fr.waddev.music.ui.common.Cover
import fr.waddev.music.ui.common.SongRow
import fr.waddev.music.ui.detail.AlbumScreen
import fr.waddev.music.ui.detail.ArtistScreen
import fr.waddev.music.ui.detail.PlaylistScreen
import fr.waddev.music.ui.search.SearchScreen

@Composable
fun LibraryScreen(client: SubsonicClient) {
    val playback = LocalPlaybackController.current
    val repository = remember(client) { SubsonicRepository(client) }
    val model: LibraryViewModel = viewModel(factory = object : androidx.lifecycle.ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : androidx.lifecycle.ViewModel> create(modelClass: Class<T>): T = LibraryViewModel(repository) as T
    })
    var tab by remember { mutableIntStateOf(0) }
    var detail by remember { mutableStateOf<Pair<Int, String>?>(null) }
    if (detail != null) {
        when (detail!!.first) {
            1 -> AlbumScreen(repository, detail!!.second) { detail = null }
            2 -> ArtistScreen(repository, detail!!.second) { detail = null }
            3 -> PlaylistScreen(repository, detail!!.second) { detail = null }
        }
        return
    }
    Column(Modifier.fillMaxSize()) {
        val labels = listOf(R.string.songs, R.string.albums, R.string.artists, R.string.playlists, R.string.search)
        TabRow(selectedTabIndex = tab) {
            labels.forEachIndexed { index, label ->
                Tab(selected = tab == index, onClick = { tab = index }, text = { Text(stringResource(label)) })
            }
        }
        when (tab) {
            0 -> { val songs by model.songs.collectAsState(); LazyColumn { items(songs) { song ->
                SongRow(song, repository.coverUrl(song.coverArt)) { playback.play(songs, songs.indexOf(song)) }
            } } }
            1 -> { val albums = model.albums.collectAsLazyPagingItems(); LazyColumn {
                items(albums.itemCount) { index -> albums[index]?.let { album ->
                    val artwork = remember(album.id) { album.coverArt?.let { client.coverUrl(it, 96).toString() } }
                    Row(Modifier.fillMaxWidth().clickable { detail = 1 to album.id }.padding(12.dp)) {
                        Cover(artwork, 48.dp, album.name)
                        Text("${album.name} · ${artistLabel(album.artist)}", Modifier.padding(12.dp))
                    }
                } }
            } }
            2 -> { val artists by model.artists.collectAsState(); LazyColumn { items(artists) { artist ->
                Row(Modifier.fillMaxWidth().clickable { detail = 2 to artist.id }.padding(12.dp)) {
                    Cover(repository.coverUrl(artist.coverArt), 48.dp, artist.name)
                    Text(artist.name, Modifier.padding(12.dp))
                }
            } } }
            3 -> { val playlists by model.playlists.collectAsState(); LazyColumn { items(playlists) { playlist ->
                Row(Modifier.fillMaxWidth().clickable { detail = 3 to playlist.id }.padding(12.dp)) {
                    Cover(repository.coverUrl(playlist.coverArt), 48.dp, playlist.name)
                    Text(playlist.name, Modifier.padding(12.dp))
                }
            } } }
            4 -> SearchScreen(client)
        }
    }
}
