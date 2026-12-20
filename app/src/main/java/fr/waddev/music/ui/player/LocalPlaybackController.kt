package fr.waddev.music.ui.player

import androidx.compose.runtime.staticCompositionLocalOf
import fr.waddev.music.playback.PlaybackController

// Share the session controller without changing the existing screen interfaces.
val LocalPlaybackController = staticCompositionLocalOf<PlaybackController> {
    error("Playback controller is missing")
}
