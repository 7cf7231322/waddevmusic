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

@Composable
fun Cover(coverArt: String?, size: Dp, fallbackName: String?) {
    val failed = remember(coverArt) { mutableStateOf(false) }
    Box(Modifier.size(size).background(Color(0xFF334155)), contentAlignment = Alignment.Center) {
        Text(fallbackName?.firstOrNull()?.uppercase() ?: "♪", color = Color.White)
        if (!coverArt.isNullOrBlank() && !failed.value) {
            AsyncImage(model = coverArt, contentDescription = fallbackName,
                modifier = Modifier.size(size), contentScale = ContentScale.Crop,
                onError = { failed.value = true })
        }
    }
}
