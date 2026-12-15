//! Le streaming des morceaux vers le navigateur (moteur karbon-audio).
//!
//!   GET /api/stream/{track_id}?start=…&max_rate=…&max_bits=…&format=…&bitrate=…
//!
//! Le fichier part tel quel quand le navigateur sait le lire (FLAC, WAVE,
//! MP3, AAC, Vorbis, Opus), avec reprise par `Range` ; sinon il est transcodé
//! en FLAC au fil de l'eau (DSD, SACD, APE, WMA, DTS…), et `start` fait partir
//! le flux transcodé d'une position donnée.
//!
//! Une application annonce ce qu'elle décode (en-tête `X-RustMusic-Codecs` ou
//! `codecs=`, ex. `flac,alac,dsd`) : le fichier part tel quel si elle le lit, sinon
//! converti en FLAC, à défaut en WAVE, à défaut en AAC. Une piste d'image SACD est
//! toujours convertie.
//!
//! `format=aac` sert un flux AAC (avec perte) de `bitrate` kbit/s (160 par
//! défaut, 32 à 320) : pour écouter sur un réseau mobile.
//!
//!   GET /api/stream/{track_id}/download?format=original|auto|flac|aac&codecs=…&bitrate=…
//!
//! Téléchargement pour l'écoute hors ligne d'une application : le fichier d'origine
//! (taille connue, reprise par `Range`) ; `auto` : l'original s'il est lisible par le
//! client, sinon converti (FLAC d'abord) ; `flac` : converti sans perte (DSD, APE…) ;
//! `aac` : avec perte au débit choisi, pour la place du téléphone. `Content-Disposition`
//! donne le nom du fichier.
//!
//! Un téléchargement converti passe par le cache des conversions : converti en entier
//! (une seule fois pour des demandes simultanées), gardé, puis servi comme un fichier
//! (`Content-Length`, reprise par `Range`). La lecture prend aussi le fichier du cache
//! quand la même conversion y est déjà.

use axum::extract::{Path, Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue};
use axum::response::Response;
use karbon::error::AppError;
use karbon::http::AppState;
use karbon::security::AuthGuard;
use karbon_audio::streaming::{StreamFormat, StreamOptions};

use crate::controller::auth::user_id;
use crate::repository::library::library_access_repository::LibraryAccessRepository;
use crate::core::cue::virtual_path;
use crate::utils::files::track_path::{fs_path, is_image_track, track_ref};
use crate::utils::http::audio_response::{audio_response, client_formats, download_response, lossy_bitrate};
use crate::request::stream::stream::{DownloadQuery, StreamQuery};
use crate::utils::http::api_error::ApiResult;
use crate::utils::http::command_reply::CommandError;

pub struct StreamController;

#[karbon::controller(prefix = "/stream")]
impl StreamController {

    #[karbon::get("/{track_id}")]
    async fn stream(
        State(state): State<AppState>,
        auth: AuthGuard,
        headers: HeaderMap,
        Path(track_id): Path<String>,
        Query(query): Query<StreamQuery>,
    ) -> ApiResult<Response> {

        let path = LibraryAccessRepository::track_path_for_user(state.db.pool(), &track_id, user_id(&auth)?)
            .await?
            .ok_or_else(|| AppError::NotFound("Morceau introuvable.".into()))?;

        let options = StreamOptions {
            format: match query.format.as_deref() {
                Some("flac") => StreamFormat::Flac,
                Some("wav") => StreamFormat::Wav,
                Some("original") => StreamFormat::Original,
                Some("aac") => StreamFormat::Aac,
                _ => StreamFormat::Auto,
            },
            max_sample_rate: query.max_rate,
            max_bits: query.max_bits,
            start_seconds: query.start.unwrap_or(0.0).max(0.0),
            bitrate: query.bitrate.map(lossy_bitrate),
            ..StreamOptions::default()
        };

        let client = client_formats(&headers, query.codecs.as_deref());
        audio_response(track_ref(&path), options, &client, &headers).await
    }

    /// Le morceau en fichier, pour l'écoute hors ligne d'une application.
    #[karbon::get("/{track_id}/download")]
    async fn download(
        State(state): State<AppState>,
        auth: AuthGuard,
        headers: HeaderMap,
        Path(track_id): Path<String>,
        Query(query): Query<DownloadQuery>,
    ) -> ApiResult<Response> {

        let path = LibraryAccessRepository::track_path_for_user(state.db.pool(), &track_id, user_id(&auth)?)
            .await?
            .ok_or_else(|| AppError::NotFound("Morceau introuvable.".into()))?;

        let format = match query.format.as_deref() {
            None | Some("original") => StreamFormat::Original,
            Some("auto") => StreamFormat::Auto,
            Some("flac") => StreamFormat::Flac,
            Some("aac") => StreamFormat::Aac,
            Some(_) => return Err(CommandError::invalid("download_format_unknown", "Format de téléchargement : original, auto, flac ou aac.").into()),
        };
        let track = track_ref(&path);
        let client = client_formats(&headers, query.codecs.as_deref());

        let options = StreamOptions {
            format,
            bitrate: (format == StreamFormat::Aac).then(|| lossy_bitrate(query.bitrate.unwrap_or(160))),
            ..StreamOptions::default()
        };

        let mut response = download_response(track, options, &client, &headers, Some(track_id)).await?;
        let name = download_name(&path, response.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or(""));
        if let Ok(value) = HeaderValue::from_str(&content_disposition(&name)) {
            response.headers_mut().insert(CONTENT_DISPOSITION, value);
        }
        Ok(response)
    }
}

/// Nom du fichier téléchargé : celui d'origine (avec le numéro de la piste pour une image
/// SACD ou une feuille CUE), et l'extension du format servi quand il a été converti.
pub(crate) fn download_name(path: &str, served_mime: &str) -> String {
    let file = std::path::Path::new(fs_path(path));
    let number = match virtual_path::parse(path) {
        Some((_, number)) => Some(number),
        None => is_image_track(path).then(|| u32::from(track_ref(path).track.number)),
    };
    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("morceau");
    let stem = number.map_or_else(|| stem.to_string(), |n| format!("{stem} - {n:02}"));
    let converted = match served_mime {
        "audio/flac" => Some("flac"),
        "audio/wav" => Some("wav"),
        "audio/aac" => Some("aac"),
        _ => None,
    };
    let original = file.extension().and_then(|e| e.to_str());
    match (converted, original) {
        (Some(extension), Some(original)) if original.eq_ignore_ascii_case(extension) => format!("{stem}.{original}"),
        (Some(extension), _) => format!("{stem}.{extension}"),
        (None, Some(original)) => format!("{stem}.{original}"),
        (None, None) => format!("{stem}.bin"),
    }
}

/// `Content-Disposition` d'un nom quelconque (RFC 6266) : une version ASCII pour les
/// vieux clients, le nom exact encodé en UTF-8 pour les autres.
fn content_disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' { c } else { '_' })
        .collect();
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{}", urlencoding::encode(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_names_keep_the_title() {
        let file = "/music/Neneh Cherry/04 - Trouble Man.flac";
        assert_eq!(download_name(file, "audio/flac"), "04 - Trouble Man.flac");
        assert_eq!(download_name(file, "audio/aac"), "04 - Trouble Man.aac");
        let dsd = "/music/Album/01 Intro.dsf";
        assert_eq!(download_name(dsd, "audio/x-dsd"), "01 Intro.dsf");
        assert_eq!(download_name(dsd, "audio/flac"), "01 Intro.flac");
        assert_eq!(download_name("/sacd/Kind of Blue.iso#sacd:stereo/3", "audio/flac"), "Kind of Blue - 03.flac");
        assert_eq!(download_name("/m/Orbite.opus#cue/12", "audio/flac"), "Orbite - 12.flac");
    }

    #[test]
    fn content_disposition_has_an_ascii_fallback() {
        let header = content_disposition("Mylène \"Désenchantée\".aac");
        assert!(header.starts_with("attachment; filename=\"Myl_ne _D_senchant_e_.aac\""), "{header}");
        assert!(header.contains("filename*=UTF-8''Myl%C3%A8ne%20%22D%C3%A9senchant%C3%A9e%22.aac"), "{header}");
    }
}
