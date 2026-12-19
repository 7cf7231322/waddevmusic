package fr.waddev.music.data.subsonic

import java.security.MessageDigest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Test

class SubsonicAuthTest {
    @Test fun tokenUsesPasswordAndSalt() {
        val expected = MessageDigest.getInstance("MD5")
            .digest("sesameabc".toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it) }
        val params = SubsonicAuth("user", "sesame") { "abc" }.params()
        assertEquals(expected, params["t"])
        assertEquals("abc", params["s"])
        assertEquals("1.16.1", params["v"])
        assertEquals("WaddevMusic", params["c"])
        assertEquals("json", params["f"])
    }

    @Test fun passwordIsNeverAParameter() {
        val password = "p&ss %é"
        assertFalse(SubsonicAuth("user", password) { "abc" }.params().values.contains(password))
    }

    @Test fun defaultSaltChanges() {
        val auth = SubsonicAuth("user", "password")
        assertNotEquals(auth.params()["s"], auth.params()["s"])
    }
}
