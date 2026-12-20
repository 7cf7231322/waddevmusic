package fr.waddev.music.playback

import android.net.Uri
import android.os.Bundle
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import fr.waddev.music.data.subsonic.Song
import fr.waddev.music.data.subsonic.SubsonicClient

const val CATALOG_DURATION = "catalog_duration_ms"

fun Song.toMediaItem(client: SubsonicClient, maxBitRate: Int?): MediaItem {
    val data = playbackMetadata()
    val extras = Bundle().apply {
        putLong(CATALOG_DURATION, data.durationMs)
        putString("cover_art", data.coverArt)
        putString("starred", starred)
    }
    val metadata = MediaMetadata.Builder().setTitle(data.title).setArtist(data.artist)
        .setAlbumTitle(data.album).setExtras(extras)
        .setArtworkUri(data.coverArt?.let { Uri.parse(client.coverUrl(it, 600).toString()) }).build()
    return MediaItem.Builder().setMediaId(id).setUri(client.streamUrl(id, maxBitRate).toString())
        .setMediaMetadata(metadata).build()
}

fun MediaItem.toSong() = Song(mediaId, mediaMetadata.title?.toString().orEmpty(),
    artist = mediaMetadata.artist?.toString(), album = mediaMetadata.albumTitle?.toString(),
    duration = mediaMetadata.extras?.getLong(CATALOG_DURATION)?.div(1000)?.toInt(),
    coverArt = mediaMetadata.extras?.getString("cover_art"),
    starred = mediaMetadata.extras?.getString("starred"))
