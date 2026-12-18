use super::pairing::{title_key, AlbumVersions, VersionInput};
use super::sound::Sound;

const HIRES: (&str, i64, i64) = ("FLAC", 24, 96_000);
const CD: (&str, i64, i64) = ("FLAC", 16, 44_100);
const DSD: (&str, i64, i64) = ("DSF", 1, 2_822_400);
const MP3: (&str, i64, i64) = ("MP3", 0, 44_100);
const UTERO: [&str; 4] = ["Serve the Servants", "Scentless Apprentice", "Heart-Shaped Box", "All Apologies"];

/// Un fichier : fiche, piste, titre, durée, son. Le chemin dit tout cela.
fn file(album: &str, n: i64, title: &str, duration: f64, sound: (&str, i64, i64)) -> VersionInput {
    let path = format!("{album} {}-{}/{n}", sound.0, sound.1);
    VersionInput {
        id: path.clone(),
        path,
        title: title.into(),
        album_id: album.into(),
        disc_number: 1,
        track_number: Some(n),
        duration,
        size: 100,
        sound: Sound::of(sound.0, sound.1, sound.2, if sound.0 == "MP3" { 320 } else { 900 }),
        ..Default::default()
    }
}

/// Les mêmes titres dans chacun de ces sons, sur la même fiche.
fn album(id: &str, titles: &[&str], sounds: &[(&str, i64, i64)]) -> Vec<VersionInput> {
    sounds.iter().flat_map(|s| titles.iter().enumerate().map(|(i, t)| file(id, i as i64 + 1, t, 100. + 20. * i as f64, *s))).collect()
}

fn keys(v: &AlbumVersions) -> Vec<&str> {
    v.albums[0].offers.iter().map(|o| o.key.as_str()).collect()
}

#[test]
fn titles_lose_their_number_case_and_accents() {
    assert_eq!(title_key("03 - Été à la mer"), "etealamer");
    assert_eq!(title_key("A1. Help!"), "help");
    assert_eq!(title_key("99 Luftballons"), "99luftballons");
    assert_eq!(title_key("夜"), "夜");
}

#[test]
fn an_album_in_two_qualities_counts_each_song_once() {
    let v = AlbumVersions::build(&album("a", &UTERO, &[CD, HIRES, MP3]));
    assert_eq!((v.songs.len(), v.albums[0].songs), (4, 4));
    assert_eq!(keys(&v), ["5|FLAC|24|96000", "4|FLAC|16|44100", "MP3"]);
    assert_eq!(v.songs[0].files[0].key, "5|FLAC|24|96000");
}

/// « The Works » : 9 titres en DSD, 15 en FLAC.
#[test]
fn songs_in_a_single_quality_still_count() {
    let titles: Vec<String> = ('a'..='o').map(|c| format!("Chanson {c}")).collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    let mut rows = album("a", &titles, &[CD]);
    rows.extend(album("a", &titles[..9], &[DSD]));
    let v = AlbumVersions::build(&rows);
    assert_eq!((v.songs.len(), v.albums[0].songs), (9, 15));
    assert_eq!(v.albums[0].offers.iter().map(|o| o.tracks).collect::<Vec<_>>(), [9, 15]);
}

/// Même titre, durée différente : la bonne place l'emporte ; un live trop long reste à part.
#[test]
fn another_take_is_not_the_same_song() {
    let v = AlbumVersions::build(&[file("a", 1, "All Apologies", 230., HIRES), file("a", 1, "All Apologies", 236., CD), file("a", 9, "All Apologies", 420., CD)]);
    assert_eq!((v.songs.len(), v.albums[0].songs), (1, 2));
    assert_eq!(v.songs[0].files[1].path, "a FLAC-16/1");
}

/// « Toxicity » renuméroté ; « Florescent Adolescent » mal écrit, à la même place.
#[test]
fn renumbered_or_misspelt_songs_still_pair() {
    let mut rows = album("a", &UTERO, &[HIRES]);
    rows.extend(UTERO.iter().enumerate().map(|(i, t)| file("a", i as i64 + 2, t, 101.5 + 20. * i as f64, CD)));
    assert_eq!(AlbumVersions::build(&rows).songs.len(), 4);
    let typo = [file("a", 5, "Fluorescent Adolescent", 180., HIRES), file("a", 5, "Florescent Adolescent", 180.4, CD)];
    assert_eq!(AlbumVersions::build(&typo).songs.len(), 1);
}

#[test]
fn a_stray_duplicate_gives_no_album_choice() {
    let mut rows = album("a", &UTERO, &[CD]);
    rows.push(file("a", 2, "Scentless Apprentice", 120., MP3));
    let v = AlbumVersions::build(&rows);
    assert_eq!((v.songs.len(), v.albums[0].songs, v.albums[0].offers.len()), (1, 4, 0));
}

#[test]
fn a_mixed_album_or_two_copies_of_one_sound_are_left_alone() {
    let mixed = [file("a", 1, "Un", 100., HIRES), file("a", 2, "Deux", 200., CD), file("a", 3, "Trois", 300., MP3)];
    assert!(AlbumVersions::build(&mixed).albums.is_empty());
    let mut rows = album("a", &UTERO, &[CD]);
    rows.extend(album("b", &UTERO, &[CD]));
    assert!(AlbumVersions::build(&rows).songs.is_empty());
}

#[test]
fn two_cards_of_the_same_album_become_one() {
    let mut rows = album("a", &UTERO, &[CD]);
    rows.extend(album("b", &UTERO, &[HIRES]));
    let v = AlbumVersions::build(&rows);
    assert_eq!((v.albums.len(), v.albums[0].main.as_str(), v.albums[0].cards.len()), (1, "b", 2));
}

/// « Hits 1 » et « Hits 2 » portent le même nom d'album : rien en commun, deux fiches.
#[test]
fn volumes_and_split_albums_stay_apart() {
    let mut rows = album("a", &UTERO, &[CD]);
    rows.extend(["Polly", "Breed", "Lithium", "Come as You Are"].iter().enumerate().map(|(i, t)| file("b", i as i64 + 1, t, 90. + 33. * i as f64, HIRES)));
    assert!(AlbumVersions::build(&rows).albums.iter().all(|g| g.cards.len() == 1));
    let mut rows = album("a", &UTERO, &[CD]);
    rows.extend(album("b", &UTERO, &[HIRES]).into_iter().map(|f| VersionInput { family: ("album".into(), "nirvana".into(), "b".into()), ..f }));
    assert!(AlbumVersions::build(&rows).albums.is_empty());
}

#[test]
fn choices_come_back_with_the_album() {
    let mut rows = album("a", &UTERO, &[HIRES, CD]);
    rows.iter_mut().for_each(|r| r.album_choice = Some("4|FLAC|16|44100".into()));
    rows[2].picked = true;
    let v = AlbumVersions::build(&rows);
    assert_eq!(v.albums[0].choice.as_deref(), Some("4|FLAC|16|44100"));
    assert_eq!(v.songs.iter().flat_map(|s| &s.files).filter(|f| f.picked).map(|f| f.path.as_str()).collect::<Vec<_>>(), ["a FLAC-24/3"]);
}
