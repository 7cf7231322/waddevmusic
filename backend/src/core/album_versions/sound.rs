//! Le son d'un fichier : deux fichiers du même son ne sont pas deux qualités.

use serde::Serialize;

const LOSSLESS: [&str; 9] = ["FLAC", "ALAC", "WAV", "AIFF", "AIF", "APE", "WV", "WAVPACK", "TTA"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sound {
    /// 6 DSD, 5 Hi-Res, 4 Qualité CD, 3 Haute qualité, 2 Standard.
    pub rank: i64,
    /// En capitales.
    pub format: String,
    /// Zéro avec perte.
    pub bits: i64,
    pub rate: i64,
    pub kbps: i64,
}

impl Sound {
    /// `None` : format ou débit inconnu, rien à comparer.
    pub fn of(format: &str, bits: i64, rate: i64, kbps: i64) -> Option<Self> {
        let format = format.trim().to_uppercase();
        let rank = match format.as_str() {
            "" => return None,
            _ if bits == 1 => 6,
            "DSF" | "DFF" => 6,
            f if LOSSLESS.contains(&f) => if bits > 16 || rate > 48_000 { 5 } else { 4 },
            _ if kbps >= 224 => 3,
            _ if kbps >= 1 => 2,
            _ => return None,
        };
        let (bits, rate) = match rank {
            2 | 3 => (0, 0),
            6 => (1, rate),
            _ => (bits, rate),
        };
        Some(Self { rank, format, bits, rate, kbps })
    }

    /// Ce qui distingue deux qualités, gardé en base ; avec perte, le format seul.
    pub fn key(&self) -> String {
        if self.rank <= 3 { self.format.clone() } else { format!("{}|{}|{}|{}", self.rank, self.format, self.bits, self.rate) }
    }

    /// Place, la meilleure en plus grand.
    pub fn order(&self) -> (i64, i64, i64, i64) {
        (self.rank, self.bits, self.rate, self.kbps)
    }
}
