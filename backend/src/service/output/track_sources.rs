//! Ce que le lecteur de la carte son et d'AirPlay ne trouve pas sur le disque : radios, et
//! pistes CUE (le passage de leur fichier, présenté comme un fichier à part).

use std::io;
use std::path::Path;
use std::sync::Arc;

use karbon_audio::decoder::{StreamInput, StreamKind};
use karbon_audio::player::SourceProvider;

use super::local_radio;
use crate::core::cue::decoder::CueDecoder;
use crate::core::cue::virtual_path;
use crate::core::cue::wav::WavReader;
use crate::service::library::cue_bounds;

pub fn provider() -> SourceProvider {
    let radios = local_radio::sources();
    Arc::new(move |path: &Path| cue_track(path).or_else(|| radios.as_ref().and_then(|open| open(path))))
}

fn cue_track(path: &Path) -> Option<io::Result<StreamInput>> {
    let path = path.to_str()?;
    let (audio, _) = virtual_path::parse(path)?;
    Some(open_cue(path, audio))
}

/// Deux pistes voisines ont le même format et se touchent à l'échantillon : le lecteur enchaîne sans blanc.
fn open_cue(path: &str, audio: &str) -> io::Result<StreamInput> {
    let decoder = CueDecoder::open(Path::new(audio), cue_bounds::find(path)?)?;
    let reader = WavReader::new(Box::new(decoder))?;
    let len = reader.len();
    Ok(StreamInput { reader: Box::new(reader), kind: StreamKind::Progressive { len: Some(len) }, format: None })
}
