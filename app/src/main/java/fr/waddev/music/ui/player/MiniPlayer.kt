package fr.waddev.music.ui.player

import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fr.waddev.music.R
import fr.waddev.music.playback.PlaybackController
import fr.waddev.music.playback.PlayerUiState
import fr.waddev.music.playback.playbackProgress
import fr.waddev.music.ui.common.Cover

@Composable
fun MiniPlayer(state: PlayerUiState, playback: PlaybackController, onOpen: () -> Unit) {
    if (state.current == null) return
    val open by rememberUpdatedState(onOpen)
    Surface(tonalElevation = 4.dp) {
        Column(Modifier.fillMaxWidth().clickable(onClick = onOpen).pointerInput(Unit) {
            var distance = 0f
            var opened = false
            val threshold = 40.dp.toPx()
            detectVerticalDragGestures(onDragStart = { distance = 0f; opened = false },
                onVerticalDrag = { change, amount ->
                    distance += amount
                    if (!opened && distance < -threshold) {
                        change.consume(); opened = true; open()
                    }
                })
        }) {
            Row(Modifier.padding(8.dp)) {
                Cover(state.artwork, 48.dp, state.current.title)
                Text(state.current.title, Modifier.weight(1f).padding(8.dp), maxLines = 1)
                TextButton(onClick = { if (state.isPlaying) playback.pause() else playback.resume() }) {
                    Text(stringResource(if (state.isPlaying) R.string.pause else R.string.play))
                }
            }
            LinearProgressIndicator(progress = { playbackProgress(state.positionMs, state.durationMs) },
                modifier = Modifier.fillMaxWidth())
        }
    }
}
