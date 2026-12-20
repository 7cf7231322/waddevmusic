package fr.waddev.music.playback

import android.content.ComponentName
import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.Handler
import android.os.Looper
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import fr.waddev.music.data.settings.EncryptedCredentialStore
import fr.waddev.music.data.settings.SettingsRepository
import fr.waddev.music.data.subsonic.Song
import fr.waddev.music.ui.clientFor
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

@androidx.media3.common.util.UnstableApi
class PlaybackController(context: Context) {
    private val app = context.applicationContext
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val mutable = MutableStateFlow(PlayerUiState())
    val state: StateFlow<PlayerUiState> = mutable
    private var player: MediaController? = null
    private var pending: (() -> Unit)? = null
    private var songsById = emptyMap<String, Song>()
    private var queue = emptyList<Song>()
    private var generation = 0
    private var released = false
    private val handler = Handler(Looper.getMainLooper())
    private val listener = object : Player.Listener {
        override fun onEvents(player: Player, events: Player.Events) { refresh(updateQueue = true) }
    }
    private val ticker = object : Runnable {
        override fun run() { refresh(); handler.postDelayed(this, 500) }
    }
    private val future = MediaController.Builder(app,
        SessionToken(app, ComponentName(app, PlaybackService::class.java))).buildAsync()

    init {
        future.addListener({
            if (released) return@addListener
            try {
                player = future.get().also { it.addListener(listener) }
                pending?.invoke(); pending = null
                handler.post(ticker)
            } catch (_: Exception) { mutable.value = mutable.value.copy(hasError = true) }
        }, java.util.concurrent.Executor { handler.post(it) })
    }

    private fun refresh(updateQueue: Boolean = false) {
        val p = player ?: return
        val item = p.currentMediaItem
        if (updateQueue || queue.size != p.mediaItemCount) {
            queue = (0 until p.mediaItemCount).map { i ->
                val media = p.getMediaItemAt(i)
                songsById[media.mediaId] ?: media.toSong()
            }
        }
        val current = queue.getOrNull(p.currentMediaItemIndex)
        val position = p.currentPosition.coerceAtLeast(0)
        mutable.value = PlayerUiState(current, queue, p.currentMediaItemIndex.coerceAtLeast(0),
            p.isPlaying, position, effectiveDurationMs(p.duration,
                item?.mediaMetadata?.extras?.getLong(CATALOG_DURATION), position),
            p.shuffleModeEnabled, p.repeatMode, item?.mediaMetadata?.artworkUri?.toString(),
            p.playerError != null)
    }

    fun play(songs: List<Song>, startIndex: Int = 0) {
        if (songs.isEmpty()) return
        val request = ++generation
        pending = null
        scope.launch {
          try {
            val credentials = EncryptedCredentialStore(app).load() ?: return@launch
            val client = clientFor(credentials)
            val network = app.getSystemService(ConnectivityManager::class.java)
            val capabilities = network?.getNetworkCapabilities(network.activeNetwork)
            val mobile = capabilities?.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)
                ?: (network?.isActiveNetworkMetered != false)
            val bitrate = if (mobile)
                SettingsRepository(app).mobileMaxBitRate.first() else null
            val items = songs.map { it.toMediaItem(client, bitrate) }
            if (request != generation) return@launch
            songsById = songs.associateBy { it.id }
            val action = {
                player?.run { setMediaItems(items, startIndex.coerceIn(songs.indices), 0); prepare(); play() }
                Unit
            }
            if (player == null) pending = action else action()
          } catch (e: CancellationException) { throw e }
          catch (_: Exception) { mutable.value = mutable.value.copy(hasError = true) }
        }
    }
    fun resume() { player?.run { if (playerError != null) prepare(); play() } }
    fun pause() { player?.pause() }
    fun next() { player?.seekToNextMediaItem() }
    fun previous() { player?.seekToPreviousMediaItem() }
    fun seekTo(ms: Long) { player?.seekTo(ms.coerceIn(0, state.value.durationMs.coerceAtLeast(0))) }
    fun select(index: Int) { player?.run {
        if (index in 0 until mediaItemCount) { seekToDefaultPosition(index); play() }
    } }
    fun toggleShuffle() { player?.run { shuffleModeEnabled = !shuffleModeEnabled } }
    fun cycleRepeat() { player?.run { repeatMode = (repeatMode + 1) % 3 } }
    fun stop() {
        generation++; pending = null; songsById = emptyMap(); queue = emptyList()
        player?.run { stop(); clearMediaItems() }
        mutable.value = PlayerUiState()
    }
    fun release() {
        released = true
        pending = null
        handler.removeCallbacks(ticker); scope.cancel()
        player?.removeListener(listener)
        MediaController.releaseFuture(future)
    }
}
