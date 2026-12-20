package fr.waddev.music.ui.player

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.playback.PlayerUiState
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.launch

data class LikeState(val liked: Set<String> = emptySet(), val pending: Set<String> = emptySet(),
    val failed: Boolean = false)

class PlayerViewModel(private val playback: StateFlow<PlayerUiState>, private val client: SubsonicClient) : ViewModel() {
    val state = playback
    private val mutableLikes = MutableStateFlow(LikeState())
    val likes = mutableLikes.asStateFlow()
    private val known = mutableSetOf<String>()
    init {
        viewModelScope.launch {
            playback.collect { player ->
                player.queue.forEach { song ->
                    if (known.add(song.id) && song.starred != null)
                        mutableLikes.value = mutableLikes.value.copy(liked = mutableLikes.value.liked + song.id)
                }
            }
        }
    }
    fun toggleLike() {
        val song = playback.value.current ?: return
        val id = song.id
        if (id in mutableLikes.value.pending) return
        if (known.add(id) && song.starred != null)
            mutableLikes.value = mutableLikes.value.copy(liked = mutableLikes.value.liked + id)
        val wasLiked = id in mutableLikes.value.liked
        mutableLikes.value = mutableLikes.value.copy(
            liked = if (wasLiked) mutableLikes.value.liked - id else mutableLikes.value.liked + id,
            pending = mutableLikes.value.pending + id, failed = false)
        viewModelScope.launch {
            try {
                if (wasLiked) client.unstar(id) else client.star(id)
            } catch (e: CancellationException) { throw e }
            catch (_: Exception) {
                mutableLikes.value = mutableLikes.value.copy(
                    liked = if (wasLiked) mutableLikes.value.liked + id else mutableLikes.value.liked - id,
                    failed = true)
            } finally { mutableLikes.value = mutableLikes.value.copy(pending = mutableLikes.value.pending - id) }
        }
    }
}
