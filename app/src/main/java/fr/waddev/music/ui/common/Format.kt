package fr.waddev.music.ui.common

fun formatDuration(seconds: Int?): String {
    if (seconds == null || seconds <= 0) return "–:––"
    val hours = seconds / 3600
    val minutes = (seconds % 3600) / 60
    val remaining = seconds % 60
    return if (hours > 0) "%d:%02d:%02d".format(hours, minutes, remaining)
        else "%d:%02d".format(minutes, remaining)
}

fun artistLabel(artist: String?): String = artist?.takeIf { it.isNotBlank() } ?: "Artiste inconnu"
