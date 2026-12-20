package fr.waddev.music.data.settings

import android.content.Context
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.catch
import java.io.IOException

private val Context.settingsDataStore by preferencesDataStore("settings")

class SettingsRepository(private val dataStore: DataStore<Preferences>) {
    constructor(context: Context) : this(context.applicationContext.settingsDataStore)

    val mobileMaxBitRate: Flow<Int?> = dataStore.data.catch { error ->
        if (error is IOException) emit(emptyPreferences()) else throw error
    }.map { preferences ->
        val stored = preferences[MOBILE_BITRATE] ?: 128
        stored.takeIf { it in VALID_BITRATES }
    }

    suspend fun setMobileMaxBitRate(value: Int?) {
        require(value == null || value in VALID_BITRATES)
        dataStore.edit { it[MOBILE_BITRATE] = value ?: 0 }
    }

    companion object {
        private val MOBILE_BITRATE = intPreferencesKey("mobile_max_bit_rate")
        private val VALID_BITRATES = setOf(64, 128, 192, 320)
    }
}
