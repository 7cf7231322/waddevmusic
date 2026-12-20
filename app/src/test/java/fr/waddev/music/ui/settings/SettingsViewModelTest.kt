package fr.waddev.music.ui.settings

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import app.cash.turbine.test
import fr.waddev.music.data.settings.*
import io.mockk.*
import kotlinx.coroutines.*
import kotlinx.coroutines.test.*
import org.junit.*
import org.junit.Assert.*
import org.junit.rules.TemporaryFolder

@OptIn(ExperimentalCoroutinesApi::class)
class SettingsViewModelTest {
    @get:Rule val folder = TemporaryFolder()
    private val dispatcher = StandardTestDispatcher()
    @Before fun setup() { Dispatchers.setMain(dispatcher) }
    @After fun cleanup() { Dispatchers.resetMain() }

    @Test fun changingBitratePersistsAndOriginalIsNull() = runTest(dispatcher) {
        val data = PreferenceDataStoreFactory.create(scope = backgroundScope,
            produceFile = { folder.root.resolve("test.preferences_pb") })
        val repository = SettingsRepository(data)
        val vm = SettingsViewModel(repository, mockk(relaxed = true), {})
        val lifecycle = androidx.lifecycle.ViewModelStore().apply { put("settings", vm) }
        vm.mobileMaxBitRate.test {
            assertEquals(128, awaitItem())
            vm.setMobileMaxBitRate(320)
            assertEquals(320, awaitItem())
            vm.setMobileMaxBitRate(null)
            assertNull(awaitItem())
        }
        lifecycle.clear()
        repository.mobileMaxBitRate.test { assertNull(awaitItem()) }
    }
    @Test fun logoutClearsCredentialsAndStopsPlayback() = runTest(dispatcher) {
        val repository = mockk<SettingsRepository>()
        every { repository.mobileMaxBitRate } returns kotlinx.coroutines.flow.flowOf(128)
        val store = mockk<CredentialStore>(relaxed = true)
        val stop = mockk<() -> Unit>(relaxed = true)
        val vm = SettingsViewModel(repository, store, stop)
        val lifecycle = androidx.lifecycle.ViewModelStore().apply { put("settings", vm) }
        vm.logout()
        verifyOrder { stop.invoke(); store.clear() }
        lifecycle.clear()
    }
}
