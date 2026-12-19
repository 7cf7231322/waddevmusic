package fr.waddev.music.ui.login

import fr.waddev.music.data.settings.CredentialStore
import fr.waddev.music.data.settings.Credentials
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.data.subsonic.SubsonicException
import io.mockk.coEvery
import io.mockk.coVerify
import io.mockk.every
import io.mockk.mockk
import io.mockk.verify
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.coroutines.test.resetMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class LoginViewModelTest {
    private val dispatcher = StandardTestDispatcher()
    private val store = mockk<CredentialStore>(relaxed = true)
    private val client = mockk<SubsonicClient>()
    private var received: Credentials? = null

    @Before fun setup() { Dispatchers.setMain(dispatcher) }
    @After fun tearDown() { Dispatchers.resetMain() }

    @Test fun normalizesUrlAndSavesOnSuccess() = runTest(dispatcher) {
        coEvery { client.ping() } returns Unit
        val vm = LoginViewModel({ received = it; client }, store)
        vm.submit("music.waddev.fr", "alice", "secret")
        advanceUntilIdle()
        assertEquals("https://music.waddev.fr/", received?.serverUrl)
        verify(exactly = 1) { store.save(any()) }
        assertEquals(LoginState.Success, vm.state.value)
    }

    @Test fun badCredentialsAreNotSaved() = runTest(dispatcher) {
        coEvery { client.ping() } throws SubsonicException(40, "bad")
        val vm = LoginViewModel({ client }, store)
        vm.submit("music.waddev.fr", "alice", "bad")
        advanceUntilIdle()
        assertEquals(LoginState.Error("Identifiants incorrects"), vm.state.value)
        verify(exactly = 0) { store.save(any()) }
    }

    @Test fun invalidUrlSkipsNetwork() = runTest(dispatcher) {
        val vm = LoginViewModel({ client }, store)
        vm.submit("https://", "alice", "secret")
        advanceUntilIdle()
        assert(vm.state.value is LoginState.Error)
        coVerify(exactly = 0) { client.ping() }
    }
}
