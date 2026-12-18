//! Import de playlists .m3u / .m3u8 / .xspf (foobar2000, VLC, Winamp…) et export en .m3u.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::Serialize;
use sqlx::SqlitePool;

use crate::core::cue::bounds::CueBounds;
use crate::core::cue::model::frames_to_seconds;
use crate::core::cue::virtual_path;
use crate::core::playlist::m3u::{self, CuePart, M3uEntry};
use crate::core::playlist::xspf::{self, Xspf};
use crate::query::playlist::playlist_track_row::PlaylistTrackRow;
use crate::repository::library::library_cache_repository::LibraryCacheRepository;
use crate::repository::library::library_track_repository::LibraryTrackRepository;
use crate::repository::playlist::playlist_item_repository::PlaylistItemRepository;
use crate::repository::playlist::playlist_repository::PlaylistRepository;
use crate::utils::files::track_path;

#[derive(Debug, Serialize)]
pub struct M3uImport {
    pub name: String,
    pub playlist_id: i64,
    /// Morceaux retrouvés dans la bibliothèque.
    pub added: usize,
    /// Lignes de la liste sans morceau correspondant.
    pub missing: usize,
}

/// Texte d'une liste : UTF-8, sinon Latin-1 (vieilles .m3u de Winamp).
fn decode_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| e.into_bytes().iter().map(|&b| b as char).collect())
}

/// Les morceaux du profil : par chemin exact (sans la casse) et par dossier/fichier.
pub struct LocalIndex {
    exact: HashMap<String, String>,
    /// Une fin de chemin partagée par deux morceaux est ambiguë : écartée.
    tails: HashMap<String, Option<String>>,
}

impl LocalIndex {
    pub async fn load(pool: &SqlitePool, profile_id: i64) -> Result<Self, sqlx::Error> {
        let rows = LibraryTrackRepository::find_local_paths_by_profile(pool, profile_id).await?;
        let mut index = Self { exact: HashMap::new(), tails: HashMap::new() };
        for (path, id) in rows {
            index.tails.entry(m3u::tail_key(&path)).and_modify(|v| *v = None).or_insert_with(|| Some(id.clone()));
            index.exact.insert(m3u::exact_key(&path), id);
        }
        Ok(index)
    }

    fn find(&self, path: &str) -> Option<&String> {
        self.exact.get(&m3u::exact_key(path)).or_else(|| self.tails.get(&m3u::tail_key(path))?.as_ref())
    }
}

/// Une liste lue et ses morceaux retrouvés ; rien n'est écrit.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadList {
    pub name: String,
    /// Morceaux de la bibliothèque, dans l'ordre et sans doublon.
    pub ids: Vec<String>,
    pub missing: usize,
}

impl ReadList {
    pub fn total(&self) -> usize {
        self.ids.len() + self.missing
    }
}

/// `file` : le nom d'origine de la liste, et son dossier si elle est sur le serveur.
pub fn read(index: &LocalIndex, file: &Path, content: Vec<u8>) -> ReadList {
    let text = decode_text(content);
    let base = file.parent().unwrap_or(Path::new(""));
    let Xspf { title, paths } = if xspf::is_xspf(&text) { xspf::parse(&text, base) } else { Xspf { title: None, paths: m3u::parse(&text, base) } };
    let mut ids: Vec<String> = Vec::new();
    let mut seen: HashSet<&String> = HashSet::new();
    let mut missing = 0;
    for p in &paths {
        match index.find(&p.to_string_lossy()) {
            Some(id) if seen.insert(id) => ids.push(id.clone()),
            Some(_) => {}
            None => missing += 1,
        }
    }
    let stem = title.or_else(|| file.file_stem().map(|s| s.to_string_lossy().into_owned())).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Playlist".into());
    ReadList { name: stem.trim().to_string(), ids, missing }
}

/// Nom libre parmi les playlists du profil : « Nom », sinon « Nom (2) »…
async fn free_name(pool: &SqlitePool, profile_id: i64, wanted: &str) -> Result<String, sqlx::Error> {
    let taken = PlaylistRepository::names_lowercase(pool, profile_id).await?;
    let mut name = wanted.to_string();
    let mut n = 1;
    while taken.contains(&name.to_lowercase()) {
        n += 1;
        name = format!("{wanted} ({n})");
    }
    Ok(name)
}

/// Une liste envoyée devient une playlist ; `None` si aucun de ses titres n'est dans la bibliothèque :
/// rien n'est créé.
pub async fn import(pool: &SqlitePool, profile_id: i64, file: &Path, content: Vec<u8>) -> Result<Option<M3uImport>, String> {
    let index = LocalIndex::load(pool, profile_id).await.map_err(|e| e.to_string())?;
    create(pool, profile_id, read(&index, file, content)).await
}

/// Crée la playlist d'une liste lue, sauf si elle serait vide.
pub async fn create(pool: &SqlitePool, profile_id: i64, list: ReadList) -> Result<Option<M3uImport>, String> {
    let ReadList { name, ids, missing } = list;
    if ids.is_empty() {
        return Ok(None);
    }
    let name = free_name(pool, profile_id, &name).await.map_err(|e| e.to_string())?;
    let playlist = PlaylistRepository::insert_playlist(pool, profile_id, None, name.clone(), None, "#8b5cf6".into(), "mynaui:music".into(), None, 0)
        .await
        .map_err(|e| e.to_string())?;
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    for (i, id) in ids.iter().enumerate() {
        PlaylistItemRepository::insert_playlist_item(&mut *tx, playlist.id, id.clone(), i as i64).await.map_err(|e| e.to_string())?;
    }
    PlaylistRepository::recalculate_stats(&mut *tx, playlist.id).await.map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(Some(M3uImport { name, playlist_id: playlist.id, added: ids.len(), missing }))
}

/// Un morceau tel qu'il s'écrit, chemin complet ; `None` sans chemin, ou pour une piste d'image
/// SACD (`album.iso#sacd:stereo/3`), qu'aucun autre lecteur ne sait ouvrir.
pub(super) async fn entry(pool: &SqlitePool, t: &PlaylistTrackRow) -> Option<M3uEntry> {
    let path = t.path.clone().filter(|p| !track_path::is_image_track(p))?;
    let label = match (&t.artist_name, &t.title) {
        (Some(a), Some(ti)) => format!("{a} - {ti}"),
        (None, Some(ti)) => ti.clone(),
        _ => Path::new(track_path::fs_path(&path)).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
    };
    let Some((audio, number)) = virtual_path::parse(&path) else {
        return Some(M3uEntry { path, duration: t.duration, label, part: None });
    };
    // Piste CUE : le fichier de l'album, et le passage à y lire.
    let bounds = CueBounds::from_extra_tags(&LibraryCacheRepository::find_extra_tags(pool, &path).await.ok()??)?;
    let part = CuePart { number, start: frames_to_seconds(bounds.start), end: bounds.end.map(frames_to_seconds) };
    Some(M3uEntry { path: audio.to_string(), duration: t.duration, label, part: Some(part) })
}

/// Écrit les morceaux dans `dest` ; ceux qu'[`entry`] écarte sont laissés de côté.
/// Rend (écrits, laissés de côté).
pub async fn export(pool: &SqlitePool, tracks: &[PlaylistTrackRow], dest: &Path) -> Result<(usize, usize), String> {
    let mut entries: Vec<M3uEntry> = Vec::with_capacity(tracks.len());
    for track in tracks {
        entries.extend(entry(pool, track).await);
    }
    std::fs::write(dest, m3u::build(&entries)).map_err(|e| format!("{} : {e}", dest.display()))?;
    Ok((entries.len(), tracks.len() - entries.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    #[tokio::test]
    async fn an_m3u_from_another_machine_finds_the_tracks() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'Socle')").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO library (id, profil_id, name) VALUES (5, 1, 'L')").execute(&pool).await.unwrap();
        for (i, p) in ["S:/Musique/Queen/01 Bohemian.flac", "S:/Musique/Queen/02 Love.flac"].iter().enumerate() {
            sqlx::query("INSERT INTO library_files (id, library_id, path, filename) VALUES (?, 5, ?, 'x')").bind(format!("f{i}")).bind(p).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, title, title_normalized, duration) VALUES (?, 5, ?, 't', 't', 100)")
                .bind(format!("t{i}")).bind(format!("f{i}")).execute(&pool).await.unwrap();
        }
        let dir = std::env::temp_dir().join(format!("rm-m3u-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Soirée.m3u8");
        // Exacte (autre casse), même fin de chemin sur un autre disque, absente, doublon.
        std::fs::write(&file, "#EXTM3U\ns:/musique/queen/01 bohemian.flac\nD:\\Old\\Queen\\02 Love.flac\n/x/absent.mp3\nS:/Musique/Queen/01 Bohemian.flac\n").unwrap();
        let r = import(&pool, 1, &file, std::fs::read(&file).unwrap()).await.unwrap().unwrap();
        assert_eq!((r.name.as_str(), r.added, r.missing), ("Soirée", 2, 1));
        // Même nom : suffixé.
        assert_eq!(import(&pool, 1, &file, std::fs::read(&file).unwrap()).await.unwrap().unwrap().name, "Soirée (2)");
        let count: i64 = sqlx::query_scalar("SELECT track_count FROM playlists WHERE id = ?").bind(r.playlist_id).fetch_one(&pool).await.unwrap();
        assert_eq!(count, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn row(id: &str, path: Option<&str>) -> PlaylistTrackRow {
        PlaylistTrackRow {
            playlist_item_id: 0, playlist_id: 1, sort_index: 0, library_track_id: id.into(),
            title: Some(id.into()), duration: Some(60.0), play_count: 0, track_number: None, disc_number: None,
            album_id: None, album_title: None, artist_id: None, artist_name: None,
            path: path.map(Into::into), thumbnail_path: None,
        }
    }

    /// Exportées puis réimportées : les mêmes pistes, pas l'album entier.
    #[tokio::test]
    async fn cue_tracks_go_out_and_come_back() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'Socle')").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO library (id, profil_id, name) VALUES (5, 1, 'L')").execute(&pool).await.unwrap();
        let audio = "S:/Musique/Orbite/Album.opus";
        for (n, bounds) in [(1, r#"{"cue":{"start":0,"end":150}}"#), (2, r#"{"cue":{"start":150,"end":376}}"#), (3, r#"{"cue":{"start":376,"end":null}}"#)] {
            let path = virtual_path::build(audio, n);
            sqlx::query("INSERT INTO library_files (id, library_id, path, filename) VALUES (?, 5, ?, 'x')").bind(format!("f{n}")).bind(&path).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, title, title_normalized, duration) VALUES (?, 5, ?, 't', 't', 100)")
                .bind(format!("t{n}")).bind(format!("f{n}")).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_cache (path, extra_tags) VALUES (?, ?)").bind(&path).bind(bounds).execute(&pool).await.unwrap();
        }
        let dest = std::env::temp_dir().join(format!("rm-m3u-cue-{}.m3u8", uuid::Uuid::new_v4()));
        let tracks = [row("c", Some(&format!("{audio}#cue/3"))), row("b", Some(&format!("{audio}#cue/2")))];
        assert_eq!(export(&pool, &tracks, &dest).await.unwrap(), (2, 0));
        assert_eq!(
            std::fs::read_to_string(&dest).unwrap(),
            "#EXTM3U\n#EXTINF:60,c\n#EXTVLCOPT:start-time=5.013\n#RUSTMUSIC-CUE:3\nS:/Musique/Orbite/Album.opus\n\
             #EXTINF:60,b\n#EXTVLCOPT:start-time=2.000\n#EXTVLCOPT:stop-time=5.013\n#RUSTMUSIC-CUE:2\nS:/Musique/Orbite/Album.opus\n"
        );
        let ids = |playlist: i64| sqlx::query_scalar::<_, String>("SELECT library_track_id FROM playlist_items WHERE playlist_id = ? ORDER BY sort_index").bind(playlist).fetch_all(&pool);
        let back = import(&pool, 1, &dest, std::fs::read(&dest).unwrap()).await.unwrap().unwrap();
        assert_eq!((back.added, back.missing), (2, 0));
        assert_eq!(ids(back.playlist_id).await.unwrap(), ["t3", "t2"]);
        // Liste écrite sur un autre ordinateur : par dossier/fichier et numéro.
        std::fs::write(&dest, "#EXTM3U\n#RUSTMUSIC-CUE:1\n../Orbite/Album.opus\n").unwrap();
        assert_eq!(ids(import(&pool, 1, &dest, std::fs::read(&dest).unwrap()).await.unwrap().unwrap().playlist_id).await.unwrap(), ["t1"]);
        let _ = std::fs::remove_file(&dest);
    }

    /// Aucun titre connu : pas de playlist vide.
    #[tokio::test]
    async fn a_list_without_a_known_track_creates_nothing() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'Socle')").execute(&pool).await.unwrap();
        for name in ["Vieux.m3u", "Vieux.m3u8", "Vieux.xspf"] {
            assert!(import(&pool, 1, Path::new(name), b"/x/absent.mp3\n".to_vec()).await.unwrap().is_none());
        }
        assert_eq!(sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM playlists").fetch_one(&pool).await.unwrap(), 0);
    }

    #[tokio::test]
    async fn sacd_image_tracks_are_left_aside_like_tracks_without_path() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        let tracks = [
            row("a", Some("/m/a.flac")),
            row("b", Some("/m/Album.iso#sacd:stereo/2")),
            row("c", None),
        ];
        let dest = std::env::temp_dir().join(format!("rm-m3u-sacd-{}.m3u8", uuid::Uuid::new_v4()));
        assert_eq!(export(&pool, &tracks, &dest).await.unwrap(), (1, 2));
        let written = std::fs::read_to_string(&dest).unwrap();
        assert!(written.contains("/m/a.flac") && !written.contains("#sacd:"));
        let _ = std::fs::remove_file(&dest);
    }

    /// VLC nomme toutes ses listes « Playlist » : c'est le nom du fichier qui compte.
    #[tokio::test]
    async fn an_xspf_gives_its_tracks_in_order_and_its_name() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
        sqlx::query("INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'Socle')").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO library (id, profil_id, name) VALUES (5, 1, 'L')").execute(&pool).await.unwrap();
        // Deux albums aux mêmes « CD1/01.flac » : seul le chemin complet les départage.
        for (i, p) in ["S:/Musique/A/CD1/01.flac", "S:/Musique/B/CD1/01.flac", "S:/Musique/B/CD1/02 été.flac"].iter().enumerate() {
            sqlx::query("INSERT INTO library_files (id, library_id, path, filename) VALUES (?, 5, ?, 'x')").bind(format!("f{i}")).bind(p).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, title, title_normalized, duration) VALUES (?, 5, ?, 't', 't', 100)")
                .bind(format!("t{i}")).bind(format!("f{i}")).execute(&pool).await.unwrap();
        }
        let list = |vlc: &str, title: &str| {
            let tracks: String = ["file:///D:/Vieux/CD1/02%20%C3%A9t%C3%A9.flac", "file:///S:/Musique/B/CD1/01.flac", "file:///S:/absent.flac", "https://x.example/r.mp3"]
                .iter()
                .map(|l| format!("<track><location>{l}</location></track>"))
                .collect();
            format!("<?xml version=\"1.0\"?><playlist version=\"1\"{vlc}><title>{title}</title><trackList>{tracks}</trackList></playlist>")
        };
        let vlc = list(" xmlns:vlc=\"http://www.videolan.org/vlc/playlist/ns/0/\"", "Playlist");
        let r = import(&pool, 1, Path::new("Route.xspf"), vlc.into_bytes()).await.unwrap().unwrap();
        assert_eq!((r.name.as_str(), r.added, r.missing), ("Route", 2, 1));
        let ids: Vec<String> = sqlx::query_scalar("SELECT library_track_id FROM playlist_items WHERE playlist_id = ? ORDER BY sort_index").bind(r.playlist_id).fetch_all(&pool).await.unwrap();
        assert_eq!(ids, ["t2", "t1"]);
        let named = import(&pool, 1, Path::new("Route.xspf"), list("", "Soirée d'été").into_bytes()).await.unwrap().unwrap();
        assert_eq!(named.name, "Soirée d'été");
    }
}
