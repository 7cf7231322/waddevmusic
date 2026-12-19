package fr.waddev.music.data.settings

import android.content.Context
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey

data class Credentials(val serverUrl: String, val user: String, val password: String)

interface CredentialStore {
    fun load(): Credentials?
    fun save(c: Credentials)
    fun clear()
}

class EncryptedCredentialStore(context: Context) : CredentialStore {
    private val preferences = EncryptedSharedPreferences.create(
        context,
        "credentials",
        MasterKey.Builder(context).setKeyScheme(MasterKey.KeyScheme.AES256_GCM).build(),
        EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
        EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
    )

    override fun load(): Credentials? {
        val url = preferences.getString("url", null) ?: return null
        val user = preferences.getString("user", null) ?: return null
        val password = preferences.getString("password", null) ?: return null
        return Credentials(url, user, password)
    }

    override fun save(c: Credentials) {
        preferences.edit().putString("url", c.serverUrl).putString("user", c.user)
            .putString("password", c.password).apply()
    }

    override fun clear() { preferences.edit().clear().apply() }
}
