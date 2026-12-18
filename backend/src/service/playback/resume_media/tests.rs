use sqlx::SqlitePool;

use super::{ResumeMedia, find, remember};
use crate::repository::podcast::podcast_repository::PodcastRepository;
use crate::service::podcast::podcast_service;
use crate::service::radio::radio_service;
use crate::test_support::TestServer;

const FIP: &str = "https://icecast.radiofrance.fr/fip-hifi.aac";

async fn world() -> (TestServer, i64, i64) {
    let server = TestServer::with_admin().await;
    let david = server.add_profil("user-1", "David").await;
    let alice = server.add_profil("user-1", "Alice").await;
    for profil in [david, alice] {
        sqlx::query("INSERT OR IGNORE INTO queue_state (profil_id) VALUES (?)").bind(profil).execute(server.state.db.pool()).await.unwrap();
    }
    radio_service::set_enabled(true);
    podcast_service::set_enabled(true);
    (server, david, alice)
}

async fn heard(pool: &SqlitePool, profil: i64) {
    sqlx::query("INSERT INTO radio_recent (profil_id, uuid, name, stream_url, logo_path) VALUES (?, 'fip', 'FIP', ?, 'fip.png')")
        .bind(profil)
        .bind(FIP)
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn the_radio_comes_back_until_the_music_takes_over() {
    let (server, david, alice) = world().await;
    let pool = server.state.db.pool();
    heard(pool, david).await;
    remember(pool, david, Some(FIP), None).await.unwrap();
    let Some(ResumeMedia::Radio { radio, radio_id }) = find(pool, david).await.unwrap() else { panic!("radio attendue") };
    assert_eq!((radio.name.as_str(), radio.logo_path.as_deref(), radio_id), ("FIP", Some("fip.png"), None));
    // Chaque profil a la sienne.
    assert!(find(pool, alice).await.unwrap().is_none());

    sqlx::query("INSERT INTO radio_stations (profil_id, uuid, name, stream_url) VALUES (?, 'fip', 'Ma FIP', ?)").bind(david).bind(FIP).execute(pool).await.unwrap();
    let Some(ResumeMedia::Radio { radio, radio_id }) = find(pool, david).await.unwrap() else { panic!("radio attendue") };
    assert_eq!((radio.name.as_str(), radio.logo_path.as_deref(), radio_id.is_some()), ("Ma FIP", Some("fip.png"), true));

    remember(pool, david, None, None).await.unwrap();
    assert!(find(pool, david).await.unwrap().is_none());
    server.cleanup().await;
}

#[tokio::test]
async fn the_episode_comes_back_where_it_was_left() {
    let (server, david, alice) = world().await;
    let pool = server.state.db.pool();
    let podcast: i64 = sqlx::query_scalar("INSERT INTO podcasts (profil_id, feed_url, title, cover_path, playback_speed) VALUES (?, 'https://flux', 'Émission', 'p.png', 1.5) RETURNING id")
        .bind(david)
        .fetch_one(pool)
        .await
        .unwrap();
    let episode: i64 = sqlx::query_scalar("INSERT INTO podcast_episodes (podcast_id, guid, title, audio_url, duration) VALUES (?, 'g1', 'Épisode 1', 'https://audio', 1800) RETURNING id")
        .bind(podcast)
        .fetch_one(pool)
        .await
        .unwrap();
    PodcastRepository::set_position(pool, episode, 754.).await.unwrap();
    remember(pool, david, None, Some(episode)).await.unwrap();
    let Some(ResumeMedia::Episode { episode: e, speed }) = find(pool, david).await.unwrap() else { panic!("épisode attendu") };
    assert_eq!((e.episode.position, e.podcast_title.as_str(), e.cover_path.as_deref(), speed), (754., "Émission", Some("p.png"), 1.5));

    // L'épisode d'un autre profil n'est jamais rendu.
    remember(pool, alice, None, Some(episode)).await.unwrap();
    assert!(find(pool, alice).await.unwrap().is_none());

    sqlx::query("DELETE FROM podcasts").execute(pool).await.unwrap();
    assert!(find(pool, david).await.unwrap().is_none());
    server.cleanup().await;
}
