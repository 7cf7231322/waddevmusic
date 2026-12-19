package fr.waddev.music.data.settings

import android.content.Context
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

private val Context.settingsDataStore by preferencesDataStore("settings")

class SettingsRepository(private val context: Context) {
    val mobileMaxBitRate: Flow<Int?> = context.settingsDataStore.data.map { preferences ->
        preferences[intPreferencesKey("mobile_max_bit_rate")] ?: 128
    }
}
