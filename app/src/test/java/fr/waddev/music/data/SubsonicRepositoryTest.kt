package fr.waddev.music.data

import androidx.paging.testing.asSnapshot
import fr.waddev.music.data.subsonic.Album
import fr.waddev.music.data.subsonic.SubsonicClient
import fr.waddev.music.ui.common.artistLabel
import io.mockk.coEvery
import io.mockk.coVerify
import io.mockk.mockk
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class SubsonicRepositoryTest {
    @Test fun albumsUsePagesOfFifty() = runTest {
        val client = mockk<SubsonicClient>()
        coEvery { client.albums("alphabeticalByName", 0, 50) } returns
            (0 until 50).map { Album("$it", "Album $it") }
        coEvery { client.albums("alphabeticalByName", 50, 50) } returns
            listOf(Album("50", "Album 50"))
        val items = SubsonicRepository(client).albumsPaged().asSnapshot {
            scrollTo(50)
        }
        assertEquals(51, items.size)
        coVerify { client.albums("alphabeticalByName", 0, 50) }
        coVerify { client.albums("alphabeticalByName", 50, 50) }
    }

    @Test fun missingArtistHasReadableLabel() {
        assertEquals("Artiste inconnu", artistLabel(null))
    }
}
