//! Le passage d'une piste, lu dans le fichier de l'album : mêmes échantillons, aux bornes près.

use std::io;
use std::path::Path;

use karbon_audio::decoder::{AudioBlock, AudioDecoder, AudioPlanes, AudioSpec, DecoderOptions, SampleFormat, TrackId, open_audio_track};

use super::bounds::CueBounds;

pub struct CueDecoder {
    inner: Box<dyn AudioDecoder>,
    start: u64,
    /// `None` : jusqu'à la fin du fichier.
    len: Option<u64>,
    /// Position du prochain bloc de `inner`, comptée depuis le début de la piste (négative avant elle).
    position: i64,
    /// Partie du bloc qui est dans la piste.
    ints: Vec<Vec<i32>>,
    floats: Vec<Vec<f32>>,
    bytes: Vec<Vec<u8>>,
}

impl CueDecoder {
    /// Ouvre `file` (le fichier du disque) et se place au début de la piste.
    pub fn open(file: &Path, bounds: CueBounds) -> io::Result<Self> {
        let decoder = open_audio_track(file, TrackId::WHOLE, DecoderOptions::default())?;
        Self::new(decoder, bounds)
    }

    pub fn new(inner: Box<dyn AudioDecoder>, bounds: CueBounds) -> io::Result<Self> {
        let spec = inner.spec();
        let (mut start, mut len) = bounds.samples(spec.sample_rate);
        if spec.format == SampleFormat::Dsd {
            // Le DSD se lit par octets de huit échantillons.
            let end = len.map(|len| (start + len) & !7);
            start &= !7;
            len = end.map(|end| end - start);
        }
        if inner.total_frames().is_some_and(|total| start >= total) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Piste CUE au-delà de la fin du fichier"));
        }
        let mut decoder = Self { inner, start, len, position: 0, ints: Vec::new(), floats: Vec::new(), bytes: Vec::new() };
        if start > 0 {
            decoder.seek(0)?;
        }
        Ok(decoder)
    }

    fn bounded(&self, total: Option<u64>) -> Option<u64> {
        match (total.map(|total| total.saturating_sub(self.start)), self.len) {
            (Some(left), Some(len)) => Some(left.min(len)),
            (left, len) => left.or(len),
        }
    }

    fn landed(&mut self, reached: u64) -> u64 {
        self.position = reached as i64 - self.start as i64;
        self.position.max(0) as u64
    }
}

impl AudioDecoder for CueDecoder {
    fn spec(&self) -> AudioSpec {
        self.inner.spec()
    }

    fn total_frames(&self) -> Option<u64> {
        self.bounded(self.inner.total_frames())
    }

    fn estimated_total_frames(&self) -> Option<u64> {
        self.bounded(self.inner.estimated_total_frames())
    }

    fn next_block(&mut self) -> io::Result<Option<AudioBlock<'_>>> {
        let Self { inner, len, position, ints, floats, bytes, .. } = self;
        loop {
            if len.is_some_and(|len| *position >= len as i64) {
                return Ok(None);
            }
            let Some(block) = inner.next_block()? else { return Ok(None) };
            let (first, frames) = (*position, block.frames as i64);
            *position += frames;
            let skip = (-first).clamp(0, frames);
            let end = len.map_or(frames, |len| (len as i64 - first).min(frames));
            if end <= skip {
                continue;
            }
            let kept = (end - skip) as usize;
            let planes = match block.planes {
                AudioPlanes::Int(planes) => AudioPlanes::Int(keep(planes, ints, skip as usize, kept)),
                AudioPlanes::Float(planes) => AudioPlanes::Float(keep(planes, floats, skip as usize, kept)),
                AudioPlanes::Dsd(planes) => AudioPlanes::Dsd(keep(planes, bytes, skip as usize / 8, kept.div_ceil(8))),
            };
            return Ok(Some(AudioBlock { spec: block.spec, frames: kept, planes }));
        }
    }

    fn seek(&mut self, frame: u64) -> io::Result<u64> {
        let frame = self.len.map_or(frame, |len| frame.min(len));
        let reached = self.inner.seek(self.start + frame)?;
        Ok(self.landed(reached))
    }

    fn seek_near(&mut self, frame: u64) -> io::Result<u64> {
        let frame = self.len.map_or(frame, |len| frame.min(len));
        let reached = self.inner.seek_near(self.start + frame)?;
        Ok(self.landed(reached))
    }
}

/// `count` éléments de chaque canal à partir de `from`, dans les tampons de la piste.
fn keep<'a, T: Copy>(planes: &[Vec<T>], kept: &'a mut Vec<Vec<T>>, from: usize, count: usize) -> &'a [Vec<T>] {
    kept.resize_with(planes.len(), Vec::new);
    for (plane, out) in planes.iter().zip(kept.iter_mut()) {
        out.clear();
        out.extend_from_slice(&plane[from..from + count]);
    }
    kept
}
