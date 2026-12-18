//! Les titres réunis, les qualités proposées pour l'album, et les fiches qui n'en font qu'une.

use std::collections::HashMap;

use serde::Serialize;

use super::sound::Sound;

/// Écart de durée (s) accepté : titres de même nom, puis fichiers à la même place.
const SAME_TITLE_GAP: f64 = 4.;
const SAME_SLOT_GAP: f64 = 1.;
/// Même nom et même place, mais trop long : une autre version du titre.
const OTHER_TAKE_GAP: f64 = 30.;

/// Un fichier d'une famille d'albums (même titre, même artiste).
#[derive(Debug, Clone, Default)]
pub struct VersionInput {
    pub id: String,
    pub path: String,
    pub title: String,
    pub album_id: String,
    /// Ce qui réunit des fiches : titre normalisé, artiste, et la bibliothèque, ou la fiche elle-même si elle a été séparée à la main.
    pub family: (String, String, String),
    /// La qualité choisie pour l'album, et ce fichier choisi pour le titre.
    pub album_choice: Option<String>,
    pub picked: bool,
    pub disc_number: i64,
    pub track_number: Option<i64>,
    pub duration: f64,
    pub size: i64,
    pub sound: Option<Sound>,
}

/// Un des fichiers d'un titre.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VersionFile {
    pub id: String,
    pub path: String,
    pub album_id: String,
    pub key: String,
    pub sound: Sound,
    pub duration: f64,
    pub size: i64,
    pub picked: bool,
}

/// Un titre présent dans plusieurs qualités, la meilleure d'abord.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SongVersions {
    /// Son album dans `AlbumVersions::albums`.
    pub album: usize,
    pub files: Vec<VersionFile>,
}

/// Une qualité proposée pour tout l'album.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlbumOffer {
    pub key: String,
    pub sound: Sound,
    pub tracks: i64,
    pub size: i64,
}

/// Un album réuni : sa fiche, et celles qu'elle remplace.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlbumGroup {
    pub main: String,
    /// Toutes les fiches, `main` comprise.
    pub cards: Vec<String>,
    /// Titres et durée, chaque titre compté une fois.
    pub songs: i64,
    pub duration: f64,
    /// Deux au moins, ou vide : seuls quelques titres sont en double.
    pub offers: Vec<AlbumOffer>,
    pub choice: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct AlbumVersions {
    pub albums: Vec<AlbumGroup>,
    pub songs: Vec<SongVersions>,
}

/// Un fichier à rapprocher des autres.
struct Candidate<'a> {
    row: &'a VersionInput,
    title: String,
    folder: &'a str,
}

/// Le titre sans casse, accents, ponctuation ni numéro en tête (« 03 - », « A1. »).
pub fn title_key(title: &str) -> String {
    let title = title.trim();
    let side = usize::from(title.starts_with(['A', 'B', 'C', 'D']));
    let digits = title[side..].bytes().take_while(u8::is_ascii_digit).count();
    let mut rest = title;
    if (1..=2).contains(&digits) {
        let after = title[side + digits..].trim_start();
        if let Some(name) = after.strip_prefix(['.', ')', '-', '_']).filter(|n| !n.trim().is_empty()) {
            rest = name;
        }
    }
    fold_latin(rest).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Les lettres latines sans leurs accents ; les autres écritures restent telles quelles.
fn fold_latin(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let latin = ('\u{00C0}'..='\u{024F}').contains(&c) || ('\u{1E00}'..='\u{1EFF}').contains(&c);
        match unidecode::unidecode_char(c) {
            folded if latin && !folded.is_empty() => out.push_str(folded),
            _ => out.push(c),
        }
    }
    out
}

/// À quel point deux fichiers sont le même titre : (pas la même place, écart de durée).
fn closeness(a: &Candidate, b: &Candidate) -> Option<(bool, f64)> {
    let slot = a.row.track_number.is_some() && a.row.track_number == b.row.track_number && a.row.disc_number == b.row.disc_number;
    let gap = if a.row.duration > 0. && b.row.duration > 0. { (a.row.duration - b.row.duration).abs() } else { f64::INFINITY };
    let named = !a.title.is_empty() && a.title == b.title;
    let same = (named && slot && (gap <= OTHER_TAKE_GAP || gap.is_infinite()))
        || (named && gap <= SAME_TITLE_GAP)
        || (slot && gap <= SAME_SLOT_GAP && a.folder != b.folder);
    same.then_some((!slot, gap))
}

fn order(c: &Candidate) -> (i64, i64, i64, i64) {
    c.row.sound.as_ref().map_or((0, 0, 0, 0), Sound::order)
}

/// Les fichiers groupés par titre ; deux fichiers du même son restent deux titres.
fn pair<'a, 'b>(files: &[&'b Candidate<'a>]) -> Vec<Vec<&'b Candidate<'a>>> {
    let mut files = files.to_vec();
    files.sort_by_key(|f| std::cmp::Reverse(order(f)));
    let mut songs: Vec<Vec<&Candidate>> = Vec::new();
    for file in files {
        let best = file.row.sound.as_ref().and_then(|sound| {
            let free = |s: &[&Candidate]| s.iter().all(|f| f.row.sound.as_ref().is_some_and(|x| x.key() != sound.key()));
            songs
                .iter()
                .enumerate()
                .filter(|(_, s)| free(s))
                .filter_map(|(i, s)| Some((i, closeness(s[0], file)?)))
                .min_by(|(_, x), (_, y)| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)))
                .map(|(i, _)| i)
        });
        match best {
            Some(i) => songs[i].push(file),
            None => songs.push(vec![file]),
        }
    }
    songs
}

/// Les qualités de ces titres, la meilleure d'abord, quand l'album entier existe en double.
fn offers(songs: &[Vec<&Candidate>]) -> Vec<AlbumOffer> {
    let paired = songs.iter().filter(|s| s.len() > 1).count();
    if paired * 2 < songs.len() {
        return Vec::new();
    }
    // Une qualité, ses titres en double, la somme de ses débits.
    let mut list: Vec<(AlbumOffer, usize, i64)> = Vec::new();
    for (song, file) in songs.iter().flat_map(|s| s.iter().map(move |f| (s, f))) {
        let Some(sound) = &file.row.sound else { continue };
        let double = usize::from(song.len() > 1);
        match list.iter_mut().find(|(o, ..)| o.key == sound.key()) {
            Some((o, n, kbps)) => {
                o.tracks += 1;
                o.size += file.row.size;
                *n += double;
                *kbps += sound.kbps;
            }
            None => list.push((AlbumOffer { key: sound.key(), sound: sound.clone(), tracks: 1, size: file.row.size }, double, sound.kbps)),
        }
    }
    list.retain(|(_, n, _)| n * 2 >= paired);
    let mut offers: Vec<AlbumOffer> = list
        .into_iter()
        .map(|(mut o, _, kbps)| {
            o.sound.kbps = kbps / o.tracks;
            o
        })
        .collect();
    offers.sort_by_key(|o| std::cmp::Reverse(o.sound.order()));
    if offers.len() > 1 { offers } else { Vec::new() }
}

/// Les fiches à réunir : la principale d'abord, puis celles dont la moitié des titres y sont.
fn same_album(cards: &[(&str, Vec<&Candidate>)]) -> Vec<usize> {
    let rank = |i: usize| {
        // Le son le plus courant de la fiche.
        let files = &cards[i].1;
        let top = files.iter().map(|f| (files.iter().filter(|x| order(x).0 == order(f).0 && order(x).2 == order(f).2).count(), order(f))).max();
        (top.map(|t| t.1), files.len())
    };
    let Some(main) = (0..cards.len()).max_by(|a, b| rank(*a).cmp(&rank(*b)).then(cards[*b].0.cmp(cards[*a].0))) else { return Vec::new() };
    let mut kept = vec![main];
    for i in (0..cards.len()).filter(|i| *i != main) {
        let alone = pair(&cards[i].1).len();
        let both: Vec<&Candidate> = cards[main].1.iter().chain(&cards[i].1).copied().collect();
        let holds = |s: &[&Candidate], card: usize| s.iter().any(|f| f.row.album_id == cards[card].0);
        let shared = pair(&both).iter().filter(|s| holds(s, main) && holds(s, i)).count();
        if shared > 0 && shared * 2 >= alone {
            kept.push(i);
        }
    }
    kept
}

impl AlbumVersions {
    pub fn build(rows: &[VersionInput]) -> Self {
        let mut families: HashMap<&(String, String, String), Vec<Candidate>> = HashMap::new();
        for row in rows {
            let path = crate::core::cue::virtual_path::real_path(&row.path);
            families.entry(&row.family).or_default().push(Candidate {
                row,
                title: title_key(&row.title),
                folder: path.rfind(['\\', '/']).map_or("", |i| &path[..i]),
            });
        }
        let mut versions = Self::default();
        for files in families.values() {
            let mut cards: Vec<(&str, Vec<&Candidate>)> = Vec::new();
            for f in files {
                match cards.iter_mut().find(|(id, _)| *id == f.row.album_id) {
                    Some((_, l)) => l.push(f),
                    None => cards.push((&f.row.album_id, vec![f])),
                }
            }
            let kept = same_album(&cards);
            for (_, (id, files)) in cards.iter().enumerate().filter(|(i, _)| !kept.contains(i)) {
                versions.add(vec![(*id).to_string()], files);
            }
            let union: Vec<&Candidate> = kept.iter().flat_map(|i| cards[*i].1.iter().copied()).collect();
            versions.add(kept.iter().map(|i| cards[*i].0.to_string()).collect(), &union);
        }
        versions
    }

    fn add(&mut self, cards: Vec<String>, files: &[&Candidate]) {
        let songs = pair(files);
        if songs.iter().all(|s| s.len() < 2) {
            return;
        }
        let album = self.albums.len();
        self.albums.push(AlbumGroup {
            main: cards[0].clone(),
            songs: songs.len() as i64,
            duration: songs.iter().map(|s| s[0].row.duration).sum(),
            offers: offers(&songs),
            choice: cards.iter().find_map(|c| files.iter().find(|f| f.row.album_id == *c)?.row.album_choice.clone()),
            cards,
        });
        self.songs.extend(songs.into_iter().filter(|s| s.len() > 1).map(|song| SongVersions {
            album,
            files: song
                .iter()
                .filter_map(|f| {
                    let sound = f.row.sound.clone()?;
                    Some(VersionFile {
                        id: f.row.id.clone(),
                        path: f.row.path.clone(),
                        album_id: f.row.album_id.clone(),
                        key: sound.key(),
                        sound,
                        duration: f.row.duration,
                        size: f.row.size,
                        picked: f.row.picked,
                    })
                })
                .collect(),
        }));
    }
}
