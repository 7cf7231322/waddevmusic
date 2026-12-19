package fr.waddev.music.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.lifecycle.viewmodel.compose.viewModel
import fr.waddev.music.data.settings.CredentialStore
import fr.waddev.music.data.settings.Credentials
import fr.waddev.music.data.subsonic.SubsonicAuth
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.ui.library.LibraryScreen
import fr.waddev.music.ui.login.LoginScreen
import fr.waddev.music.ui.login.LoginState
import fr.waddev.music.ui.login.LoginViewModel
import okhttp3.HttpUrl.Companion.toHttpUrl
import okhttp3.OkHttpClient

fun clientFor(credentials: Credentials): SubsonicClient = SubsonicClient(
    credentials.serverUrl.toHttpUrl(),
    SubsonicAuth(credentials.user, credentials.password),
    OkHttpClient(),
)

@Composable
fun AppNav(store: CredentialStore) {
    val login: LoginViewModel = viewModel(factory = object : androidx.lifecycle.ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : androidx.lifecycle.ViewModel> create(modelClass: Class<T>): T =
            LoginViewModel(::clientFor, store) as T
    })
    val state by login.state.collectAsState()
    val credentials = store.load()
    if (credentials != null || state == LoginState.Success) {
        val saved = store.load()
        if (saved != null) LibraryScreen(clientFor(saved))
    } else LoginScreen(login)
}
