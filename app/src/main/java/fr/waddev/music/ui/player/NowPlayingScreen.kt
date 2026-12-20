package fr.waddev.music.ui.player

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fr.waddev.music.R
import fr.waddev.music.playback.PlaybackController
import fr.waddev.music.playback.playbackProgress
import fr.waddev.music.ui.common.Cover
import fr.waddev.music.ui.common.formatDuration

@Composable
fun NowPlayingScreen(model: PlayerViewModel, playback: PlaybackController, onClose: () -> Unit) {
    val state by model.state.collectAsState()
    val likes by model.likes.collectAsState()
    var queue by remember { mutableStateOf(false) }
    var seeking by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(state.current?.id) { seeking = null }
    BackHandler(onBack = onClose)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        horizontalAlignment = Alignment.CenterHorizontally) {
        TextButton(onClick = onClose) { Text(stringResource(R.string.close)) }
        Cover(state.artwork, 240.dp, state.current?.title)
        Text(state.current?.title.orEmpty(), style = MaterialTheme.typography.headlineSmall)
        Text(state.current?.artist?.takeIf { it.isNotBlank() } ?: stringResource(R.string.unknown_artist))
        Slider(value = seeking ?: playbackProgress(state.positionMs, state.durationMs),
            onValueChange = { seeking = it }, enabled = state.durationMs > 0,
            onValueChangeFinished = { seeking?.let { playback.seekTo((it * state.durationMs).toLong()) }; seeking = null })
        Text("${formatDuration((state.positionMs / 1000).coerceAtMost(Int.MAX_VALUE.toLong()).toInt())} / ${formatDuration((state.durationMs / 1000).coerceAtMost(Int.MAX_VALUE.toLong()).toInt())}")
        Row {
            TextButton(onClick = playback::previous) { Text(stringResource(R.string.previous)) }
            TextButton(onClick = { if (state.isPlaying) playback.pause() else playback.resume() }) {
                Text(stringResource(if (state.isPlaying) R.string.pause else R.string.play))
            }
            TextButton(onClick = playback::next) { Text(stringResource(R.string.next)) }
        }
        TextButton(onClick = playback::toggleShuffle) {
            Text(stringResource(R.string.shuffle) + ": " + stringResource(if (state.shuffle) R.string.on else R.string.off))
        }
        TextButton(onClick = playback::cycleRepeat) {
            Text(stringResource(R.string.repeat) + ": " + stringResource(when (state.repeat) {
                1 -> R.string.repeat_one; 2 -> R.string.repeat_all; else -> R.string.off
            }))
        }
        TextButton(onClick = model::toggleLike,
            enabled = state.current != null && state.current?.id !in likes.pending) {
            Text(stringResource(if (state.current?.id in likes.liked) R.string.unlike else R.string.like))
        }
        if (likes.failed) Text(stringResource(R.string.like_error))
        if (state.hasError) Text(stringResource(R.string.playback_error))
        TextButton(onClick = { queue = true }) { Text(stringResource(R.string.queue)) }
    }
    if (queue) QueueSheet(state, playback) { queue = false }
}
