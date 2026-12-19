package fr.waddev.music.ui.common

import org.junit.Assert.assertEquals
import org.junit.Test

class FormatTest {
    @Test fun duration() {
        assertEquals("–:––", formatDuration(null))
        assertEquals("–:––", formatDuration(0))
        assertEquals("1:46", formatDuration(106))
        assertEquals("1:02:05", formatDuration(3725))
    }

    @Test fun missingArtist() { assertEquals("Artiste inconnu", artistLabel(null)) }
}
