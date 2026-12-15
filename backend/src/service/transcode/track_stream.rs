//! Flux d'un morceau pour une réponse HTTP : fichier ou piste d'image SACD (le moteur), ou
//! piste CUE (le passage de son fichier).

use std::io::{self, Read};
use std::path::Path;

use karbon_audio::decoder::{AudioDecoder, AudioSpec, DecoderOptions, open_audio_track};
use karbon_audio::library::TrackRef;
use karbon_audio::streaming::{AudioStream, ClientFormats, StreamOptions, open_stream_for};

use crate::core::cue::bounds::CueBounds;
use crate::core::cue::decoder::CueDecoder;
use crate::core::cue::stream::CueStream;
use crate::utils::files::track_path::fs_path;

pub enum TrackStream {
    Whole(Box<AudioStream>),
    Cue(Box<CueStream>),
}

impl TrackStream {
    /// `cue` : les bornes de la piste, si `track` en est une d'une feuille CUE.
    pub fn open(track: &TrackRef, cue: Option<CueBounds>, options: &StreamOptions, client: &ClientFormats) -> io::Result<Self> {
        Ok(match cue {
            Some(bounds) => Self::Cue(Box::new(CueStream::open(Path::new(fs_path(&track.path.to_string_lossy())), bounds, options, client)?)),
            None => Self::Whole(Box::new(open_stream_for(track.clone(), options, client)?)),
        })
    }

    pub fn mime_type(&self) -> &'static str {
        match self {
            Self::Whole(stream) => stream.mime_type(),
            Self::Cue(stream) => stream.mime_type(),
        }
    }

    /// Taille d'un fichier servi tel quel ; `None` pour un flux converti.
    pub fn content_length(&self) -> Option<u64> {
        match self {
            Self::Whole(stream) => stream.content_length(),
            Self::Cue(_) => None,
        }
    }

    pub fn is_transcoded(&self) -> bool {
        match self {
            Self::Whole(stream) => stream.is_transcoded(),
            Self::Cue(_) => true,
        }
    }

    pub fn spec(&self) -> AudioSpec {
        match self {
            Self::Whole(stream) => stream.spec(),
            Self::Cue(stream) => stream.spec(),
        }
    }

    pub fn seek_bytes(&mut self, offset: u64) -> io::Result<()> {
        match self {
            Self::Whole(stream) => stream.seek_bytes(offset),
            Self::Cue(_) => Err(io::Error::new(io::ErrorKind::Unsupported, "Flux converti : pas d'accès par plage d'octets")),
        }
    }
}

impl Read for TrackStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Whole(stream) => stream.read(buffer),
            Self::Cue(stream) => stream.read(buffer),
        }
    }
}

/// Le décodeur d'un morceau, limité à son passage pour une piste CUE.
pub fn open_decoder(track: &TrackRef, cue: Option<CueBounds>) -> io::Result<Box<dyn AudioDecoder>> {
    match cue {
        Some(bounds) => Ok(Box::new(CueDecoder::open(Path::new(fs_path(&track.path.to_string_lossy())), bounds)?)),
        None => open_audio_track(&track.path, track.track, DecoderOptions::default()),
    }
}
