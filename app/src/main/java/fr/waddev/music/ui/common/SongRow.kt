package fr.waddev.music.ui.common

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fr.waddev.music.data.subsonic.Song

@Composable
fun SongRow(song: Song, artwork: String?, onPlay: () -> Unit) {
    Row(Modifier.fillMaxWidth().clickable(onClick = onPlay).padding(12.dp)) {
        Cover(artwork, 48.dp, song.title)
        Column(Modifier.weight(1f).padding(horizontal = 12.dp)) {
            Text(song.title, maxLines = 2)
            Text(artistLabel(song.artist), maxLines = 1)
        }
        Text(formatDuration(song.duration))
    }
}
