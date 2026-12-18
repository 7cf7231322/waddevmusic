use serde::Deserialize;

/// Payload de POST /api/found-playlists/{library}/import.
#[derive(Debug, Deserialize)]
pub struct FoundImportRequest {
    pub chosen: Vec<i64>,
    #[serde(default)]
    pub refused: Vec<i64>,
}
