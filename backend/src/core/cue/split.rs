//! D'un fichier audio analysé aux pistes que sa feuille CUE y découpe.

use super::bounds::CueBounds;
use super::model::{CueTrack, FRAMES_PER_SECOND, Sheet};
use super::sheets::{Candidate, CueSheets, Lookup};
use super::{resolve, sheet, virtual_path};
use crate::entity::audio::audio_file::AudioFile;
use crate::entity::audio::audio_tags::AudioTags;

/// Tag d'une feuille intégrée au fichier (APEv2, commentaire Vorbis, TXXX…).
const CUE_SHEET_TAG: &str = "CUESHEET";

/// Une piste : sa fiche (chemin virtuel, taille au prorata) et ses bornes.
pub type Piece = (AudioFile, CueBounds);

/// Les pistes du fichier, ou `None` s'il reste entier. La feuille `.cue` passe avant celle
/// intégrée au fichier : c'est elle que l'on corrige à la main, sans toucher à l'audio.
pub fn split(whole: &AudioFile, candidate: Option<&Candidate>) -> Option<Vec<Piece>> {
    if let Some(candidate) = candidate {
        if let Some(pieces) = cut(whole, &candidate.sheet, candidate.file) {
            return Some(pieces);
        }
        tracing::info!("💿 Feuille CUE inutilisable pour {}", whole.path);
    }
    let sheet = sheet::parse(embedded(&whole.tags)?);
    cut(whole, &sheet, resolve::embedded_file(&sheet)?)
}

/// Une piste d'après son fichier entier (dont elle garde les pochettes) et les feuilles de son dossier.
pub fn find(mut whole: AudioFile, sheets: &CueSheets, number: u32) -> Option<AudioFile> {
    let candidate = match sheets.lookup(std::path::Path::new(&whole.path)) {
        Lookup::Found(candidate) => Some(candidate),
        _ => None,
    };
    let path = virtual_path::build(&whole.path, number);
    let (mut audio, _) = split(&whole, candidate)?.into_iter().find(|(audio, _)| audio.path == path)?;
    audio.tags.attached_images = std::mem::take(&mut whole.tags.attached_images);
    Some(audio)
}

fn embedded(tags: &AudioTags) -> Option<&str> {
    let is_sheet = |name: &str| name.rsplit(':').next().is_some_and(|n| n.eq_ignore_ascii_case(CUE_SHEET_TAG));
    tags.custom_tags.iter().find(|(name, _)| is_sheet(name)).map(|(_, text)| text.as_str())
}

fn cut(whole: &AudioFile, sheet: &Sheet, file: usize) -> Option<Vec<Piece>> {
    let duration = f64::from(whole.duration);
    let tracks = resolve::tracks_of(sheet, file, duration)?;
    let total = tracks.len();
    let mut taken = 0;
    Some(
        tracks
            .iter()
            .enumerate()
            .map(|(i, track)| {
                // Part du fichier au prorata du temps : le total de la bibliothèque reste juste.
                let end = track.end.filter(|_| i + 1 < total).map(|f| f as f64 / FRAMES_PER_SECOND as f64);
                let upto = end.map_or(whole.file_size, |end| (whole.file_size as f64 * end / duration) as u64);
                let size = upto.saturating_sub(taken);
                taken = upto;
                let audio = AudioFile {
                    path: virtual_path::build(&whole.path, track.number),
                    audio_format: whole.audio_format.clone(),
                    file_size: size,
                    duration: track.duration as f32,
                    bits_per_sample: whole.bits_per_sample,
                    bitrate: whole.bitrate,
                    sample_rate: whole.sample_rate,
                    channels: whole.channels,
                    track_id: whole.track_id,
                    tags: tags_of(&whole.tags, sheet, track, total),
                };
                (audio, CueBounds::of(track))
            })
            .collect(),
    )
}

/// La feuille d'abord, les tags du fichier pour ce qu'elle ne dit pas de l'album.
fn tags_of(file: &AudioTags, sheet: &Sheet, track: &CueTrack, total: usize) -> AudioTags {
    let mut tags = AudioTags::new();
    tags.title = track.title.clone().or_else(|| Some(format!("Track {:02}", track.number)));
    tags.artist = track.performer.clone().or_else(|| sheet.performer.clone()).or_else(|| file.artist.clone());
    tags.album = sheet.title.clone().or_else(|| file.album.clone()).or_else(|| file.title.clone());
    tags.album_artist = sheet.performer.clone().or_else(|| file.album_artist.clone()).or_else(|| file.artist.clone());
    tags.composer = track.songwriter.clone().or_else(|| sheet.songwriter.clone()).or_else(|| file.composer.clone());
    tags.year = sheet.date.as_deref().and_then(year_of).or_else(|| file.year.clone());
    tags.genre = sheet.genre.clone().or_else(|| file.genre.clone());
    tags.comment = file.comment.clone().or_else(|| sheet.comment.clone());
    tags.isrc = track.isrc.clone();
    tags.track_number = u16::try_from(track.number).ok();
    tags.total_tracks = u16::try_from(total).ok();
    tags.disc_number = sheet.disc_number.or(file.disc_number);
    tags.total_discs = sheet.total_discs.or(file.total_discs);
    tags.copyright = file.copyright.clone();
    tags.publisher = file.publisher.clone();
    tags
}

/// `REM DATE` commence par l'année ; plus loin que l'an prochain, ce n'en est pas une.
fn year_of(date: &str) -> Option<String> {
    let year: String = date.chars().take(4).collect();
    let digits = year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit());
    let limit = chrono::Datelike::year(&chrono::Local::now()) + 1;
    (digits && year.parse::<i32>().is_ok_and(|y| y <= limit)).then_some(year)
}
