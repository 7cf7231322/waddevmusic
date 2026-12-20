package fr.waddev.music.playback

import fr.waddev.music.data.subsonic.Song

data class PlayerUiState(val current: Song? = null, val queue: List<Song> = emptyList(),
    val index: Int = 0, val isPlaying: Boolean = false, val positionMs: Long = 0,
    val durationMs: Long = 0, val shuffle: Boolean = false, val repeat: Int = 0,
    val artwork: String? = null, val hasError: Boolean = false)
