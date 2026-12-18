//! Compteurs d'une bibliothèque (albums et pistes, par artiste et au total), remis
//! d'aplomb après des suppressions ou des changements d'artiste.

use std::collections::HashMap;

use crate::entity::artist::artist::ArtistCreate;
use crate::entity::library::library_artist::LibraryArtistCreate;
use crate::repository::artist::artist_repository::ArtistRepository;
use crate::repository::library::library_album_artist_repository::LibraryAlbumArtistRepository;
use crate::repository::library::library_album_repository::LibraryAlbumRepository;
use crate::repository::library::library_artist_repository::LibraryArtistRepository;
use crate::repository::library::library_pin_repository::LibraryPinRepository;
use crate::repository::library::library_repository::LibraryRepository;
use crate::repository::library::library_track_repository::LibraryTrackRepository;
use crate::utils::http::command_reply::CommandError;
use crate::utils::string::string::{normalize_name, normalize_sort_name};

/// Le nom donné à un album dont les pistes n'ont pas d'artiste commun.
pub(crate) const VARIOUS_ARTISTS: &str = "Various Artists";

/// Compteurs d'albums et de pistes d'une bibliothèque, après suppressions et changements d'artiste
/// (aucun déclencheur ne couvre le second cas).
pub(crate) async fn recount_library(tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>, library_id: i64) -> Result<(), String> {
    LibraryArtistRepository::recount_albums(&mut **tx, library_id)
        .await
        .map_err(|e| format!("Compteur d'albums par artiste : {e}"))?;

    LibraryArtistRepository::recount_tracks(&mut **tx, library_id)
        .await
        .map_err(|e| format!("Compteur de pistes par artiste : {e}"))?;

    LibraryRepository::recount_albums(&mut **tx, library_id)
        .await
        .map_err(|e| format!("Compteur d'albums : {e}"))?;
    Ok(())
}

/// Rattache les pistes, artistes d'album et épingles de la fiche `lost` à `guard`, puis la supprime.
pub(crate) async fn merge_into(tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>, guard: &str, lost: &str) -> Result<(), CommandError> {
    LibraryTrackRepository::move_to_album(&mut **tx, lost, guard)
        .await?;

    // Sans ça la cascade les emporterait avec la fiche.
    LibraryAlbumArtistRepository::copy_to_album(&mut **tx, lost, guard)
        .await?;

    // Même raison ; si `guard` est déjà épinglée, la cascade retire le doublon.
    LibraryPinRepository::move_album(&mut **tx, lost, guard)
        .await?;

    LibraryAlbumRepository::delete_by_id(&mut **tx, lost)
        .await?;
    Ok(())
}

/// Les déclencheurs comptent les pistes insérées, pas déplacées.
pub(crate) async fn recount_album(tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>, album_id: &str) -> Result<(), CommandError> {
    LibraryAlbumRepository::recount(&mut **tx, album_id)
        .await?;
    Ok(())
}

/// L'artiste portant ce nom, créé et rattaché à la bibliothèque s'il manque.
pub(crate) async fn resolve_artist(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    known_items: &mut HashMap<String, String>,
    name: &str,
    library_id: i64,
) -> Result<String, CommandError> {
    let key = normalize_name(name);
    let artist_id = match known_items.get(&key) {
        Some(id) => id.clone(),
        None => {
            let created = ArtistRepository::insert_artist(
                &mut **tx,
                ArtistCreate {
                    name: name.to_string(),
                    name_normalized: key.clone(),
                    sort_name: normalize_sort_name(name),
                },
            )
            .await?;
            known_items.insert(key, created.id.clone());
            created.id
        }
    };

    LibraryArtistRepository::insert_library_artist(
        &mut **tx,
        LibraryArtistCreate {
            library_id,
            artist_id: artist_id.clone(),
        },
    )
    .await?;

    Ok(artist_id)
}
