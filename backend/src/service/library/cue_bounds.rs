//! Où commence et finit une piste CUE dans son fichier : les bornes notées par le scan, lues
//! par les fils qui ouvrent le son (hors du runtime async).

use std::io;
use std::sync::OnceLock;

use karbon_audio::library::TrackRef;
use sqlx::SqlitePool;
use tokio::runtime::Handle;

use crate::core::cue::bounds::CueBounds;
use crate::core::cue::virtual_path;
use crate::repository::library::library_cache_repository::LibraryCacheRepository;

static CONTEXT: OnceLock<(Handle, SqlitePool)> = OnceLock::new();

/// Au démarrage, dans le runtime.
pub fn init(pool: &SqlitePool) {
    let _ = CONTEXT.set((Handle::current(), pool.clone()));
}

/// Les bornes de la piste à lire ; `None` pour un fichier entier ou une piste d'image SACD.
/// Bloquant : jamais depuis une tâche async.
pub fn of(track: &TrackRef) -> io::Result<Option<CueBounds>> {
    let path = track.path.to_string_lossy();
    if !virtual_path::is_virtual(&path) {
        return Ok(None);
    }
    find(&path).map(Some)
}

pub fn find(path: &str) -> io::Result<CueBounds> {
    #[cfg(test)]
    if let Some(known) = tests_registry().lock().unwrap().get(path) {
        return Ok(*known);
    }
    let (handle, pool) = CONTEXT.get().ok_or_else(|| io::Error::other("Base non prête"))?;
    let tags = handle.block_on(LibraryCacheRepository::find_extra_tags(pool, path)).map_err(io::Error::other)?;
    tags.as_deref()
        .and_then(CueBounds::from_extra_tags)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("Piste CUE inconnue : {path}")))
}

/// Les bornes des tests, chacun sur ses propres chemins (pas de base commune).
#[cfg(test)]
pub fn tests_registry() -> &'static std::sync::Mutex<std::collections::HashMap<String, CueBounds>> {
    static KNOWN: OnceLock<std::sync::Mutex<std::collections::HashMap<String, CueBounds>>> = OnceLock::new();
    KNOWN.get_or_init(Default::default)
}
