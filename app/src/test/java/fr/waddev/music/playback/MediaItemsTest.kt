package fr.waddev.music.playback

import fr.waddev.music.data.subsonic.Song
import org.junit.Assert.*
import org.junit.Test

class MediaItemsTest {
    @Test fun missingMetadataIsSafeWithoutAndroid() {
        val metadata = Song("1", "Titre").playbackMetadata()
        assertEquals("", metadata.album)
        assertEquals("", metadata.artist)
        assertNull(metadata.coverArt)
        assertEquals(0L, metadata.durationMs)
        assertEquals(106000L, Song("2", "Titre", duration = 106).playbackMetadata().durationMs)
    }
}
