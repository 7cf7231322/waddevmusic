package fr.waddev.music.data.subsonic

class SubsonicException(val code: Int, message: String) : Exception(message)
