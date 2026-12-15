//! Texte d'un `.cue` sans encodage annoncé : BOM, UTF-8, sinon Windows-1252 ou Windows-1251.

/// Octets 0x80 à 0x9F de Windows-1252 ; au-delà, l'octet est le caractère.
const CP1252: [u16; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F,
    0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];

/// Octets 0x80 à 0xBF de Windows-1251 ; de 0xC0 à 0xFF, l'alphabet russe de А à я.
const CP1251: [u16; 64] = [
    0x0402, 0x0403, 0x201A, 0x0453, 0x201E, 0x2026, 0x2020, 0x2021, 0x20AC, 0x2030, 0x0409, 0x2039, 0x040A, 0x040C, 0x040B, 0x040F,
    0x0452, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x98, 0x2122, 0x0459, 0x203A, 0x045A, 0x045C, 0x045B, 0x045F,
    0xA0, 0x040E, 0x045E, 0x0408, 0xA4, 0x0490, 0xA6, 0xA7, 0x0401, 0xA9, 0x0404, 0xAB, 0xAC, 0xAD, 0xAE, 0x0407,
    0xB0, 0xB1, 0x0406, 0x0456, 0x0491, 0xB5, 0xB6, 0xB7, 0x0451, 0x2116, 0x0454, 0xBB, 0x0458, 0x0405, 0x0455, 0x0457,
];

pub fn decode(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = rest.chunks_exact(2).map(|pair| unit([pair[0], pair[1]])).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_string(),
            Err(_) if is_cyrillic(bytes) => bytes.iter().map(|&b| cp1251(b)).collect(),
            Err(_) => bytes.iter().map(|&b| cp1252(b)).collect(),
        },
    }
}

/// Un mot russe est fait de lettres accolées ; en français ou en allemand, une lettre accentuée est isolée.
fn is_cyrillic(bytes: &[u8]) -> bool {
    let letter = |i: usize| bytes.get(i).is_some_and(|&b| b >= 0xC0);
    let letters: Vec<usize> = (0..bytes.len()).filter(|&i| letter(i)).collect();
    let joined = letters.iter().filter(|&&i| letter(i + 1) || (i > 0 && letter(i - 1))).count();
    joined >= 4 && joined * 3 > letters.len() * 2
}

fn cp1252(byte: u8) -> char {
    let code = if (0x80..0xA0).contains(&byte) { CP1252[usize::from(byte - 0x80)] } else { u16::from(byte) };
    char::from_u32(u32::from(code)).unwrap_or('\u{FFFD}')
}

fn cp1251(byte: u8) -> char {
    let code = match byte {
        0..0x80 => u16::from(byte),
        0x80..0xC0 => CP1251[usize::from(byte - 0x80)],
        _ => 0x0410 + u16::from(byte - 0xC0),
    };
    char::from_u32(u32::from(code)).unwrap_or('\u{FFFD}')
}
