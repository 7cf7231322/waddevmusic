package fr.waddev.music.data.subsonic

import kotlinx.serialization.Serializable

@Serializable
data class Song(
    val id: String, val title: String, val artist: String? = null,
    val album: String? = null, val albumId: String? = null,
    val artistId: String? = null, val duration: Int? = null,
    val coverArt: String? = null, val track: Int? = null,
    val year: Int? = null, val starred: String? = null,
    val suffix: String? = null, val bitRate: Int? = null,
)

@Serializable
data class Album(
    val id: String, val name: String, val artist: String? = null,
    val coverArt: String? = null, val songCount: Int? = null,
    val year: Int? = null,
)

@Serializable
data class Artist(
    val id: String, val name: String, val coverArt: String? = null,
    val albumCount: Int? = null,
)

@Serializable
data class Playlist(
    val id: String, val name: String, val songCount: Int,
    val coverArt: String? = null,
)

data class SearchResult(
    val artists: List<Artist>, val albums: List<Album>, val songs: List<Song>,
)
