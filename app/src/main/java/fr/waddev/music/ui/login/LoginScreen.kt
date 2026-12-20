package fr.waddev.music.ui.login

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import fr.waddev.music.R

@Composable
fun LoginScreen(viewModel: LoginViewModel) {
    var url by remember { mutableStateOf("https://music.waddev.fr") }
    var user by remember { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    val state by viewModel.state.collectAsState()
    Column(Modifier.fillMaxSize().padding(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Image(
            painterResource(R.drawable.waddev_logo),
            contentDescription = null,
            modifier = Modifier.size(96.dp).align(Alignment.CenterHorizontally)
        )
        Text(stringResource(R.string.login_title))
        OutlinedTextField(url, { url = it }, label = { Text(stringResource(R.string.server)) })
        OutlinedTextField(user, { user = it }, label = { Text(stringResource(R.string.username)) })
        OutlinedTextField(password, { password = it }, label = { Text(stringResource(R.string.password)) },
            visualTransformation = PasswordVisualTransformation())
        Button(onClick = { viewModel.submit(url, user, password) }, enabled = state != LoginState.Loading) {
            Text(stringResource(R.string.connect))
        }
        when (val current = state) {
            is LoginState.Error -> Text(current.message)
            LoginState.Loading -> CircularProgressIndicator()
            else -> Unit
        }
    }
}
