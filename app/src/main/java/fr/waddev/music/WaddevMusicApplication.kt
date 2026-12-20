package fr.waddev.music

import android.app.Application
import coil.ImageLoader
import coil.ImageLoaderFactory
import coil.disk.DiskCache

class WaddevMusicApplication : Application(), ImageLoaderFactory {
    override fun newImageLoader(): ImageLoader = ImageLoader.Builder(this)
        .diskCache {
            DiskCache.Builder().directory(cacheDir.resolve("covers"))
                .maxSizeBytes(100L * 1024 * 1024).build()
        }.build()
}
