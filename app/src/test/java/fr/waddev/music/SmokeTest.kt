package fr.waddev.music

import org.junit.Assert.assertEquals
import org.junit.Test

class SmokeTest {
    @Test
    fun appId() {
        assertEquals("fr.waddev.music", BuildConfig.APPLICATION_ID)
    }
}
