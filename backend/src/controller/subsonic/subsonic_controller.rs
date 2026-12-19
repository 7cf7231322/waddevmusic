//! API compatible Subsonic (`/rest/{méthode}` ou `/rest/{méthode}.view`) pour les
//! applications mobiles existantes : DSub, Symfonium, play:Sub, Substreamer…
//!
//! Un accès d'application est lié à un profil (Réglages › Applications) : les
//! « dossiers musicaux » sont ses bibliothèques, et chaque identifiant reçu est
//! vérifié comme appartenant à l'une d'elles. Identifiants : `ar-{bibliothèque}-{artiste}`,
//! `al-{album}`, `tr-{morceau}`, `pl-{playlist}`.

use std::collections::{BTreeMap, HashMap, HashSet};

use axum::body::Bytes;
use axum::extract::{Path, RawQuery, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use karbon::error::AppResult;
use karbon::http::AppState;
use karbon_audio::streaming::{StreamFormat, StreamOptions};
use serde_json::{Value, json};
use sqlx::SqlitePool;

use crate::controller::stream::download_name;
use crate::core::cue::virtual_path;
use crate::service::library::{catalog, genre_mix, library_management, search_service};
use crate::service::scrobble::scrobble_accounts;
use crate::service::playlist::{playlist_service, playlist_view};
use crate::entity::library::library::Library;
use crate::query::album::album_list_row::AlbumListRow;
use crate::query::track::track_list_row::TrackListRow;
use crate::repository::library::library_access_repository::LibraryAccessRepository;
use crate::repository::subsonic::{SubsonicCredential, SubsonicRepository};
use crate::service::subsonic::subsonic_service::{Params, SubsonicError, authenticate, respond};
use crate::utils::files::track_path;
use crate::utils::http::audio_response::{audio_response, download_response, lossy_bitrate};
use crate::utils::library::thumbnail_helper::resolve_thumbnail;

type Outcome = Result<Value, SubsonicError>;

/// Le profil appelant et ses bibliothèques.
struct Caller {
    profile_id: i64,
    login: String,
    libraries: Vec<Library>,
}

impl Caller {
    fn owns(&self, library_id: i64) -> bool {
        self.libraries.iter().any(|l| l.id == library_id)
    }

    /// Les bibliothèques visées (`musicFolderId`, sinon toutes).
    fn scope(&self, params: &Params) -> Vec<i64> {
        match params.get("musicFolderId").and_then(|v| v.parse::<i64>().ok()) {
            Some(id) if self.owns(id) => vec![id],
            _ => self.libraries.iter().map(|l| l.id).collect(),
        }
    }
}

fn db(e: impl std::fmt::Display) -> SubsonicError {
    SubsonicError::generic(e.to_string())
}

fn prefixed<'a>(id: &'a str, prefix: &str) -> Result<&'a str, SubsonicError> {
    id.strip_prefix(prefix).ok_or_else(|| SubsonicError::not_found("Élément"))
}

// ─── Conversions vers les entrées Subsonic ───

/// Débit en kbit/s : certains formats l'enregistrent en bit/s.
fn as_kbps(bitrate: i32) -> i32 {
    if bitrate > 10_000 { bitrate / 1000 } else { bitrate }
}

/// Le flux Subsonic suit la règle d'un navigateur : FLAC et WAVE jusqu'à 24 bits, MP3,
/// AAC, Vorbis et Opus partent tels quels, le reste (DSD, SACD, ALAC, APE, WMA…) en FLAC.
/// Dit d'après la fiche (format, profondeur), sans rouvrir le fichier. Une piste de feuille
/// CUE n'est qu'un passage : toujours convertie.
fn served_as_is(row: &TrackListRow) -> bool {
    if track_path::is_virtual(&row.path) {
        return false;
    }
    let up_to_24 = row.bits_per_sample.is_none_or(|bits| bits <= 24);
    match row.audio_format.as_deref() {
        Some("FLAC" | "WAV") => up_to_24,
        Some("MP3" | "AAC" | "OGG" | "OPUS") => true,
        Some(_) => false,
        None => matches!(row.extension.trim_start_matches('.').to_ascii_lowercase().as_str(), "mp3" | "ogg" | "opus"),
    }
}

pub(crate) fn song(row: &TrackListRow) -> Value {
    let suffix = row.extension.trim_start_matches('.').to_ascii_lowercase();
    let mut song = json!({
        "id": format!("tr-{}", row.id),
        "isDir": false,
        "title": row.title,
        "size": row.size,
        "suffix": suffix,
        "contentType": row.mime_type.clone().unwrap_or_else(|| "audio/flac".into()),
        "type": "music",
        "mediaType": "song",
        "discNumber": row.disc_number,
        "playCount": row.play_count,
        "created": row.created_at.to_rfc3339(),
        "path": row.filename,
    });
    let map = song.as_object_mut().expect("objet");
    let mut put = |key: &str, value: Value| {
        if !value.is_null() {
            map.insert(key.into(), value);
        }
    };
    // Converti au fil de l'eau : le client doit savoir ce qu'il recevra vraiment.
    let cue = virtual_path::is_virtual(&row.path);
    if !cue && !served_as_is(row) {
        put("transcodedSuffix", json!("flac"));
        put("transcodedContentType", json!("audio/flac"));
    }
    put("album", json!(row.album));
    put("artist", json!(row.artist));
    put("track", json!(row.track_number));
    put("year", json!(row.year.as_deref().and_then(|y| y.get(..4)).and_then(|y| y.parse::<i32>().ok())));
    put("genre", json!(row.genre));
    put("duration", json!(row.duration.map(|d| d.round() as i64)));
    put("bitRate", json!(row.bitrate.map(as_kbps)));
    put("bitDepth", json!(row.bits_per_sample));
    put("samplingRate", json!(row.sample_rate));
    put("channelCount", json!(row.channels));
    put("userRating", json!(row.rating.map(|r| r.round() as i64)));
    if let Some(album) = &row.album_id {
        put("parent", json!(format!("al-{album}")));
        put("albumId", json!(format!("al-{album}")));
        if row.album.as_deref().is_some_and(|a| !a.trim().is_empty() && !a.trim().eq_ignore_ascii_case("unknown")) {
            put("coverArt", json!(format!("al-{album}")));
        } else {
            put("coverArt", json!(format!("tr-{}", row.id)));
        }
    } else {
        put("coverArt", json!(format!("tr-{}", row.id)));
    }
    if row.favorite {
        put("starred", json!(row.updated_at.to_rfc3339()));
    }
    if cue {
        // Aucun fichier d'origine : un FLAC, de taille inconnue, au nom propre à la piste.
        put("suffix", json!("flac"));
        put("contentType", json!("audio/flac"));
        put("path", json!(download_name(&row.path, "audio/flac")));
        map.remove("size");
    }
    song
}

fn album(row: &AlbumListRow) -> Value {
    let mut album = json!({
        "id": format!("al-{}", row.id),
        "name": row.title,
        "title": row.title,
        "album": row.title,
        "isDir": true,
        "artist": row.artist,
        "songCount": row.total_tracks,
        "duration": row.total_duration.round() as i64,
        "created": row.created_at.to_rfc3339(),
        "coverArt": format!("al-{}", row.id),
    });
    let map = album.as_object_mut().expect("objet");
    if let Some(artist) = &row.artist_id {
        map.insert("artistId".into(), json!(format!("ar-{}-{artist}", row.library_id)));
        map.insert("parent".into(), json!(format!("ar-{}-{artist}", row.library_id)));
    }
    if let Some(year) = row.year {
        map.insert("year".into(), json!(year));
    }
    if let Some(genre) = &row.genre {
        map.insert("genre".into(), json!(genre));
    }
    album
}

/// Les artistes des bibliothèques, rangés par initiale (`getArtists`, `getIndexes`).
async fn artist_index(pool: &SqlitePool, libraries: &[i64], key: &str) -> Outcome {
    let mut index: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for library in libraries {
        for artist in catalog::get_artists(pool, *library).await.map_err(db)? {
            let letter = artist.name.chars().next().filter(|c| c.is_alphabetic()).map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "#".into());
            index.entry(letter).or_default().push(json!({
                "id": format!("ar-{library}-{}", artist.id),
                "name": artist.name,
                "albumCount": artist.total_albums,
                "coverArt": format!("ar-{library}-{}", artist.id),
            }));
        }
    }
    let index: Vec<Value> = index.into_iter().map(|(name, artist)| json!({ "name": name, "artist": artist })).collect();
    Ok(json!({ key: { "ignoredArticles": "The El La Le Les Los", "index": index } }))
}

// ─── Vérifications d'appartenance ───

async fn owned_album(pool: &SqlitePool, caller: &Caller, id: &str) -> Result<String, SubsonicError> {
    let album = prefixed(id, "al-")?;
    let library = LibraryAccessRepository::library_of_album(pool, album).await.map_err(db)?;
    library.filter(|l| caller.owns(*l)).map(|_| album.to_string()).ok_or_else(|| SubsonicError::not_found("Album"))
}

async fn owned_artist(pool: &SqlitePool, caller: &Caller, id: &str) -> Result<(i64, String), SubsonicError> {
    let rest = prefixed(id, "ar-")?;
    let (library, artist) = rest.split_once('-').ok_or_else(|| SubsonicError::not_found("Artiste"))?;
    let library: i64 = library.parse().map_err(|_| SubsonicError::not_found("Artiste"))?;
    if !caller.owns(library) || !LibraryAccessRepository::artist_in_library(pool, artist, library).await.map_err(db)? {
        return Err(SubsonicError::not_found("Artiste"));
    }
    Ok((library, artist.to_string()))
}

async fn owned_track(pool: &SqlitePool, caller: &Caller, id: &str) -> Result<TrackListRow, SubsonicError> {
    let track = prefixed(id, "tr-")?;
    let library = LibraryAccessRepository::library_of_track(pool, track).await.map_err(db)?;
    if !library.is_some_and(|l| caller.owns(l)) {
        return Err(SubsonicError::not_found("Morceau"));
    }
    SubsonicRepository::tracks_by_ids(pool, &[track.to_string()]).await.map_err(db)?.into_iter().next().ok_or_else(|| SubsonicError::not_found("Morceau"))
}

/// Débit AAC (bits/s) d'un `stream` Subsonic, `None` pour le fichier (ou le flux sans
/// perte). `maxBitRate` (kbit/s, 0 = sans limite) n'impose l'AAC qu'à un fichier plus
/// lourd ; un format avec perte demandé (`aac`, `mp3`, `opus`…) sans débit prend 160.
fn lossy_target(params: &Params, track: &TrackListRow) -> Option<u32> {
    let max = params.get("maxBitRate").and_then(|value| value.parse::<u32>().ok()).filter(|&max| max > 0);
    let wants_lossy = params.get("format").is_some_and(|format| matches!(format, "aac" | "mp3" | "opus" | "ogg" | "m4a"));
    // Une piste CUE avec perte part en FLAC : le débit du fichier ne dit plus celui du flux.
    let decoded = virtual_path::is_virtual(&track.path) && matches!(track.audio_format.as_deref(), Some("MP3" | "AAC" | "OGG" | "OPUS"));
    let source_kbps = track.bitrate.map(as_kbps).filter(|&b| b > 0 && !decoded);
    match max {
        Some(max) if source_kbps.is_none_or(|source| source as u32 > max) => Some(lossy_bitrate(max)),
        Some(_) => None,
        None if wants_lossy => Some(lossy_bitrate(160)),
        None => None,
    }
}

async fn owned_playlist(pool: &SqlitePool, caller: &Caller, id: &str) -> Result<i64, SubsonicError> {
    let playlist: i64 = prefixed(id, "pl-")?.parse().map_err(|_| SubsonicError::not_found("Playlist"))?;
    match LibraryAccessRepository::profile_of_playlist(pool, playlist).await.map_err(db)? {
        Some(owner) if owner == caller.profile_id => Ok(playlist),
        _ => Err(SubsonicError::not_found("Playlist")),
    }
}

// ─── Méthodes ───

async fn albums_in(pool: &SqlitePool, libraries: &[i64]) -> Result<Vec<AlbumListRow>, SubsonicError> {
    let mut all = Vec::new();
    for library in libraries {
        all.extend(catalog::get_albums(pool, *library, None).await.map_err(db)?.into_iter().filter(|a| !a.participation));
    }
    Ok(all)
}

async fn album_list(pool: &SqlitePool, caller: &Caller, params: &Params, key: &str) -> Outcome {
    let kind = params.require("type")?;
    let size = params.number("size", 10).clamp(1, 500) as usize;
    let offset = params.number("offset", 0).max(0) as usize;
    let libraries = caller.scope(params);
    let mut albums = albums_in(pool, &libraries).await?;

    match kind {
        "random" => {
            use rand::seq::SliceRandom;
            albums.shuffle(&mut rand::rng());
        }
        "newest" => albums.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        "alphabeticalByName" => albums.sort_by_key(|a| a.title.to_lowercase()),
        "alphabeticalByArtist" => albums.sort_by_key(|a| (a.artist.to_lowercase(), a.year)),
        "byYear" => {
            let from = params.number("fromYear", 0) as i32;
            let to = params.number("toYear", 9999) as i32;
            let (low, high) = (from.min(to), from.max(to));
            albums.retain(|a| a.year.is_some_and(|y| y >= low && y <= high));
            albums.sort_by_key(|a| a.year);
            if from > to {
                albums.reverse();
            }
        }
        "byGenre" => {
            let genre = params.require("genre")?.to_lowercase();
            albums.retain(|a| a.genre.as_deref().is_some_and(|g| g.to_lowercase() == genre));
        }
        "frequent" | "recent" => {
            let mut plays: HashMap<String, (i64, Option<String>)> = HashMap::new();
            for library in &libraries {
                for (album, count, last) in SubsonicRepository::album_plays(pool, *library).await.map_err(db)? {
                    plays.insert(album, (count, last));
                }
            }
            albums.retain(|a| plays.get(&a.id).is_some_and(|(count, _)| *count > 0));
            if kind == "frequent" {
                albums.sort_by_key(|a| std::cmp::Reverse(plays.get(&a.id).map(|p| p.0)));
            } else {
                albums.sort_by(|a, b| plays.get(&b.id).and_then(|p| p.1.clone()).cmp(&plays.get(&a.id).and_then(|p| p.1.clone())));
            }
        }
        "starred" | "highest" => {
            let liked = liked_tracks(pool, caller).await?;
            let starred: HashSet<String> = liked.iter().filter_map(|t| t.album_id.clone()).collect();
            albums.retain(|a| starred.contains(&a.id));
        }
        other => return Err(SubsonicError::generic(format!("Type de liste inconnu : {other}"))),
    }

    let page: Vec<Value> = albums.iter().skip(offset).take(size).map(album).collect();
    Ok(json!({ key: { "album": page } }))
}

async fn liked_tracks(pool: &SqlitePool, caller: &Caller) -> Result<Vec<TrackListRow>, SubsonicError> {
    let liked = playlist_service::get_tracks_liked(pool, caller.profile_id).await.map_err(db)?;
    playlist_view::get_tracks_view_by_paths(pool, liked.into_iter().map(|l| l.path).collect()).await.map_err(db)
}

async fn search(pool: &SqlitePool, caller: &Caller, params: &Params, key: &str) -> Outcome {
    let query = params.get("query").unwrap_or("").trim_matches('"').to_string();
    let counts = (params.number("artistCount", 20), params.number("albumCount", 20), params.number("songCount", 20));
    let libraries = caller.scope(params);

    // Requête vide (synchronisation de certaines applications) : tout, page par page
    if query.is_empty() {
        let mut albums = albums_in(pool, &libraries).await?;
        albums.sort_by_key(|a| a.title.to_lowercase());
        let offset = params.number("albumOffset", 0).max(0) as usize;
        let page: Vec<Value> = albums.iter().skip(offset).take(counts.1.max(0) as usize).map(album).collect();
        return Ok(json!({ key: { "album": page } }));
    }

    let results = search_service::search(pool, query, Some(counts.0.max(counts.1).max(counts.2).clamp(1, 200)), caller.profile_id).await.map_err(db)?;
    let mut artists = Vec::new();
    let mut album_ids = Vec::new();
    let mut track_ids = Vec::new();
    for result in results.iter().filter(|r| r.library_id.is_none_or(|l| caller.owns(l))) {
        match result.result_type.as_str() {
            "artist" if (artists.len() as i64) < counts.0 => {
                if let Some(library) = result.library_id {
                    artists.push(json!({ "id": format!("ar-{library}-{}", result.id), "name": result.title, "coverArt": format!("ar-{library}-{}", result.id) }));
                }
            }
            "album" if (album_ids.len() as i64) < counts.1 => album_ids.push(result.id.clone()),
            "track" if (track_ids.len() as i64) < counts.2 => track_ids.push(result.id.clone()),
            _ => {}
        }
    }
    let all_albums = albums_in(pool, &libraries).await?;
    let albums: Vec<Value> = album_ids.iter().filter_map(|id| all_albums.iter().find(|a| &a.id == id)).map(album).collect();
    let songs: Vec<Value> = SubsonicRepository::tracks_by_ids(pool, &track_ids).await.map_err(db)?.iter().map(song).collect();
    Ok(json!({ key: { "artist": artists, "album": albums, "song": songs } }))
}

async fn call(state: &AppState, caller: &Caller, method: &str, params: &Params) -> Outcome {
    let pool = state.db.pool();
    match method {
        "ping" => Ok(json!({})),
        "getLicense" => Ok(json!({ "license": { "valid": true, "email": "", "licenseExpires": "2099-12-31T00:00:00Z" } })),
        "getOpenSubsonicExtensions" => Ok(json!({ "openSubsonicExtensions": [] })),
        "getUser" => Ok(json!({ "user": {
            "username": caller.login, "scrobblingEnabled": true, "adminRole": false, "settingsRole": false,
            "downloadRole": true, "uploadRole": false, "playlistRole": true, "coverArtRole": false, "commentRole": false,
            "podcastRole": false, "streamRole": true, "jukeboxRole": false, "shareRole": false, "videoConversionRole": false,
            "folder": caller.libraries.iter().map(|l| l.id).collect::<Vec<_>>(),
        } })),
        "getMusicFolders" => Ok(json!({ "musicFolders": { "musicFolder": caller.libraries.iter().map(|l| json!({ "id": l.id, "name": l.name })).collect::<Vec<_>>() } })),
        "getArtists" => artist_index(pool, &caller.scope(params), "artists").await,
        "getIndexes" => artist_index(pool, &caller.scope(params), "indexes").await.map(|mut v| {
            v["indexes"]["lastModified"] = json!(0);
            v
        }),
        "getArtist" | "getMusicDirectory" if params.require("id")?.starts_with("ar-") => {
            let id = params.require("id")?;
            let (library, artist) = owned_artist(pool, caller, id).await?;
            let info = catalog::get_artist(pool, artist.clone()).await.ok();
            let albums: Vec<Value> = catalog::get_albums_by_artist(pool, library, artist).await.map_err(db)?.iter().map(album).collect();
            let name = info.map(|a| a.name).unwrap_or_default();
            Ok(if method == "getArtist" {
                json!({ "artist": { "id": id, "name": name, "albumCount": albums.len(), "coverArt": id, "album": albums } })
            } else {
                json!({ "directory": { "id": id, "name": name, "child": albums } })
            })
        }
        "getAlbum" | "getMusicDirectory" => {
            let id = params.require("id")?;
            let album_id = owned_album(pool, caller, id).await?;
            let detail = catalog::get_album(pool, album_id.clone()).await.map_err(|_| SubsonicError::not_found("Album"))?;
            let songs: Vec<Value> = catalog::get_tracks_by_album(pool, detail.library_id, album_id).await.map_err(db)?.iter().map(song).collect();
            Ok(if method == "getAlbum" {
                json!({ "album": {
                    "id": id, "name": detail.title, "artist": detail.artist, "artistId": format!("ar-{}-{}", detail.library_id, detail.artist_id),
                    "coverArt": id, "songCount": songs.len(), "duration": detail.total_duration.round() as i64,
                    "year": detail.year, "genre": detail.genre, "created": detail.created_at.to_rfc3339(), "song": songs,
                } })
            } else {
                json!({ "directory": { "id": id, "name": detail.title, "parent": format!("ar-{}-{}", detail.library_id, detail.artist_id), "child": songs } })
            })
        }
        "getSong" => Ok(json!({ "song": song(&owned_track(pool, caller, params.require("id")?).await?) })),
        "getAlbumList" => album_list(pool, caller, params, "albumList").await,
        "getAlbumList2" => album_list(pool, caller, params, "albumList2").await,
        "getRandomSongs" => {
            let size = params.number("size", 10).clamp(1, 500);
            let mut songs = Vec::new();
            for library in caller.scope(params) {
                songs.extend(genre_mix::get_mix_tracks(pool, library, "hasard".into(), params.get("genre").map(str::to_string), None, None, size).await.map_err(db)?);
            }
            use rand::seq::SliceRandom;
            songs.shuffle(&mut rand::rng());
            Ok(json!({ "randomSongs": { "song": songs.iter().take(size as usize).map(song).collect::<Vec<_>>() } }))
        }
        "getGenres" => {
            let mut genres: BTreeMap<String, (i64, i64)> = BTreeMap::new();
            for library in caller.scope(params) {
                for genre in genre_mix::get_genres(pool, library, &genre_mix::GenreFilter::default()).await.map_err(db)? {
                    let entry = genres.entry(genre.name).or_default();
                    entry.0 += genre.total_tracks;
                    entry.1 += genre.total_albums;
                }
            }
            let list: Vec<Value> = genres.into_iter().map(|(name, (songs, albums))| json!({ "value": name, "songCount": songs, "albumCount": albums })).collect();
            Ok(json!({ "genres": { "genre": list } }))
        }
        "getSongsByGenre" => {
            let genre = params.require("genre")?.to_string();
            let (count, offset) = (params.number("count", 10).clamp(1, 500) as usize, params.number("offset", 0).max(0) as usize);
            let mut songs = Vec::new();
            for library in caller.scope(params) {
                songs.extend(genre_mix::get_tracks_by_genre(pool, library, genre.clone()).await.map_err(db)?);
            }
            Ok(json!({ "songsByGenre": { "song": songs.iter().skip(offset).take(count).map(song).collect::<Vec<_>>() } }))
        }
        "search2" => search(pool, caller, params, "searchResult2").await,
        "search3" => search(pool, caller, params, "searchResult3").await,
        "getStarred" | "getStarred2" => {
            let songs: Vec<Value> = liked_tracks(pool, caller).await?.iter().map(song).collect();
            let key = if method == "getStarred" { "starred" } else { "starred2" };
            Ok(json!({ key: { "song": songs, "album": [], "artist": [] } }))
        }
        "star" | "unstar" => {
            for id in params.all("id") {
                let track = owned_track(pool, caller, &id).await?;
                let result = if method == "star" {
                    playlist_service::add_track_liked(pool, track.path, caller.profile_id).await.map(|_| ())
                } else {
                    playlist_service::remove_track_liked(pool, track.path, caller.profile_id).await
                };
                result.map_err(db)?;
            }
            Ok(json!({}))
        }
        "scrobble" => {
            let submission = params.get("submission") != Some("false");
            for id in params.all("id") {
                let track = owned_track(pool, caller, &id).await?;
                if submission {
                    if let Err(e) = catalog::mark_track_played(pool, track.path.clone()).await {
                        tracing::warn!("Subsonic : écoute de {} non comptée : {e}", track.path);
                    }
                    let at = params.get("time").and_then(|t| t.parse::<i64>().ok()).map(|ms| ms / 1000).unwrap_or_else(|| chrono::Utc::now().timestamp());
                    // Jamais en erreur : les envois ratés sont journalisés par le service.
                    let _ = scrobble_accounts::scrobble_listen(pool, caller.profile_id, track.path, at).await;
                } else {
                    let _ = scrobble_accounts::scrobble_now_playing(pool, caller.profile_id, track.path).await;
                }
            }
            Ok(json!({}))
        }
        "getPlaylists" => {
            let playlists = playlist_service::get_playlists(pool, caller.profile_id).await.map_err(db)?;
            let list: Vec<Value> = playlists
                .iter()
                .map(|p| json!({ "id": format!("pl-{}", p.id), "name": p.name, "comment": p.description, "owner": caller.login, "public": false, "songCount": p.track_count, "duration": p.duration, "created": p.created_at, "changed": p.updated_at.clone().unwrap_or_else(|| p.created_at.clone()) }))
                .collect();
            Ok(json!({ "playlists": { "playlist": list } }))
        }
        "getPlaylist" => {
            let id = params.require("id")?;
            let playlist_id = owned_playlist(pool, caller, id).await?;
            let playlist = playlist_service::get_playlist(pool, playlist_id).await.map_err(db)?;
            let rows = playlist_service::get_playlist_tracks(pool, playlist_id).await.map_err(db)?;
            let ids: Vec<String> = rows.into_iter().map(|r| r.library_track_id).collect();
            let songs: Vec<Value> = SubsonicRepository::tracks_by_ids(pool, &ids).await.map_err(db)?.iter().map(song).collect();
            Ok(json!({ "playlist": { "id": id, "name": playlist.name, "owner": caller.login, "public": false, "songCount": songs.len(), "duration": playlist.duration, "entry": songs } }))
        }
        "getArtistInfo" | "getArtistInfo2" | "getAlbumInfo" | "getAlbumInfo2" => {
            let key = match method {
                "getArtistInfo" => "artistInfo",
                "getArtistInfo2" => "artistInfo2",
                "getAlbumInfo" => "albumInfo",
                _ => "albumInfo2",
            };
            Ok(json!({ key: {} }))
        }
        "getSimilarSongs" | "getSimilarSongs2" | "getTopSongs" => {
            let key = match method {
                "getSimilarSongs" => "similarSongs",
                "getSimilarSongs2" => "similarSongs2",
                _ => "topSongs",
            };
            Ok(json!({ key: {} }))
        }
        "getNowPlaying" => Ok(json!({ "nowPlaying": {} })),
        "getScanStatus" => Ok(json!({ "scanStatus": { "scanning": crate::service::library::library_service::IMPORT.is_running() } })),
        other => Err(SubsonicError { code: 0, message: format!("Méthode non prise en charge : {other}") }),
    }
}

/// Recherche une fois par artiste et titre ; un fichier vide mémorise aussi une absence.
async fn cached_track_cover(artist: &str, title: &str) -> Option<String> {
    use std::sync::OnceLock;
    static SEARCH_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    let root = crate::service::library::album_cover::covers_root().join("tracks");
    let key = format!("{:x}", md5::compute(format!("{}\n{}", artist.trim().to_lowercase(), title.trim().to_lowercase())));
    let marker = root.join(format!("{key}.txt"));
    if let Some(result) = read_track_marker(&marker).await { return result; }
    let _guard = SEARCH_LOCK.get_or_init(|| tokio::sync::Mutex::new(())).lock().await;
    if let Some(result) = read_track_marker(&marker).await { return result; }
    let result = async {
        let client = crate::service::library::artist_portrait::client_deezer(3).ok()?;
        let query = format!("artist:\"{}\" track:\"{}\"", artist.replace('"', " "), title.replace('"', " "));
        let url = format!("https://api.deezer.com/search/track?q={}&limit=1", urlencoding::encode(&query));
        let response = client.get(url).send().await.ok()?;
        if !response.status().is_success() { return None; }
        let response: serde_json::Value = response.json().await.ok()?;
        let image = match deezer_cover_result(&response) { Ok(image) => image, Err(()) => return None };
        let Some(image) = image else {
            write_track_marker(&root, &marker, "").await;
            return None;
        };
        let bytes = crate::utils::library::image_fetch::download(&client, &image).await?;
        let output = root.join(format!("{key}.jpg"));
        let saved = tokio::task::spawn_blocking(move || {
            let decoded = image::load_from_memory(&bytes).ok()?;
            std::fs::create_dir_all(output.parent()?).ok()?;
            decoded.save_with_format(&output, image::ImageFormat::Jpeg).ok()?;
            Some(output.to_string_lossy().into_owned())
        }).await.ok().flatten()?;
        write_track_marker(&root, &marker, &saved).await;
        Some(saved)
    }.await;
    result
}

fn deezer_cover_result(response: &Value) -> Result<Option<String>, ()> {
    if response.get("error").is_some() { return Err(()); }
    let data = response.get("data").and_then(Value::as_array).ok_or(())?;
    if data.is_empty() { return Ok(None); }
    data[0]["album"]["cover_xl"].as_str()
        .or_else(|| data[0]["album"]["cover_big"].as_str())
        .map(|s| Some(s.to_owned())).ok_or(())
}

async fn read_track_marker(marker: &std::path::Path) -> Option<Option<String>> {
    let path = tokio::fs::read_to_string(marker).await.ok()?;
    if path.is_empty() { return Some(None); }
    if tokio::fs::metadata(&path).await.is_ok() { return Some(Some(path)); }
    let _ = tokio::fs::remove_file(marker).await;
    None
}

async fn write_track_marker(root: &std::path::Path, marker: &std::path::Path, value: &str) {
    if tokio::fs::create_dir_all(root).await.is_err() { return; }
    let temporary = root.join(format!("{}.tmp", uuid::Uuid::new_v4()));
    if tokio::fs::write(&temporary, value).await.is_ok() {
        if tokio::fs::rename(&temporary, marker).await.is_ok() { return; }
    }
    let _ = tokio::fs::remove_file(temporary).await;
}

/// Image lisible même pour un artiste sans portrait ni métadonnées.
fn default_cover(artist: Option<&str>) -> Vec<u8> {
    let _initial = artist.and_then(|a| a.chars().find(|c| c.is_alphanumeric()))
        .map(|c| c.to_uppercase().collect::<String>()).unwrap_or_else(|| "♪".into());
    // Teinte propre à l'artiste, assez sombre pour une pochette lisible.
    let hash = md5::compute(artist.unwrap_or("").to_lowercase());
    let hue = (u16::from(hash[0]) * 256 + u16::from(hash[1])) % 360;
    let h = hue as f32 / 60.0;
    let c = 0.76_f32 * 0.45;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let (r, g, b) = match h as u8 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let color = image::Rgb([((r + 0.209) * 255.0) as u8, ((g + 0.209) * 255.0) as u8, ((b + 0.209) * 255.0) as u8]);
    let image = image::RgbImage::from_pixel(600, 600, color);
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image).write_to(&mut bytes, image::ImageFormat::Png).expect("encodage PNG");
    bytes.into_inner()
}

/// Pochette d'un album, d'un morceau ou d'un artiste.
async fn cover(state: &AppState, caller: &Caller, params: &Params) -> Result<Response, SubsonicError> {
    let pool = state.db.pool();
    let id = params.require("id")?;
    let (paths, artist, title) = if id.starts_with("al-") {
        let album = owned_album(pool, caller, id).await?;
        let detail = catalog::get_album(pool, album).await.map_err(|_| SubsonicError::not_found("Pochette"))?;
        let portrait = catalog::get_artist(pool, detail.artist_id).await.ok().and_then(|a| a.thumbnail_path);
        (vec![detail.cover_url, detail.thumbnail_path, portrait], Some(detail.artist), None)
    } else if id.starts_with("tr-") {
        let track = owned_track(pool, caller, id).await?;
        let album = if let Some(album_id) = track.album_id.clone() {
            catalog::get_album(pool, album_id).await.ok()
        } else { None };
        let portrait = if let Some(artist_id) = track.artist_id.clone() {
            catalog::get_artist(pool, artist_id).await.ok().and_then(|a| a.thumbnail_path)
        } else { None };
        let unknown_album = track.album.as_deref().is_none_or(|a| a.trim().is_empty() || a.trim().eq_ignore_ascii_case("unknown"));
        let album_cover = (!unknown_album).then(|| album.as_ref().and_then(|a| a.cover_url.clone())).flatten();
        let album_thumbnail = (!unknown_album).then(|| album.and_then(|a| a.thumbnail_path)).flatten();
        (vec![track.thumbnail_path, album_cover, album_thumbnail, portrait],
         track.artist, unknown_album.then_some(track.title))
    } else {
        let (_, artist) = owned_artist(pool, caller, id).await?;
        let detail = catalog::get_artist(pool, artist).await.ok();
        (vec![detail.as_ref().and_then(|a| a.thumbnail_path.clone())], detail.map(|a| a.name), None)
    };
    let (before_search, after_search) = if title.is_some() { (paths[..3].to_vec(), paths[3..].to_vec()) } else { (paths, Vec::new()) };
    let path = first_existing(before_search);
    let path = if path.is_none() {
        if let (Some(artist), Some(title)) = (artist.as_deref(), title.as_deref()) {
            cached_track_cover(artist, title).await.or_else(|| first_existing(after_search))
        } else { first_existing(after_search) }
    } else { path };
    let Some(path) = path else {
        let artist = artist.clone();
        let png = tokio::task::spawn_blocking(move || default_cover(artist.as_deref())).await.map_err(db)?;
        return Ok(([(CONTENT_TYPE, "image/png"), (CACHE_CONTROL, "private, max-age=300")], png).into_response());
    };

    // Une miniature suffit aux listes ; la taille d'origine au-delà de 300 px
    let small = params.number("size", 1000) <= 300;
    let served = tokio::task::spawn_blocking(move || if small { resolve_thumbnail(&path).unwrap_or(path) } else { path })
        .await
        .map_err(db)?;
    let bytes = tokio::fs::read(&served).await.map_err(|_| SubsonicError::not_found("Pochette"))?;
    let mime = if served.to_ascii_lowercase().ends_with(".png") { "image/png" } else if served.to_ascii_lowercase().ends_with(".webp") { "image/webp" } else { "image/jpeg" };
    Ok(([(CONTENT_TYPE, mime), (CACHE_CONTROL, "private, max-age=604800")], bytes).into_response())
}

/// Respecte l'ordre des sources et ignore les chemins devenus absents.
fn first_existing(paths: Vec<Option<String>>) -> Option<String> {
    paths.into_iter().flatten().find(|p| std::path::Path::new(p).is_file())
}

#[cfg(test)]
mod cover_tests {
    use super::*;

    #[test]
    fn cover_fallback_keeps_priority_and_skips_missing_files() {
        let file = std::env::temp_dir().join(format!("cover-{}.png", uuid::Uuid::new_v4()));
        std::fs::write(&file, b"image").unwrap();
        let present = file.to_string_lossy().to_string();
        assert_eq!(first_existing(vec![None, Some(format!("{present}.missing")), Some(present.clone())]), Some(present));
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn default_image_is_valid_png() {
        let png = default_cover(Some("Élodie"));
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let image = image::load_from_memory(&png).unwrap();
        assert_eq!((image.width(), image.height()), (600, 600));
    }

    #[test]
    fn only_valid_empty_deezer_data_is_a_miss() {
        assert_eq!(deezer_cover_result(&json!({"data": []})), Ok(None));
        assert_eq!(deezer_cover_result(&json!({"error": {"code": 4}})), Err(()));
        assert_eq!(deezer_cover_result(&json!({"data": "invalid"})), Err(()));
        assert_eq!(deezer_cover_result(&json!({"data": [{}]})), Err(()));
    }

    #[test]
    fn track_source_precedes_album_source() {
        let track = std::env::temp_dir().join(format!("track-{}.jpg", uuid::Uuid::new_v4()));
        let album = std::env::temp_dir().join(format!("album-{}.jpg", uuid::Uuid::new_v4()));
        std::fs::write(&track, b"track").unwrap();
        std::fs::write(&album, b"album").unwrap();
        assert_eq!(first_existing(vec![Some(track.to_string_lossy().into_owned()), Some(album.to_string_lossy().into_owned())]), Some(track.to_string_lossy().into_owned()));
        std::fs::remove_file(track).unwrap();
        std::fs::remove_file(album).unwrap();
    }
}

async fn dispatch(state: AppState, method: String, query: Option<String>, headers: HeaderMap, body: Bytes) -> Response {
    let method = method.trim_end_matches(".view").to_string();
    let form = if headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("application/x-www-form-urlencoded")) {
        String::from_utf8_lossy(&body).into_owned()
    } else {
        String::new()
    };
    let params = Params::parse(&[query.as_deref().unwrap_or(""), &form]);
    let json_format = params.json();
    let pool = state.db.pool();

    let credential: SubsonicCredential = match authenticate(pool, &params).await {
        Ok(credential) => credential,
        Err(error) => return respond(json_format, Err(error)),
    };
    let libraries = match library_management::get_libraries(pool, credential.profil_id).await {
        Ok(libraries) => libraries,
        Err(e) => return respond(json_format, Err(db(e))),
    };
    let caller = Caller { profile_id: credential.profil_id, login: credential.login, libraries };

    match method.as_str() {
        "stream" | "download" => {
            let track = match owned_track(pool, &caller, params.get("id").unwrap_or("")).await {
                Ok(track) => track,
                Err(error) => return respond(json_format, Err(error)),
            };
            // Tel quel si demandé (ou téléchargement) ; en AAC sous un débit maximal
            // (`maxBitRate`, réseau mobile) ou un format avec perte demandé ; sinon
            // comme pour le navigateur
            let raw = method == "download" || params.get("format") == Some("raw");
            let lossy = (!raw).then(|| lossy_target(&params, &track)).flatten();
            let options = StreamOptions {
                format: match (raw, lossy) {
                    (true, _) => StreamFormat::Original,
                    (false, Some(_)) => StreamFormat::Aac,
                    (false, None) => StreamFormat::Auto,
                },
                bitrate: lossy,
                start_seconds: params.get("timeOffset").and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0).max(0.0),
                ..StreamOptions::default()
            };
            if method == "stream" {
                // Jamais en erreur : les envois ratés sont journalisés par le service.
                let _ = scrobble_accounts::scrobble_now_playing(pool, caller.profile_id, track.path.clone()).await;
            }
            let (source, client) = (track_path::track_ref(&track.path), karbon_audio::streaming::ClientFormats::browser());
            // Sans fichier d'origine, le téléchargement part du cache : complet, avec sa taille.
            let served = match method == "download" && track_path::is_virtual(&track.path) {
                true => download_response(source, options, &client, &headers, Some(track.id.clone())).await,
                false => audio_response(source, options, &client, &headers).await,
            };
            served.unwrap_or_else(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Lecture impossible").into_response())
        }
        "getCoverArt" => cover(&state, &caller, &params).await.unwrap_or_else(|error| respond(json_format, Err(error))),
        _ => respond(json_format, call(&state, &caller, &method, &params).await),
    }
}

pub struct SubsonicController;

#[karbon::controller(prefix = "/rest")]
impl SubsonicController {

    #[karbon::get("/{method}")]
    async fn get(State(state): State<AppState>, Path(method): Path<String>, RawQuery(query): RawQuery, headers: HeaderMap) -> AppResult<Response> {
        Ok(dispatch(state, method, query, headers, Bytes::new()).await)
    }

    #[karbon::post("/{method}")]
    async fn post(State(state): State<AppState>, Path(method): Path<String>, RawQuery(query): RawQuery, headers: HeaderMap, body: Bytes) -> AppResult<Response> {
        Ok(dispatch(state, method, query, headers, body).await)
    }
}
