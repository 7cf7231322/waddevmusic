package fr.waddev.music.data.subsonic

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

internal object SubsonicApi {
    val json = Json { ignoreUnknownKeys = true; isLenient = true }

    fun response(body: String): JsonObject {
        try {
            val root = json.parseToJsonElement(body).jsonObject
            val response = root["subsonic-response"]?.jsonObject
                ?: throw IllegalArgumentException("Missing subsonic-response")
            if (response["status"]?.jsonPrimitive?.content != "ok") {
                val error = response["error"]?.jsonObject
                val code = error?.get("code")?.jsonPrimitive?.content?.toIntOrNull() ?: 0
                val message = error?.get("message")?.jsonPrimitive?.content ?: "Réponse Subsonic invalide"
                throw SubsonicException(code, message)
            }
            return response
        } catch (e: SubsonicException) {
            throw e
        } catch (e: Exception) {
            throw SubsonicException(0, "Réponse Subsonic invalide")
        }
    }

    fun JsonObject.child(name: String): JsonObject? = this[name] as? JsonObject
    fun JsonObject.items(name: String): List<JsonElement> =
        (this[name] as? kotlinx.serialization.json.JsonArray)?.toList() ?: emptyList()
}
