package fr.waddev.music.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Dp
import coil.compose.AsyncImage
import java.util.Locale

fun fallbackColor(name: String?): Color {
    val hue = Math.floorMod(name.orEmpty().hashCode(), 360).toFloat()
    return Color.hsl(hue, 0.45f, 0.25f)
}

fun fallbackInitial(name: String?): String {
    val point = name.orEmpty().codePoints().filter { Character.isLetterOrDigit(it) }
        .findFirst()
    return if (point.isPresent) String(Character.toChars(point.asInt)).uppercase(Locale.ROOT) else "♪"
}

@Composable
fun Cover(coverArt: String?, size: Dp, fallbackName: String?) {
    val failed = remember(coverArt) { mutableStateOf(false) }
    Box(Modifier.size(size).background(fallbackColor(fallbackName)), contentAlignment = Alignment.Center) {
        Text(fallbackInitial(fallbackName), color = Color.White)
        if (!coverArt.isNullOrBlank() && !failed.value) {
            AsyncImage(model = coverArt, contentDescription = fallbackName,
                modifier = Modifier.size(size), contentScale = ContentScale.Crop,
                onError = { failed.value = true })
        }
    }
}
