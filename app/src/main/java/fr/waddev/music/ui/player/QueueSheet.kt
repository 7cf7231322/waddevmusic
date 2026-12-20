package fr.waddev.music.ui.player

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fr.waddev.music.R
import fr.waddev.music.playback.PlaybackController
import fr.waddev.music.playback.PlayerUiState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QueueSheet(state: PlayerUiState, playback: PlaybackController, onDismiss: () -> Unit) {
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Text(stringResource(R.string.queue), Modifier.padding(16.dp))
        LazyColumn(Modifier.fillMaxWidth().heightIn(max = 480.dp)) {
            itemsIndexed(state.queue) { index, song ->
                Text((if (index == state.index) "▶ " else "") + song.title,
                    Modifier.fillMaxWidth().clickable { playback.select(index); onDismiss() }.padding(16.dp))
            }
        }
    }
}
