use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

use super::{get, set_album, set_song};

/// Profil 1, bibliothèque 1 : « In Utero » sur deux fiches (CD, 24/96) ; le profil 2 n'a rien.
async fn bench() -> SqlitePool {
    let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./SQL/").run(&pool).await.unwrap();
    let sql = "PRAGMA foreign_keys = ON;
        INSERT OR IGNORE INTO profil (id, name) VALUES (1, 'Un'), (2, 'Deux');
        INSERT OR IGNORE INTO library (id, profil_id, name) VALUES (1, 1, 'L'), (2, 2, 'M');
        INSERT INTO artists (id, name, name_normalized, sort_name) VALUES ('n', 'Nirvana', 'nirvana', 'Nirvana');";
    sqlx::raw_sql(sql).execute(&pool).await.unwrap();
    let mut n = 0;
    for (album, bits, rate) in [("cd", 16, 44_100), ("hd", 24, 96_000)] {
        sqlx::query("INSERT INTO library_albums (id, library_id, artist_id, title, title_normalized, album_dir) VALUES (?1, 1, 'n', 'In Utero', 'in utero', '/' || ?1)").bind(album).execute(&pool).await.unwrap();
        for (i, title) in ["Serve the Servants", "Heart-Shaped Box"].iter().enumerate() {
            n += 1;
            let path = format!("/{album}/{i}.flac");
            sqlx::query("INSERT INTO library_cache (id, path, audio_format, bits_per_sample, sample_rate, bitrate, duration, file_size) VALUES (?, ?, 'FLAC', ?, ?, 900, 200, 10)")
                .bind(n).bind(&path).bind(bits).bind(rate).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_files (id, library_id, cache_id, path, filename, extension, size, status) VALUES (?, 1, ?, ?, 'x', 'flac', 1, 'ok')")
                .bind(format!("f{n}")).bind(n).bind(&path).execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO library_tracks (id, library_id, file_id, cache_id, artist_id, library_album_id, title, title_normalized, track_number, duration) VALUES (?, 1, ?, ?, 'n', ?, ?, ?, ?, ?)")
                .bind(format!("t{n}")).bind(format!("f{n}")).bind(n).bind(album).bind(title).bind(title).bind(i as i64 + 1).bind(200. + 40. * i as f64)
                .execute(&pool).await.unwrap();
        }
    }
    pool
}

const CD: &str = "4|FLAC|16|44100";

#[tokio::test]
async fn both_cards_come_back_as_one_album() {
    let pool = bench().await;
    let v = get(&pool, 1).await.unwrap();
    assert_eq!((v.albums.len(), v.songs.len(), v.albums[0].main.as_str(), v.albums[0].offers.len()), (1, 2, "hd", 2));
    assert!(get(&pool, 2).await.unwrap().albums.is_empty());
}

#[tokio::test]
async fn an_album_split_by_hand_stays_apart() {
    let pool = bench().await;
    sqlx::query("UPDATE library_albums SET album_dir = '/x#split/1' WHERE id = 'hd'").execute(&pool).await.unwrap();
    assert!(get(&pool, 1).await.unwrap().albums.is_empty());
}

#[tokio::test]
async fn two_libraries_of_a_profile_stay_apart() {
    let pool = bench().await;
    let sql = "UPDATE library SET profil_id = 1;
        UPDATE library_albums SET library_id = 2 WHERE id = 'hd';
        UPDATE library_files SET library_id = 2 WHERE path LIKE '/hd/%';
        UPDATE library_tracks SET library_id = 2 WHERE library_album_id = 'hd';";
    sqlx::raw_sql(sql).execute(&pool).await.unwrap();
    assert!(get(&pool, 1).await.unwrap().albums.is_empty());
}

#[tokio::test]
async fn each_profile_keeps_its_own_choices() {
    let pool = bench().await;
    let cards = ["hd".to_string(), "cd".to_string()];
    let files = ["t1".to_string(), "t3".to_string()];
    set_song(&pool, 1, &files, Some("t3")).await.unwrap();
    set_song(&pool, 2, &files, Some("t1")).await.unwrap();
    let picked = |v: &crate::core::album_versions::pairing::AlbumVersions| v.songs.iter().flat_map(|s| &s.files).filter(|f| f.picked).map(|f| f.id.clone()).collect::<Vec<_>>();
    assert_eq!(picked(&get(&pool, 1).await.unwrap()), ["t3"]);

    // La qualité de l'album efface les choix faits titre par titre, ceux de ce profil seulement.
    set_album(&pool, 1, &cards, Some(CD)).await.unwrap();
    let v = get(&pool, 1).await.unwrap();
    assert_eq!(v.albums[0].choice.as_deref(), Some(CD));
    assert!(picked(&v).is_empty());
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_version_choices").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 1);

    set_album(&pool, 1, &cards, None).await.unwrap();
    assert_eq!(get(&pool, 1).await.unwrap().albums[0].choice, None);
    // Un titre retiré de la bibliothèque emporte son choix.
    sqlx::query("DELETE FROM library_tracks WHERE id = 't1'").execute(&pool).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_version_choices").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}
