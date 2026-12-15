//! Un fichier audio qu'une feuille CUE découpe, ou ne découpe plus : ses nouvelles pistes
//! prennent la place de ce qu'il avait en base, playlists comprises.

use std::collections::HashSet;

use crate::entity::library::library_files::AudioRow;
use crate::query::track::track_list_row::TrackListRow;
use crate::repository::library::library_album_repository::LibraryAlbumRepository;
use crate::repository::library::library_files_repository::LibraryFilesRepository;
use crate::repository::library::library_track_repository::LibraryTrackRepository;
use crate::repository::playlist::playlist_item_repository::PlaylistItemRepository;
use crate::repository::playlist::track_liked_repository::TrackLikedRepository;
use crate::service::library::scan_analysis::FileAnalysisResult;
use crate::service::library::track_store::save_analysed_to_db;

pub(super) struct Stored {
    /// Pistes écrites, et si elles sont nouvelles.
    pub(super) tracks: Vec<(TrackListRow, bool)>,
    /// Lignes retirées : le fichier entier, ou des pistes que la feuille n'a plus.
    pub(super) removed: usize,
}

/// Écrit toutes les pistes d'un fichier (entier ou découpé) et retire ce qu'elles remplacent,
/// d'un bloc : une erreur laisse la base comme elle était.
pub(super) async fn store(
    conn: &mut sqlx::SqliteConnection,
    library_id: i64,
    library_dir_id: &str,
    audio_path: &str,
    entries: Vec<FileAnalysisResult>,
) -> Result<Stored, String> {
    let failed = |e: sqlx::Error| format!("Pistes CUE de {audio_path} : {e}");
    let mut tx = sqlx::Acquire::begin(conn).await.map_err(failed)?;
    let before: Vec<AudioRow> = LibraryFilesRepository::find_audio_rows(&mut *tx, library_id, audio_path).await.map_err(failed)?;
    let wanted: HashSet<String> = entries.iter().map(|e| e.path.clone()).collect();
    let mut tracks = Vec::with_capacity(entries.len());
    for entry in entries {
        tracks.push(save_analysed_to_db(&mut tx, library_id, Some(library_dir_id.to_string()), entry).await?);
    }

    let (kept, gone): (Vec<_>, Vec<_>) = before.into_iter().partition(|row| wanted.contains(&row.path));
    if !gone.is_empty() {
        // Rien de gardé : le fichier change de forme, les nouvelles pistes prennent sa place.
        let replacing: Vec<String> = if kept.is_empty() { tracks.iter().map(|(t, _)| t.id.clone()).collect() } else { Vec::new() };
        let old: Vec<String> = gone.iter().filter_map(|row| row.track_id.clone()).collect();
        let playlists = PlaylistItemRepository::replace_tracks(&mut tx, &old, &replacing).await.map_err(failed)?;
        if playlists > 0 && replacing.is_empty() {
            tracing::warn!("💿 {audio_path} : pistes absentes de la nouvelle feuille CUE, retirées de {playlists} playlist(s)");
        }
        // Le fichier entier devient ses pistes : elles héritent de sa note et de ses J'aime.
        if let Some(whole) = gone.iter().find(|row| row.path == audio_path) {
            for (track, _) in &tracks {
                if let Some(id) = &whole.track_id {
                    LibraryTrackRepository::copy_rating(&mut *tx, id, &track.id).await.map_err(failed)?;
                }
                TrackLikedRepository::copy_likes(&mut *tx, &whole.path, &track.path).await.map_err(failed)?;
            }
        }
        for row in &gone {
            LibraryFilesRepository::delete_by_id(&mut *tx, &row.id).await.map_err(failed)?;
        }
        for album in gone.iter().filter_map(|row| row.album_id.as_ref()).collect::<HashSet<_>>() {
            LibraryAlbumRepository::delete_if_empty(&mut *tx, album).await.map_err(failed)?;
        }
    }
    tx.commit().await.map_err(failed)?;
    Ok(Stored { tracks, removed: gone.len() })
}
