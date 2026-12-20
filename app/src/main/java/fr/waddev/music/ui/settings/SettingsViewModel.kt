package fr.waddev.music.ui.settings

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import fr.waddev.music.data.settings.CredentialStore
import fr.waddev.music.data.settings.SettingsRepository
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class SettingsViewModel(private val repository: SettingsRepository,
    private val store: CredentialStore, private val stopPlayback: () -> Unit) : ViewModel() {
    val mobileMaxBitRate = repository.mobileMaxBitRate.stateIn(viewModelScope, SharingStarted.Eagerly, 128)
    val failed = MutableStateFlow(false)
    fun setMobileMaxBitRate(value: Int?) {
        viewModelScope.launch {
            try { repository.setMobileMaxBitRate(value); failed.value = false }
            catch (e: CancellationException) { throw e }
            catch (_: Exception) { failed.value = true }
        }
    }
    fun logout() { stopPlayback(); store.clear() }
}
