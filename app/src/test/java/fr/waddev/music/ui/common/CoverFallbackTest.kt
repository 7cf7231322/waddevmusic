package fr.waddev.music.ui.common

import org.junit.Assert.*
import org.junit.Test

class CoverFallbackTest {
    @Test fun deterministicColor() { assertEquals(fallbackColor("Édith"), fallbackColor("Édith")) }
    @Test fun unicodeInitial() {
        assertEquals("♪", fallbackInitial(null))
        assertEquals("♪", fallbackInitial(""))
        assertEquals("É", fallbackInitial("édith"))
        assertEquals("♪", fallbackInitial("🎵😀"))
        assertEquals("É", fallbackInitial("🎵 édith"))
        assertEquals("𐐀", fallbackInitial("𐐨"))
    }
}
