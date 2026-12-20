package fr.waddev.music.playback

import fr.waddev.music.data.subsonic.Song

// Pure JVM metadata, independently testable before touching Android / Media3.
data class SongMetadata(val id: String, val title: String, val artist: String,
    val album: String, val coverArt: String?, val durationMs: Long)

fun Song.playbackMetadata() = SongMetadata(id, title, artist.orEmpty(), album.orEmpty(),
    coverArt?.takeIf { it.isNotBlank() }, (duration?.toLong() ?: 0).coerceAtLeast(0) * 1000)
