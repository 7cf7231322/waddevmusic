//! Les albums présents en plusieurs qualités, et celles qu'un profil a choisies.

#[derive(Debug, Clone, Default, sqlx::FromRow)]
pub struct VersionRow {
    pub id: String,
    pub path: String,
    pub title: String,
    pub library_id: i64,
    pub album_id: String,
    pub title_normalized: String,
    pub artist_id: String,
    pub album_dir: String,
    pub album_choice: Option<String>,
    pub picked: bool,
    pub disc_number: i64,
    pub track_number: Option<i64>,
    pub duration: f64,
    pub size: i64,
    pub audio_format: String,
    pub bits_per_sample: i64,
    pub sample_rate: i64,
    pub bitrate: i64,
}

pub struct LibraryVersionRepository;

impl LibraryVersionRepository {
    /// Les fichiers des albums de même titre et même artiste qui ont au moins deux sons,
    /// dans toutes les bibliothèques du profil.
    pub async fn find_rows<'e, E>(exec: E, profil_id: i64) -> Result<Vec<VersionRow>, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        sqlx::query_as::<_, VersionRow>(
            "WITH files AS MATERIALIZED (
                 SELECT lt.id, lf.path, COALESCE(lt.title, '') AS title, la.library_id, la.id AS album_id, la.title_normalized,
                        COALESCE(la.artist_id, '') AS artist_id, COALESCE(la.album_dir, '') AS album_dir,
                        COALESCE(lt.disc_number, lc.disc_number, 1) AS disc_number,
                        COALESCE(lt.track_number, lc.track_number) AS track_number,
                        COALESCE(lt.duration, lc.duration, 0.0) AS duration,
                        COALESCE(lc.file_size, lf.size, 0) AS size,
                        UPPER(COALESCE(lc.audio_format, '')) AS audio_format,
                        COALESCE(lc.bits_per_sample, 0) AS bits_per_sample,
                        COALESCE(lt.sample_rate, lc.sample_rate, 0) AS sample_rate,
                        COALESCE(NULLIF(lc.bitrate, 0), lt.bitrate, 0) AS bitrate
                   FROM library l
                   JOIN library_tracks lt ON lt.library_id = l.id
                   JOIN library_files lf ON lf.id = lt.file_id
                   JOIN library_albums la ON la.id = lt.library_album_id
                   LEFT JOIN library_cache lc ON lc.id = lt.cache_id
                  WHERE l.profil_id = ?1
             ), families AS (
                 SELECT library_id, title_normalized, artist_id FROM files
                  GROUP BY library_id, title_normalized, artist_id
                 HAVING COUNT(DISTINCT audio_format || '|' || bits_per_sample || '|' || sample_rate) > 1
             )
             SELECT files.*, ac.sound AS album_choice, tc.track_id IS NOT NULL AS picked
               FROM files JOIN families USING (library_id, title_normalized, artist_id)
               LEFT JOIN album_version_choices ac ON ac.profil_id = ?1 AND ac.album_id = files.album_id
               LEFT JOIN track_version_choices tc ON tc.profil_id = ?1 AND tc.track_id = files.id
              ORDER BY files.album_id, files.disc_number, files.track_number, files.path",
        )
        .bind(profil_id)
        .fetch_all(exec)
        .await
    }

    /// La qualité des fiches d'un album ; les choix faits titre par titre s'effacent.
    pub async fn set_album(conn: &mut sqlx::SqliteConnection, profil_id: i64, albums: &[String], sound: Option<&str>) -> Result<(), sqlx::Error> {
        let albums = serde_json::json!(albums).to_string();
        sqlx::query("DELETE FROM album_version_choices WHERE profil_id = ? AND album_id IN (SELECT value FROM json_each(?))")
            .bind(profil_id)
            .bind(&albums)
            .execute(&mut *conn)
            .await?;
        sqlx::query(
            "DELETE FROM track_version_choices WHERE profil_id = ?
                AND track_id IN (SELECT id FROM library_tracks WHERE library_album_id IN (SELECT value FROM json_each(?)))",
        )
        .bind(profil_id)
        .bind(&albums)
        .execute(&mut *conn)
        .await?;
        if let Some(sound) = sound {
            sqlx::query("INSERT INTO album_version_choices (profil_id, album_id, sound) SELECT ?, value, ? FROM json_each(?)")
                .bind(profil_id)
                .bind(sound)
                .bind(&albums)
                .execute(&mut *conn)
                .await?;
        }
        Ok(())
    }

    /// Le fichier choisi parmi ceux d'un titre ; aucun : celui de l'album.
    pub async fn set_song(conn: &mut sqlx::SqliteConnection, profil_id: i64, files: &[String], picked: Option<&str>) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM track_version_choices WHERE profil_id = ? AND track_id IN (SELECT value FROM json_each(?))")
            .bind(profil_id)
            .bind(serde_json::json!(files).to_string())
            .execute(&mut *conn)
            .await?;
        if let Some(picked) = picked {
            sqlx::query("INSERT INTO track_version_choices (profil_id, track_id) VALUES (?, ?)").bind(profil_id).bind(picked).execute(&mut *conn).await?;
        }
        Ok(())
    }
}
