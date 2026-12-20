package fr.waddev.music.data

import androidx.paging.Pager
import androidx.paging.PagingConfig
import androidx.paging.PagingSource
import androidx.paging.PagingState
import androidx.paging.PagingData
import fr.waddev.music.data.subsonic.Album
import fr.waddev.music.data.subsonic.Artist
import fr.waddev.music.data.subsonic.Playlist
import fr.waddev.music.data.subsonic.SearchResult
import fr.waddev.music.data.subsonic.Song
import fr.waddev.music.data.subsonic.SubsonicClient
import kotlinx.coroutines.flow.Flow

class SubsonicRepository(private val client: SubsonicClient) {
    private val coverUrls = java.util.concurrent.ConcurrentHashMap<Pair<String, Int>, String>()
    fun coverUrl(id: String?, size: Int = 96): String? =
        id?.takeIf { it.isNotBlank() }?.let { key ->
            coverUrls.getOrPut(key to size) { client.coverUrl(key, size).toString() }
        }

    fun albumsPaged(): Flow<PagingData<Album>> = Pager(
        PagingConfig(pageSize = 50, initialLoadSize = 50, enablePlaceholders = false),
    ) { object : PagingSource<Int, Album>() {
        override suspend fun load(params: LoadParams<Int>): LoadResult<Int, Album> {
            val offset = params.key ?: 0
            return try {
                val items = client.albums("alphabeticalByName", offset, 50)
                LoadResult.Page(items, if (offset == 0) null else offset - 50,
                    if (items.size < 50) null else offset + 50)
            } catch (e: Exception) { LoadResult.Error(e) }
        }
        override fun getRefreshKey(state: PagingState<Int, Album>): Int? =
            state.anchorPosition?.let { position -> state.closestPageToPosition(position)?.prevKey?.plus(50) }
    } }.flow

    suspend fun allSongsRandom(size: Int): List<Song> = client.randomSongs(size)
    suspend fun artists(): List<Artist> = client.artists()
    suspend fun artist(id: String): List<Album> = client.artist(id)
    suspend fun album(id: String): Pair<Album, List<Song>> = client.album(id)
    suspend fun playlists(): List<Playlist> = client.playlists()
    suspend fun playlist(id: String): List<Song> = client.playlist(id)
    suspend fun search(query: String): SearchResult = client.search(query)
}
