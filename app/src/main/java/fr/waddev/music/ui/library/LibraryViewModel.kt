package fr.waddev.music.ui.library

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import androidx.paging.PagingData
import androidx.paging.cachedIn
import fr.waddev.music.data.SubsonicRepository
import fr.waddev.music.data.subsonic.Album
import fr.waddev.music.data.subsonic.Artist
import fr.waddev.music.data.subsonic.Playlist
import fr.waddev.music.data.subsonic.Song
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

class LibraryViewModel(private val repository: SubsonicRepository) : ViewModel() {
    val albums: Flow<PagingData<Album>> = repository.albumsPaged().cachedIn(viewModelScope)
    private val songsMutable = MutableStateFlow<List<Song>>(emptyList())
    private val artistsMutable = MutableStateFlow<List<Artist>>(emptyList())
    private val playlistsMutable = MutableStateFlow<List<Playlist>>(emptyList())
    val songs: StateFlow<List<Song>> = songsMutable
    val artists: StateFlow<List<Artist>> = artistsMutable
    val playlists: StateFlow<List<Playlist>> = playlistsMutable

    init {
        viewModelScope.launch { runCatching { repository.allSongsRandom(100) }.onSuccess { songsMutable.value = it } }
        viewModelScope.launch { runCatching { repository.artists() }.onSuccess { artistsMutable.value = it } }
        viewModelScope.launch { runCatching { repository.playlists() }.onSuccess { playlistsMutable.value = it } }
    }
}
