package fr.waddev.music.playback

import org.junit.Assert.assertEquals
import org.junit.Test

class DurationFixTest {
    @Test fun correctsCatalogueDuration() {
        assertEquals(106760L, effectiveDurationMs(10000, 106760, 14000))
        assertEquals(106000L, effectiveDurationMs(106000, 106760, 5000))
        assertEquals(0L, effectiveDurationMs(0, null, 3000))
        assertEquals(190000L, effectiveDurationMs(0, 190000, 3000))
        assertEquals(100000L, effectiveDurationMs(95000, 100000, 96000))
        assertEquals(95000L, effectiveDurationMs(95000, 100000, 0))
        assertEquals(100000L, effectiveDurationMs(80000, 100000, 0))
        assertEquals(90000L, effectiveDurationMs(90000, 100000, 0))
        assertEquals(0L, effectiveDurationMs(Long.MIN_VALUE, null, 0))
        assertEquals(20000L, effectiveDurationMs(20000, -1, 0))
    }
}
