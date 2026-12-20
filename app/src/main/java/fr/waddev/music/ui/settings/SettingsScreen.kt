package fr.waddev.music.ui.settings

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fr.waddev.music.BuildConfig
import fr.waddev.music.R

@Composable
fun SettingsScreen(model: SettingsViewModel, server: String, onLogout: () -> Unit, onBack: () -> Unit) {
    val bitrate by model.mobileMaxBitRate.collectAsState()
    val failed by model.failed.collectAsState()
    androidx.activity.compose.BackHandler(onBack = onBack)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp)) {
        TextButton(onClick = onBack) { Text(stringResource(R.string.close)) }
        Text(stringResource(R.string.settings), style = MaterialTheme.typography.headlineSmall)
        Text(stringResource(R.string.server) + ": " + server)
        Text(stringResource(R.string.mobile_quality))
        listOf(64, 128, 192, 320, null).forEach { value ->
            Row {
                RadioButton(selected = bitrate == value, onClick = { model.setMobileMaxBitRate(value) })
                TextButton(onClick = { model.setMobileMaxBitRate(value) }) {
                    Text(if (value == null) stringResource(R.string.original_quality)
                        else stringResource(R.string.bitrate_kbps, value))
                }
            }
        }
        if (failed) Text(stringResource(R.string.settings_error))
        Text(stringResource(R.string.quality_next_queue))
        Text(stringResource(R.string.about), style = MaterialTheme.typography.titleMedium)
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Image(
                painterResource(R.drawable.waddev_logo),
                contentDescription = null,
                modifier = Modifier.size(56.dp)
            )
            Column {
                Text(stringResource(R.string.app_name))
                Text(stringResource(R.string.version, BuildConfig.VERSION_NAME))
            }
        }
        Text(stringResource(R.string.rustmusic_credit))
        Text("GPL-3.0")
        Button(onClick = { model.logout(); onLogout() }) { Text(stringResource(R.string.logout)) }
    }
}
