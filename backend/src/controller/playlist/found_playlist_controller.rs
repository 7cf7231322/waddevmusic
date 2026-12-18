//! Les listes .m3u, .m3u8 et .xspf trouvées pendant l'analyse d'une bibliothèque (#116).

use axum::Json;
use axum::extract::{Path, State};
use karbon::http::AppState;

use crate::request::playlist::found_playlist::FoundImportRequest;
use crate::security::guard::{ActiveProfil, ensure_library};
use crate::service::playlist::found_playlists;
use crate::utils::http::command_reply::{Reply, json, ok};

pub struct FoundPlaylistController;

#[karbon::controller(prefix = "/found-playlists")]
impl FoundPlaylistController {

    /// Les listes en attente d'un choix, avec leurs titres retrouvés.
    #[karbon::get("/{library}")]
    async fn list(State(state): State<AppState>, profil: ActiveProfil, Path(library): Path<i64>) -> Reply {
        ensure_library(&state, &profil, library).await?;
        json(found_playlists::load(state.db.pool(), library).await)
    }

    /// Combien de listes attendent un choix.
    #[karbon::get("/{library}/count")]
    async fn count(State(state): State<AppState>, profil: ActiveProfil, Path(library): Path<i64>) -> Reply {
        ensure_library(&state, &profil, library).await?;
        ok(found_playlists::count(state.db.pool(), library).await)
    }

    /// Le message de fin d'analyse, rendu une seule fois ; vide s'il n'y a rien de nouveau.
    #[karbon::post("/{library}/news")]
    async fn news(State(state): State<AppState>, profil: ActiveProfil, Path(library): Path<i64>) -> Reply {
        ensure_library(&state, &profil, library).await?;
        json(found_playlists::news(state.db.pool(), library).await)
    }

    /// Importe les listes choisies ; les refusées ne sont plus proposées d'office.
    #[karbon::post("/{library}/import")]
    async fn import(State(state): State<AppState>, profil: ActiveProfil, Path(library): Path<i64>, Json(payload): Json<FoundImportRequest>) -> Reply {
        ensure_library(&state, &profil, library).await?;
        json(found_playlists::import(state.db.pool(), library, &payload.chosen, &payload.refused).await)
    }
}
