package fr.waddev.music.ui.player

import app.cash.turbine.test
import fr.waddev.music.data.subsonic.Song
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.data.subsonic.SubsonicException
import fr.waddev.music.playback.*
import fr.waddev.music.ui.common.formatDuration
import io.mockk.*
import kotlinx.coroutines.*
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.*
import org.junit.*
import org.junit.Assert.*

@OptIn(ExperimentalCoroutinesApi::class)
class PlayerViewModelTest {
    private val dispatcher = StandardTestDispatcher()
    @Before fun setup() { Dispatchers.setMain(dispatcher) }
    @After fun cleanup() { Dispatchers.resetMain() }

    @Test fun optimisticLikeRollsBackOnFailure() = runTest(dispatcher) {
        val client = mockk<SubsonicClient>()
        val reply = CompletableDeferred<Unit>()
        coEvery { client.star("1") } coAnswers { reply.await() }
        val song = Song("1", "Titre")
        val vm = PlayerViewModel(MutableStateFlow(PlayerUiState(current = song)), client)
        val store = androidx.lifecycle.ViewModelStore().apply { put("test", vm) }
        vm.likes.test {
            assertFalse(awaitItem().liked.contains("1"))
            vm.toggleLike()
            assertTrue(awaitItem().liked.contains("1"))
            runCurrent()
            reply.completeExceptionally(SubsonicException(-1, "offline"))
            runCurrent()
            assertFalse(awaitItem().liked.contains("1"))
            cancelAndIgnoreRemainingEvents()
        }
        store.clear()
    }
    @Test fun progressIsClampedAndCatalogueDurationIsDisplayed() {
        assertEquals(1f, playbackProgress(14000, 10000), 0f)
        assertEquals(0f, playbackProgress(1000, 0), 0f)
        assertEquals("1:46", formatDuration((effectiveDurationMs(10000, 106760, 14000) / 1000).toInt()))
    }

    @Test fun unlikeTargetsOriginalTrackWhenPlaybackMoves() = runTest(dispatcher) {
        val client = mockk<SubsonicClient>()
        val reply = CompletableDeferred<Unit>()
        coEvery { client.unstar("1") } coAnswers { reply.await() }
        val first = Song("1", "Premier", starred = "2026-12-20")
        val second = Song("2", "Second")
        val playback = MutableStateFlow(PlayerUiState(current = first, queue = listOf(first, second)))
        val vm = PlayerViewModel(playback, client)
        val lifecycle = androidx.lifecycle.ViewModelStore().apply { put("test", vm) }
        runCurrent()
        assertTrue("1" in vm.likes.value.liked)
        vm.toggleLike()
        assertFalse("1" in vm.likes.value.liked)
        playback.value = playback.value.copy(current = second, index = 1)
        runCurrent()
        reply.completeExceptionally(SubsonicException(-1, "offline"))
        runCurrent()
        assertTrue("1" in vm.likes.value.liked)
        assertFalse("2" in vm.likes.value.liked)
        coVerify(exactly = 1) { client.unstar("1") }
        lifecycle.clear()
    }
}
