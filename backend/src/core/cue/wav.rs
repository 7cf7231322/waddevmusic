//! Une piste présentée comme un fichier WAVE que l'on peut parcourir : le lecteur de la carte
//! son et d'AirPlay la lit sans savoir qu'elle fait partie d'un fichier plus long.

use std::io::{self, Read, Seek, SeekFrom};

use karbon_audio::decoder::{AudioDecoder, AudioPlanes, SampleFormat};
use karbon_audio::encoder::{WavSampleFormat, wav_header, write_wav_float, write_wav_int};
use karbon_audio::transcoder::DsdPcmDecoder;

pub struct WavReader {
    decoder: Box<dyn AudioDecoder>,
    header: Vec<u8>,
    /// Octets d'un échantillon, tous canaux compris.
    frame_bytes: u64,
    data_len: u64,
    position: u64,
    /// Échantillons décodés, et la position dans le fichier du premier octet de `buffer`.
    buffer: Vec<u8>,
    buffer_at: u64,
}

impl WavReader {
    pub fn new(mut decoder: Box<dyn AudioDecoder>) -> io::Result<Self> {
        if decoder.spec().format == SampleFormat::Dsd {
            // Le WAVE ne porte pas de DSD.
            let rate = super::stream::dsd_pcm_rate(decoder.spec());
            decoder = Box::new(DsdPcmDecoder::new(decoder, rate)?);
        }
        let spec = decoder.spec();
        let format = match spec.format {
            SampleFormat::Int { bits } => WavSampleFormat::Int { bits },
            _ => WavSampleFormat::Float32,
        };
        let frames = decoder
            .total_frames()
            .or_else(|| decoder.estimated_total_frames())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Durée de la piste CUE inconnue"))?;
        let frame_bytes = u64::from(spec.channels) * u64::from(format.container_bytes());
        let data_len = frames * frame_bytes;
        let header = wav_header(spec.sample_rate, spec.channels, format, Some(data_len));
        let buffer_at = header.len() as u64;
        Ok(Self { decoder, header, frame_bytes, data_len, position: 0, buffer: Vec::new(), buffer_at })
    }

    pub fn len(&self) -> u64 {
        self.header.len() as u64 + self.data_len
    }

    fn buffer_end(&self) -> u64 {
        self.buffer_at + self.buffer.len() as u64
    }

    /// Décode jusqu'à ce que `buffer` contienne la position ; faux à la fin du son.
    fn fill(&mut self) -> io::Result<bool> {
        let data_at = self.header.len() as u64;
        if self.position < self.buffer_at || self.position > self.buffer_end() {
            let frame = (self.position - data_at) / self.frame_bytes;
            let reached = self.decoder.seek(frame)?;
            self.buffer.clear();
            self.buffer_at = data_at + reached * self.frame_bytes;
        }
        while self.position >= self.buffer_end() {
            self.buffer_at = self.buffer_end();
            self.buffer.clear();
            let Some(block) = self.decoder.next_block()? else { return Ok(false) };
            match (block.planes, block.spec.format) {
                (AudioPlanes::Int(planes), SampleFormat::Int { bits }) => {
                    let planes: Vec<&[i32]> = planes.iter().map(|p| &p[..block.frames]).collect();
                    write_wav_int(&planes, bits, &mut self.buffer);
                }
                (AudioPlanes::Float(planes), _) => {
                    let planes: Vec<&[f32]> = planes.iter().map(|p| &p[..block.frames]).collect();
                    write_wav_float(&planes, &mut self.buffer);
                }
                _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "Format de piste inattendu")),
            }
        }
        Ok(true)
    }
}

impl Read for WavReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() || self.position >= self.len() {
            return Ok(0);
        }
        let source = if let Some(left) = self.header.get(self.position as usize..).filter(|left| !left.is_empty()) {
            left
        } else {
            if !self.fill()? {
                return Ok(0);
            }
            &self.buffer[(self.position - self.buffer_at) as usize..]
        };
        let count = source.len().min(out.len()).min((self.len() - self.position) as usize);
        out[..count].copy_from_slice(&source[..count]);
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for WavReader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let target = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.len().checked_add_signed(by),
            SeekFrom::Current(by) => self.position.checked_add_signed(by),
        };
        self.position = target.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Position avant le début"))?;
        Ok(self.position)
    }
}
