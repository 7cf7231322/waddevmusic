package fr.waddev.music.ui.search

import app.cash.turbine.test
import fr.waddev.music.data.subsonic.SearchResult
import fr.waddev.music.data.subsonic.SubsonicClient
import io.mockk.coEvery
import io.mockk.coVerify
import io.mockk.mockk
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.coroutines.test.resetMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class SearchViewModelTest {
    private val dispatcher = StandardTestDispatcher()
    private val client = mockk<SubsonicClient>()
    @Before fun setup() { Dispatchers.setMain(dispatcher) }
    @After fun tearDown() { Dispatchers.resetMain() }

    @Test fun rapidTypingCallsSearchOnce() = runTest(dispatcher) {
        coEvery { client.search("abc") } returns SearchResult(emptyList(), emptyList(), emptyList())
        val vm = SearchViewModel(client)
        vm.results.test {
            assertEquals(SearchState.Empty, awaitItem())
            runCurrent()
            vm.onQuery("a")
            advanceTimeBy(100)
            vm.onQuery("ab")
            advanceTimeBy(100)
            vm.onQuery("abc")
            advanceTimeBy(301)
            runCurrent()
            assertEquals(SearchState.Results(SearchResult(emptyList(), emptyList(), emptyList())), expectMostRecentItem())
            coVerify(exactly = 1) { client.search("abc") }
            cancelAndIgnoreRemainingEvents()
        }
    }

    @Test fun blankQuerySkipsNetwork() = runTest(dispatcher) {
        val vm = SearchViewModel(client)
        vm.onQuery(" ")
        advanceTimeBy(301)
        assertEquals(SearchState.Empty, vm.results.value)
        coVerify(exactly = 0) { client.search(any()) }
    }

    @Test fun networkErrorIsVisible() = runTest(dispatcher) {
        coEvery { client.search("abc") } throws java.io.IOException()
        val vm = SearchViewModel(client)
        runCurrent()
        vm.onQuery("abc")
        advanceTimeBy(301)
        runCurrent()
        assert(vm.results.value is SearchState.Error)
    }
}
