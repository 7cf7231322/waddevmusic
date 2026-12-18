//! Listes .m3u, .m3u8 et .xspf vues pendant l'analyse des dossiers (#116) : proposées une fois,
//! puis rangées dans le menu « Gérer ».

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::Serialize;
use sqlx::SqlitePool;

use crate::app::platform::runtime::spawn_blocking;
use crate::core::playlist::m3u::exact_key;
use crate::repository::library::library_dirs_repository::LibraryDirRepository;
use crate::repository::library::library_repository::LibraryRepository;
use crate::repository::playlist::cover_repository::CoverRepository;
use crate::repository::playlist::found_playlist_repository::{FoundPlaylistRepository, FoundPlaylistRow};
use crate::repository::playlist::playlist_item_repository::PlaylistItemRepository;
use crate::repository::playlist::playlist_repository::PlaylistRepository;
use crate::service::playlist::m3u_service::{self, LocalIndex, M3uImport, ReadList};
use crate::utils::files::reader::Listing;

/// Une liste à proposer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FoundList {
    pub id: i64,
    pub name: String,
    /// Chemin depuis le dossier de la bibliothèque.
    pub file: String,
    pub total: usize,
    pub found: usize,
    pub covers: Vec<String>,
    /// Laissée de côté lors d'un import précédent.
    pub refused: bool,
}

/// Les listes d'une bibliothèque, et son dossier s'il n'y en a qu'un en cause.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct FoundLists {
    pub folder: Option<String>,
    pub lists: Vec<FoundList>,
}

/// Note les listes d'un dossier entièrement parcouru ; celles qui n'y sont plus sont oubliées.
pub async fn record(pool: &SqlitePool, library_id: i64, directory: &str, listing: &Listing) -> Result<(), sqlx::Error> {
    let known = FoundPlaylistRepository::all(pool, library_id).await?;
    if known.is_empty() && listing.playlists.is_empty() {
        return Ok(());
    }
    let exported: HashSet<String> = FoundPlaylistRepository::exported_files(pool).await?.iter().map(|p| exact_key(p)).collect();
    let present: HashMap<String, String> = listing.playlists.iter().map(|p| p.to_string_lossy().into_owned()).map(|p| (exact_key(&p), p)).filter(|(k, _)| !exported.contains(k)).collect();
    let seen: HashSet<String> = known.iter().map(|r| exact_key(&r.path)).collect();
    for (key, path) in &present {
        if !seen.contains(key) {
            FoundPlaylistRepository::add(pool, library_id, path).await?;
        }
    }
    for row in known {
        let path = Path::new(&row.path);
        let unread = listing.unreadable.iter().any(|d| path.starts_with(d));
        if path.starts_with(directory) && !unread && !present.contains_key(&exact_key(&row.path)) {
            FoundPlaylistRepository::remove(pool, row.id).await?;
        }
    }
    Ok(())
}

/// Listes nouvelles à annoncer, et leur dossier s'il n'y en a qu'un en cause.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FoundNews {
    pub count: usize,
    pub folder: Option<String>,
}

/// Fin d'analyse : les listes nouvelles passent « à annoncer ».
pub async fn sort_new(pool: &SqlitePool, library_id: i64) {
    if let Err(e) = try_sort_new(pool, library_id).await {
        tracing::warn!("🎵 Playlists trouvées non lues : {e}");
    }
}

async fn try_sort_new(pool: &SqlitePool, library_id: i64) -> Result<(), String> {
    if !FoundPlaylistRepository::open(pool, library_id).await.map_err(text)?.iter().any(|r| r.status == "new") {
        return Ok(());
    }
    let new: Vec<_> = review(pool, library_id).await?.into_iter().filter(|(row, _)| row.status == "new").collect();
    // Sans un seul titre connu, rien à proposer : relues à la prochaine analyse.
    if new.iter().all(|(_, list)| list.ids.is_empty()) {
        return Ok(());
    }
    for (row, _) in new {
        FoundPlaylistRepository::set_status(pool, row.id, "fresh").await.map_err(text)?;
    }
    Ok(())
}

/// Le message de fin d'analyse, rendu une seule fois : la page qui le demande l'affiche.
pub async fn news(pool: &SqlitePool, library_id: i64) -> Result<Option<FoundNews>, String> {
    let fresh: Vec<_> = FoundPlaylistRepository::open(pool, library_id).await.map_err(text)?.into_iter().filter(|r| r.status == "fresh").collect();
    if fresh.is_empty() {
        return Ok(None);
    }
    for row in &fresh {
        FoundPlaylistRepository::set_status(pool, row.id, "later").await.map_err(text)?;
    }
    let folder = common_folder(pool, library_id, fresh.iter().map(|row| row.path.as_str())).await.map(|d| folder_name(&d));
    Ok(Some(FoundNews { count: fresh.len(), folder }))
}

pub async fn count(pool: &SqlitePool, library_id: i64) -> i64 {
    FoundPlaylistRepository::count(pool, library_id).await.unwrap_or(0)
}

/// Les listes en attente, avec leurs titres retrouvés et leurs pochettes.
pub async fn load(pool: &SqlitePool, library_id: i64) -> Result<FoundLists, String> {
    let rows = review(pool, library_id).await?;
    let dirs = LibraryDirRepository::active_paths(pool, library_id).await.map_err(text)?;
    let folder = common_folder(pool, library_id, rows.iter().map(|(row, _)| row.path.as_str())).await.map(|d| folder_name(&d));
    let mut lists = Vec::with_capacity(rows.len());
    for (row, list) in rows {
        let file = dirs.iter().find_map(|d| Path::new(&row.path).strip_prefix(d).ok()).map_or_else(|| row.path.clone(), |p| p.to_string_lossy().into_owned());
        lists.push(FoundList {
            id: row.id,
            file,
            total: list.total(),
            found: list.ids.len(),
            covers: covers(pool, &list.ids).await,
            refused: row.status == "refused",
            name: list.name,
        });
    }
    Ok(FoundLists { folder, lists })
}

/// Le bilan d'un import : les fichiers sans playlist sont nommés.
#[derive(Debug, Default, Serialize)]
pub struct FoundImport {
    pub imported: Vec<M3uImport>,
    pub skipped: Vec<String>,
}

/// Importe les listes choisies ; les autres ne sont plus proposées d'office.
pub async fn import(pool: &SqlitePool, library_id: i64, chosen: &[i64], refused: &[i64]) -> Result<FoundImport, String> {
    let profile = LibraryRepository::find_library_by_id(pool, library_id).await.map_err(text)?.profile_id;
    let index = LocalIndex::load(pool, profile).await.map_err(text)?;
    let mut report = FoundImport::default();
    for row in FoundPlaylistRepository::open(pool, library_id).await.map_err(text)? {
        if refused.contains(&row.id) {
            FoundPlaylistRepository::set_status(pool, row.id, "refused").await.map_err(text)?;
        } else if chosen.contains(&row.id) {
            let done = match std::fs::read(&row.path) {
                Ok(content) => m3u_service::create(pool, profile, m3u_service::read(&index, Path::new(&row.path), content)).await?,
                Err(e) => {
                    tracing::warn!("Playlist illisible : {}: {e}", row.path);
                    None
                }
            };
            match done {
                Some(list) => {
                    FoundPlaylistRepository::set_status(pool, row.id, "imported").await.map_err(text)?;
                    report.imported.push(list);
                }
                None => report.skipped.push(folder_name(&row.path)),
            }
        }
    }
    Ok(report)
}

/// Les premières pochettes d'une liste, une par album.
async fn covers(pool: &SqlitePool, ids: &[String]) -> Vec<String> {
    let ids = &ids[..ids.len().min(200)];
    let found: HashMap<String, String> = CoverRepository::of_tracks(pool, ids).await.unwrap_or_default().into_iter().collect();
    let mut covers: Vec<String> = Vec::new();
    for cover in ids.iter().filter_map(|id| found.get(id)) {
        if covers.len() < 4 && !covers.contains(cover) {
            covers.push(cover.clone());
        }
    }
    covers
}

fn text(error: sqlx::Error) -> String {
    error.to_string()
}

/// Relit les listes en attente ; celles déjà importées, ou qui ne listent que leur album, sont rangées.
async fn review(pool: &SqlitePool, library_id: i64) -> Result<Vec<(FoundPlaylistRow, ReadList)>, String> {
    let rows = FoundPlaylistRepository::open(pool, library_id).await.map_err(text)?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let profile = LibraryRepository::find_library_by_id(pool, library_id).await.map_err(text)?.profile_id;
    let index = LocalIndex::load(pool, profile).await.map_err(text)?;
    let read = spawn_blocking(move || rows.into_iter().filter_map(|row| Some((m3u_service::read(&index, Path::new(&row.path), std::fs::read(&row.path).ok()?), row))).collect::<Vec<_>>()).await.unwrap_or_default();
    let mut out = Vec::with_capacity(read.len());
    for (list, row) in read {
        let status = if list.ids.is_empty() {
            None
        } else if already_there(pool, profile, &list).await.map_err(text)? {
            Some("imported")
        } else if is_album_list(Path::new(&row.path), &FoundPlaylistRepository::places(pool, &list.ids).await.map_err(text)?) {
            Some("album")
        } else {
            None
        };
        match status {
            Some(status) => FoundPlaylistRepository::set_status(pool, row.id, status).await.map_err(text)?,
            None => out.push((row, list)),
        }
    }
    Ok(out)
}

/// Une playlist du profil porte ce nom et ces titres.
async fn already_there(pool: &SqlitePool, profile: i64, list: &ReadList) -> Result<bool, sqlx::Error> {
    match PlaylistRepository::find_id_by_name(pool, profile, &list.name).await? {
        Some(id) => Ok(PlaylistItemRepository::track_ids(pool, id).await? == list.ids),
        None => Ok(false),
    }
}

/// « 00-album.m3u » : tous ses titres sont d'un même album, rangé dans le dossier de la liste.
fn is_album_list(list: &Path, places: &[(Option<String>, String)]) -> bool {
    let (Some(dir), Some((Some(album), _))) = (list.parent(), places.first()) else { return false };
    places.iter().all(|(a, path)| a.as_ref() == Some(album) && Path::new(path).starts_with(dir))
}

/// Le dossier suivi qui contient toutes ces listes.
async fn common_folder(pool: &SqlitePool, library_id: i64, files: impl Iterator<Item = &str>) -> Option<String> {
    let dirs = LibraryDirRepository::active_paths(pool, library_id).await.ok()?;
    let files: Vec<&str> = files.collect();
    dirs.into_iter().find(|d| files.iter().all(|f| Path::new(f).starts_with(d)))
}

fn folder_name(dir: &str) -> String {
    Path::new(dir).file_name().map_or_else(|| dir.to_string(), |n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests;
