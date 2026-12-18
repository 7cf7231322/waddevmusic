//! Les albums présents en plusieurs qualités : ce que le client réunit, et les choix du profil.

use sqlx::SqlitePool;

use crate::core::album_versions::pairing::{AlbumVersions, VersionInput};
use crate::core::album_versions::sound::Sound;
use crate::repository::library::library_version_repository::{LibraryVersionRepository, VersionRow};
use crate::service::library::album_folder::SPLIT_MARKER;

#[cfg(test)]
mod tests;

/// Un album séparé à la main ne se mélange plus aux autres.
fn input(row: VersionRow) -> VersionInput {
    // Deux bibliothèques restent à part, comme leurs listes.
    let split = if row.album_dir.contains(SPLIT_MARKER) { row.album_id.clone() } else { row.library_id.to_string() };
    VersionInput {
        sound: Sound::of(&row.audio_format, row.bits_per_sample, row.sample_rate, row.bitrate),
        family: (row.title_normalized, row.artist_id, split),
        id: row.id,
        path: row.path,
        title: row.title,
        album_id: row.album_id,
        album_choice: row.album_choice,
        picked: row.picked,
        disc_number: row.disc_number,
        track_number: row.track_number,
        duration: row.duration,
        size: row.size,
    }
}

pub async fn get(pool: &SqlitePool, profil_id: i64) -> Result<AlbumVersions, String> {
    let rows = LibraryVersionRepository::find_rows(pool, profil_id).await.map_err(|e| format!("Lecture des qualités des albums impossible : {e}"))?;
    let inputs: Vec<VersionInput> = rows.into_iter().map(input).collect();
    tokio::task::spawn_blocking(move || AlbumVersions::build(&inputs)).await.map_err(|e| format!("Rapprochement des qualités impossible : {e}"))
}

pub async fn set_album(pool: &SqlitePool, profil_id: i64, albums: &[String], sound: Option<&str>) -> Result<(), String> {
    let failed = |e: sqlx::Error| format!("Choix de la qualité de l'album impossible : {e}");
    let mut tx = pool.begin().await.map_err(failed)?;
    LibraryVersionRepository::set_album(&mut tx, profil_id, albums, sound).await.map_err(failed)?;
    tx.commit().await.map_err(failed)
}

pub async fn set_song(pool: &SqlitePool, profil_id: i64, files: &[String], picked: Option<&str>) -> Result<(), String> {
    let failed = |e: sqlx::Error| format!("Choix de la qualité du titre impossible : {e}");
    let mut tx = pool.begin().await.map_err(failed)?;
    LibraryVersionRepository::set_song(&mut tx, profil_id, files, picked).await.map_err(failed)?;
    tx.commit().await.map_err(failed)
}
