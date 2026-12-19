package fr.waddev.music.data.subsonic

import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject
import fr.waddev.music.data.subsonic.SubsonicApi.child
import fr.waddev.music.data.subsonic.SubsonicApi.items
import okhttp3.HttpUrl
import okhttp3.OkHttpClient
import okhttp3.Request

class SubsonicClient(
    private val baseUrl: HttpUrl,
    private val auth: SubsonicAuth,
    private val http: OkHttpClient,
) {
    private fun url(method: String, args: Map<String, String> = emptyMap()): HttpUrl {
        val builder = baseUrl.newBuilder().addPathSegment("rest").addPathSegment("$method.view")
        (auth.params() + args).forEach { (key, value) -> builder.addQueryParameter(key, value) }
        return builder.build()
    }

    private suspend fun call(method: String, args: Map<String, String> = emptyMap()) =
        withContext(Dispatchers.IO) {
            try {
                val request = Request.Builder().url(url(method, args)).build()
                http.newCall(request).execute().use { response ->
                    if (!response.isSuccessful) throw SubsonicException(response.code, "Erreur HTTP ${response.code}")
                    SubsonicApi.response(response.body?.string().orEmpty())
                }
            } catch (e: IOException) {
                throw SubsonicException(-1, "Connexion au serveur impossible")
            }
        }

    private inline fun <reified T> decode(element: JsonElement): T =
        try { SubsonicApi.json.decodeFromJsonElement(element) }
        catch (e: Exception) { throw SubsonicException(0, "Réponse Subsonic invalide") }

    suspend fun ping() { call("ping") }

    suspend fun albums(type: String, offset: Int, size: Int): List<Album> {
        val root = call("getAlbumList2", mapOf("type" to type, "offset" to offset.toString(), "size" to size.toString()))
        return root.child("albumList2")?.items("album")?.map { decode<Album>(it) } ?: emptyList()
    }

    suspend fun artists(): List<Artist> {
        val root = call("getArtists")
        return root.child("artists")?.items("index")?.flatMap { index ->
            index.jsonObject.items("artist").map { decode<Artist>(it) }
        } ?: emptyList()
    }

    suspend fun artist(id: String): List<Album> =
        call("getArtist", mapOf("id" to id)).child("artist")?.items("album")?.map { decode<Album>(it) } ?: emptyList()

    suspend fun album(id: String): Pair<Album, List<Song>> {
        val item = call("getAlbum", mapOf("id" to id)).child("album")
            ?: throw SubsonicException(0, "Album introuvable")
        return decode<Album>(item) to item.items("song").map { decode<Song>(it) }
    }

    suspend fun search(query: String): SearchResult {
        val item = call("search3", mapOf("query" to query)).child("searchResult3")
        return SearchResult(
            item?.items("artist")?.map { decode<Artist>(it) } ?: emptyList(),
            item?.items("album")?.map { decode<Album>(it) } ?: emptyList(),
            item?.items("song")?.map { decode<Song>(it) } ?: emptyList(),
        )
    }

    suspend fun randomSongs(size: Int): List<Song> =
        call("getRandomSongs", mapOf("size" to size.toString())).child("randomSongs")
            ?.items("song")?.map { decode<Song>(it) } ?: emptyList()

    suspend fun playlists(): List<Playlist> =
        call("getPlaylists").child("playlists")?.items("playlist")?.map { decode<Playlist>(it) } ?: emptyList()

    suspend fun playlist(id: String): List<Song> =
        call("getPlaylist", mapOf("id" to id)).child("playlist")?.items("entry")
            ?.map { decode<Song>(it) } ?: emptyList()

    suspend fun star(id: String) { call("star", mapOf("id" to id)) }
    suspend fun unstar(id: String) { call("unstar", mapOf("id" to id)) }

    fun streamUrl(id: String, maxBitRate: Int?): HttpUrl = url("stream", buildMap {
        put("id", id)
        put("format", "raw")
        if (maxBitRate != null) put("maxBitRate", maxBitRate.toString())
    })

    fun coverUrl(id: String, size: Int): HttpUrl =
        url("getCoverArt", mapOf("id" to id, "size" to size.toString()))
}
