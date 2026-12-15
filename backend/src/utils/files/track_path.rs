//! Chemin d'une piste en bibliothèque : un fichier, une piste d'une image SACD, ou une piste
//! d'une feuille CUE.
//!
//! Une image SACD (`.iso`) contient plusieurs pistes, dans une zone stéréo et parfois
//! une zone multicanal. Chacune est un morceau à part entière : son chemin en base est
//! celui de l'image suivi de la piste, `D:\SACD\album.iso#sacd:stereo/3`. Ce chemin
//! reste unique (fichiers, cache, coups de cœur, historique…) ; tout accès au disque
//! passe par [`fs_path`], toute lecture par [`track_ref`].
//!
//! Même principe pour un album en un seul fichier découpé par une feuille CUE :
//! `D:\Albums\album.flac#cue/3` (voir `core::cue`).

use std::path::PathBuf;

use karbon_audio::decoder::{TrackArea, TrackId};
use karbon_audio::library::TrackRef;

use crate::core::cue::virtual_path;

/// Séparateur entre l'image et sa piste.
pub const SACD_MARK: &str = "#sacd:";

/// Le chemin en bibliothèque d'une piste : le fichier seul pour un fichier ordinaire.
pub fn library_path(file: &str, track: TrackId) -> String {
    if track == TrackId::WHOLE {
        file.to_string()
    } else {
        format!("{file}{SACD_MARK}{track}")
    }
}

/// Le fichier et la piste d'un chemin de bibliothèque. Un `#sacd:` qui ne suit pas un
/// `.iso`, ou une piste illisible, laisse le chemin tel quel (nom de fichier réel).
pub fn split(path: &str) -> (&str, TrackId) {
    if let Some((file, track)) = path.rsplit_once(SACD_MARK)
        && file.to_ascii_lowercase().ends_with(".iso")
        && let Ok(track) = track.parse::<TrackId>()
    {
        return (file, track);
    }
    (path, TrackId::WHOLE)
}

/// Le fichier sur le disque. Lecture seule : il porte plusieurs pistes si [`is_virtual`].
pub fn fs_path(path: &str) -> &str {
    virtual_path::real_path(split(path).0)
}

/// Une piste sans fichier à elle (image SACD, feuille CUE) : jamais écrite, renommée ni déplacée.
pub fn is_virtual(path: &str) -> bool {
    is_image_track(path) || virtual_path::is_virtual(path)
}

/// Une piste d'image SACD (et non un fichier entier) ?
pub fn is_image_track(path: &str) -> bool {
    split(path).1 != TrackId::WHOLE
}

/// Une image SACD (`.iso`), à son extension : ses pistes sont en bibliothèque sous
/// `…iso#sacd:…`, jamais sous le chemin de l'image seul.
pub fn is_image_file(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".iso")
}

/// Début commun aux chemins des pistes d'une image (`D:\SACDlbum.iso#sacd:`).
pub fn image_prefix(file: &str) -> String {
    format!("{file}{SACD_MARK}")
}

/// Ordre des pistes d'une image : zone stéréo, puis multicanal, chacune par numéro.
pub fn track_order(track: TrackId) -> (u8, u16) {
    let area = match track.area {
        TrackArea::Whole => 0,
        TrackArea::Stereo => 1,
        TrackArea::Multichannel => 2,
    };
    (area, track.number)
}

/// La même piste, une fois son fichier rendu à `file`.
pub fn moved(path: &str, file: &str) -> String {
    match virtual_path::parse(path) {
        Some((_, number)) => virtual_path::build(file, number),
        None => library_path(file, split(path).1),
    }
}

/// Ordre des pistes d'un même fichier, d'après leur chemin : celui du disque ou de la feuille.
pub fn part_order(path: &str) -> (u8, u32) {
    if let Some((_, number)) = virtual_path::parse(path) {
        return (0, number);
    }
    let (area, number) = track_order(split(path).1);
    (area, u32::from(number))
}

/// La piste à lire ; celle d'une feuille CUE garde son chemin virtuel, que le moteur ne connaît pas.
pub fn track_ref(path: &str) -> TrackRef {
    let (file, track) = split(path);
    TrackRef::new(PathBuf::from(file), track)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_tracks_round_trip() {
        let track: TrackId = "stereo/3".parse().unwrap();
        let path = library_path(r"D:\SACD\Album.ISO", track);
        assert_eq!(path, r"D:\SACD\Album.ISO#sacd:stereo/3");
        assert_eq!(split(&path), (r"D:\SACD\Album.ISO", track));
        assert_eq!(fs_path(&path), r"D:\SACD\Album.ISO");
        assert!(is_image_track(&path));
        assert_eq!(track_ref(&path).track, track);
    }

    #[test]
    fn cue_tracks_lead_to_their_audio_file() {
        let path = "/m/Album.opus#cue/3";
        assert_eq!(fs_path(path), "/m/Album.opus");
        assert!(is_virtual(path) && !is_image_track(path));
        assert_eq!(track_ref(path).path, PathBuf::from(path));
        assert!(!is_virtual("/m/Album.opus"));
        assert_eq!(moved(path, "/n/B.opus"), "/n/B.opus#cue/3");
        assert_eq!(moved("/m/a.iso#sacd:stereo/1", "/n/b.iso"), "/n/b.iso#sacd:stereo/1");
        assert!(is_virtual("/m/Album.iso#sacd:stereo/1"));
    }

    #[test]
    fn ordinary_files_are_untouched() {
        assert_eq!(library_path("/m/a.flac", TrackId::WHOLE), "/m/a.flac");
        assert_eq!(split("/m/a.flac"), ("/m/a.flac", TrackId::WHOLE));
        // Un vrai nom de fichier qui contient la marque, sans image SACD.
        assert_eq!(fs_path("/m/titre#sacd:stereo/1.flac"), "/m/titre#sacd:stereo/1.flac");
        assert_eq!(fs_path("/m/a.iso#sacd:bidon"), "/m/a.iso#sacd:bidon");
        assert!(!is_image_track("/m/a.iso"));
    }

    #[test]
    fn image_files_and_their_tracks() {
        assert!(is_image_file(r"D:\SACD\Album.ISO"));
        assert!(!is_image_file(r"D:\SACD\Album.iso#sacd:stereo/1"));
        assert!(!is_image_file("/m/a.flac"));
        let path = library_path("/m/a.iso", "stereo/2".parse().unwrap());
        assert!(path.starts_with(&image_prefix("/m/a.iso")));
        let mut tracks: Vec<TrackId> = ["multichannel/1", "stereo/10", "stereo/2"].iter().map(|t| t.parse().unwrap()).collect();
        tracks.sort_by_key(|t| track_order(*t));
        assert_eq!(tracks.iter().map(ToString::to_string).collect::<Vec<_>>(), ["stereo/2", "stereo/10", "multichannel/1"]);
    }
}
