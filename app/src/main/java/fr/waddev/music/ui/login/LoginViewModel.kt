package fr.waddev.music.ui.login

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import fr.waddev.music.data.settings.CredentialStore
import fr.waddev.music.data.settings.Credentials
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.data.subsonic.SubsonicException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull

sealed interface LoginState {
    data object Idle : LoginState
    data object Loading : LoginState
    data class Error(val message: String) : LoginState
    data object Success : LoginState
}

class LoginViewModel(
    private val clientFactory: (Credentials) -> SubsonicClient,
    private val store: CredentialStore,
) : ViewModel() {
    private val mutableState = MutableStateFlow<LoginState>(LoginState.Idle)
    val state: StateFlow<LoginState> = mutableState

    fun reset() { mutableState.value = LoginState.Idle }

    fun submit(url: String, user: String, password: String) {
        val raw = url.trim()
        val normalized = if (raw.contains("://")) raw else "https://$raw"
        val parsed = normalized.toHttpUrlOrNull()
        if (parsed == null || parsed.scheme != "https" || parsed.host.isBlank() ||
            parsed.username.isNotEmpty() || parsed.password.isNotEmpty() ||
            parsed.query != null || parsed.fragment != null ||
            user.isBlank() || password.isEmpty()) {
            mutableState.value = LoginState.Error("Adresse ou identifiants invalides")
            return
        }
        val credentials = Credentials(parsed.toString(), user.trim(), password)
        mutableState.value = LoginState.Loading
        viewModelScope.launch {
            try {
                clientFactory(credentials).ping()
                store.save(credentials)
                mutableState.value = LoginState.Success
            } catch (e: SubsonicException) {
                mutableState.value = LoginState.Error(
                    if (e.code == 40) "Identifiants incorrects" else "Connexion impossible (${e.code})"
                )
            } catch (e: Exception) {
                mutableState.value = LoginState.Error("Connexion impossible")
            }
        }
    }
}
