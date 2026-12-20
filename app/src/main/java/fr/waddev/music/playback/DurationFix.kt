package fr.waddev.music.playback

import kotlin.math.abs

fun effectiveDurationMs(playerMs: Long, catalogMs: Long?, positionMs: Long): Long {
    val catalog = catalogMs?.takeIf { it > 0 }
    val player = playerMs.coerceAtLeast(0)
    if (catalog == null) return player
    val difference = abs(player.toDouble() - catalog.toDouble())
    return if (player == 0L || player < positionMs ||
        (difference > 5_000 && difference > catalog * 0.1)) catalog else player
}

fun playbackProgress(positionMs: Long, durationMs: Long): Float =
    if (durationMs <= 0) 0f else (positionMs.toDouble() / durationMs).coerceIn(0.0, 1.0).toFloat()
