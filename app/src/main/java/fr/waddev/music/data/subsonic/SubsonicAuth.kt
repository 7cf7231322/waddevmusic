package fr.waddev.music.data.subsonic

import java.security.MessageDigest
import java.security.SecureRandom

class SubsonicAuth(
    private val user: String,
    private val password: String,
    private val random: () -> String = {
        val bytes = ByteArray(16)
        SecureRandom().nextBytes(bytes)
        bytes.joinToString("") { "%02x".format(it) }
    },
) {
    fun params(): Map<String, String> {
        val salt = random()
        val digest = MessageDigest.getInstance("MD5")
            .digest((password + salt).toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it) }
        return mapOf("u" to user, "t" to digest, "s" to salt,
            "v" to "1.16.1", "c" to "WaddevMusic", "f" to "json")
    }
}
