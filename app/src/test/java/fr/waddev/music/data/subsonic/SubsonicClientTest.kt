package fr.waddev.music.data.subsonic

import kotlinx.coroutines.runBlocking
import okhttp3.OkHttpClient
import okhttp3.mockwebserver.MockResponse
import okhttp3.mockwebserver.MockWebServer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class SubsonicClientTest {
    private val server = MockWebServer()
    private fun client() = SubsonicClient(server.url("/"), SubsonicAuth("user", "p&ss %é") { "abc" }, OkHttpClient())

    @Test fun pingSucceeds() = runBlocking {
        server.enqueue(MockResponse().setBody("""{"subsonic-response":{"status":"ok"}}"""))
        try { client().ping() } finally { server.shutdown() }
    }

    @Test fun badCredentialsHaveCode40() = runBlocking {
        server.enqueue(MockResponse().setBody("""{"subsonic-response":{"status":"failed","error":{"code":40,"message":"Wrong credentials"}}}"""))
        try {
            val error = assertThrows(SubsonicException::class.java) { runBlocking { client().ping() } }
            assertEquals(40, error.code)
        } finally { server.shutdown() }
    }

    @Test fun missingSongMetadataIsAllowed() = runBlocking {
        server.enqueue(MockResponse().setBody("""{"subsonic-response":{"status":"ok","album":{"id":"a1","name":"Album","song":[{"id":"s1","title":"Titre"}]}}}"""))
        try {
            val (_, songs) = client().album("a1")
            assertEquals(1, songs.size)
            assertNull(songs[0].album)
            assertNull(songs[0].coverArt)
            assertNull(songs[0].duration)
        } finally { server.shutdown() }
    }

    @Test fun streamUrlHasBitrateAndNoPassword() {
        try {
            val url = client().streamUrl("tr-1", 128)
            assertEquals("128", url.queryParameter("maxBitRate"))
            assertEquals("tr-1", url.queryParameter("id"))
            assertFalse(url.toString().contains("p&ss"))
        } finally { server.shutdown() }
    }

    @Test fun invalidJsonHasCodeZero() = runBlocking {
        server.enqueue(MockResponse().setBody("not json"))
        try {
            val error = assertThrows(SubsonicException::class.java) { runBlocking { client().ping() } }
            assertEquals(0, error.code)
        } finally { server.shutdown() }
    }
}
