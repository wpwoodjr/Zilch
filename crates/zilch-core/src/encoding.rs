//! File encodings and line endings (architecture-plan.md section 3.4).
//!
//! Every supported encoding round-trips byte for byte: `encode(decode(b)) == b`.

use std::fmt;

/// How a file's bytes map to characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    /// The default for files that aren't valid UTF-8.
    Windows1252,
    /// Byte *n* is character U+00*n*.
    Latin1,
}

impl Encoding {
    pub fn name(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Windows1252 => "Windows-1252",
            Encoding::Latin1 => "Latin-1",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    /// Every line break in the file was CRLF. Stored as LF, written back as CRLF.
    Crlf,
}

/// Everything needed to write a buffer back in the form it was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileFormat {
    pub encoding: Encoding,
    /// A UTF-8 byte-order mark was present (UTF-8 only).
    pub bom: bool,
    pub line_ending: LineEnding,
}

impl FileFormat {
    /// The encoding, and the line endings and byte-order mark if there are
    /// any: `UTF-8`, `Windows-1252 CRLF`.
    pub fn describe(&self) -> String {
        let mut s = self.encoding.name().to_string();
        if self.line_ending == LineEnding::Crlf {
            s.push_str(" CRLF");
        }
        if self.bom {
            s.push_str(" BOM");
        }
        s
    }

    /// Plain UTF-8: no byte-order mark, and lines ending in LF.
    pub fn is_plain(&self) -> bool {
        *self == FileFormat::default()
    }
}

impl Default for FileFormat {
    fn default() -> Self {
        FileFormat {
            encoding: Encoding::Utf8,
            bom: false,
            line_ending: LineEnding::Lf,
        }
    }
}

/// A character that the buffer's encoding can't store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unencodable {
    /// Character index in the buffer.
    pub index: usize,
    pub ch: char,
    pub encoding: Encoding,
}

impl fmt::Display for Unencodable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "character U+{:04X} can't be stored in {}",
            self.ch as u32,
            self.encoding.name()
        )
    }
}

/// Windows-1252 bytes 0x80-0x9F. The five undefined bytes (0x81, 0x8D, 0x8F,
/// 0x90, 0x9D) decode to the same-numbered C1 characters so they round-trip.
const WINDOWS_1252_HIGH: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

fn decode_byte(b: u8, encoding: Encoding) -> char {
    match encoding {
        Encoding::Windows1252 if (0x80..0xA0).contains(&b) => {
            WINDOWS_1252_HIGH[(b - 0x80) as usize]
        }
        _ => char::from(b),
    }
}

fn encode_char(c: char, encoding: Encoding) -> Option<u8> {
    let n = c as u32;
    match encoding {
        Encoding::Utf8 => None,
        Encoding::Latin1 => u8::try_from(n).ok(),
        Encoding::Windows1252 => {
            if n < 0x80 || (0xA0..=0xFF).contains(&n) {
                Some(n as u8)
            } else {
                WINDOWS_1252_HIGH
                    .iter()
                    .position(|&h| h == c)
                    .map(|i| 0x80 + i as u8)
            }
        }
    }
}

/// Decodes a file, detecting its encoding and line endings.
pub fn decode(bytes: &[u8]) -> (String, FileFormat) {
    match std::str::from_utf8(bytes) {
        Ok(s) => match s.strip_prefix('\u{FEFF}') {
            Some(rest) => finish_decode(rest.to_owned(), Encoding::Utf8, true),
            None => finish_decode(s.to_owned(), Encoding::Utf8, false),
        },
        Err(_) => decode_as(bytes, Encoding::Windows1252),
    }
}

/// Decodes a file in a given 8-bit encoding (or UTF-8, lossily if invalid).
pub fn decode_as(bytes: &[u8], encoding: Encoding) -> (String, FileFormat) {
    let text = match encoding {
        Encoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        _ => bytes.iter().map(|&b| decode_byte(b, encoding)).collect(),
    };
    finish_decode(text, encoding, false)
}

fn finish_decode(text: String, encoding: Encoding, bom: bool) -> (String, FileFormat) {
    let lf = text.matches('\n').count();
    let crlf = text.matches("\r\n").count();
    // Only a file whose every line break is CRLF is treated as CRLF. Otherwise
    // any CRs stay in the text, so saving changes nothing.
    let (text, line_ending) = if lf > 0 && crlf == lf {
        (text.replace("\r\n", "\n"), LineEnding::Crlf)
    } else {
        (text, LineEnding::Lf)
    };
    (
        text,
        FileFormat {
            encoding,
            bom,
            line_ending,
        },
    )
}

/// Encodes text, given as chunks, back into a file's bytes.
pub fn encode<'a>(
    chunks: impl IntoIterator<Item = &'a str>,
    format: FileFormat,
) -> Result<Vec<u8>, Unencodable> {
    let mut out = Vec::new();
    if format.bom && format.encoding == Encoding::Utf8 {
        out.extend_from_slice("\u{FEFF}".as_bytes());
    }
    let mut index = 0;
    let mut buf = [0u8; 4];
    for chunk in chunks {
        for c in chunk.chars() {
            if c == '\n' && format.line_ending == LineEnding::Crlf {
                out.push(b'\r');
            }
            match format.encoding {
                Encoding::Utf8 => out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes()),
                encoding => match encode_char(c, encoding) {
                    Some(b) => out.push(b),
                    None => {
                        return Err(Unencodable {
                            index,
                            ch: c,
                            encoding,
                        });
                    }
                },
            }
            index += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(bytes: &[u8]) -> FileFormat {
        let (text, format) = decode(bytes);
        let back = encode([text.as_str()], format).expect("encodable");
        assert_eq!(back, bytes, "round trip failed for {bytes:?}");
        format
    }

    #[test]
    fn every_byte_round_trips_in_every_8_bit_encoding() {
        let all: Vec<u8> = (0..=255).collect();
        for encoding in [Encoding::Windows1252, Encoding::Latin1] {
            let (text, format) = decode_as(&all, encoding);
            assert_eq!(encode([text.as_str()], format).unwrap(), all);
        }
    }

    #[test]
    fn detects_utf8_bom_and_line_endings() {
        assert_eq!(round_trip(b"plain\n").encoding, Encoding::Utf8);
        let f = round_trip("\u{FEFF}caf\u{E9}\r\n".as_bytes());
        assert!(f.bom);
        assert_eq!(f.line_ending, LineEnding::Crlf);
        let (text, _) = decode(b"a\r\nb\r\n");
        assert_eq!(text, "a\nb\n");
    }

    #[test]
    fn invalid_utf8_is_windows_1252() {
        let f = round_trip(b"caf\xE9 \x93quoted\x94\n");
        assert_eq!(f.encoding, Encoding::Windows1252);
        let (text, _) = decode(b"\x80\x93");
        assert_eq!(text, "\u{20AC}\u{201C}");
    }

    #[test]
    fn mixed_line_endings_keep_their_carriage_returns() {
        let f = round_trip(b"a\r\nb\nc\rd\r\r\n");
        assert_eq!(f.line_ending, LineEnding::Lf);
        // Every LF preceded by CR, plus a stray CR: still round-trips.
        assert_eq!(round_trip(b"a\r\r\nb\r\n").line_ending, LineEnding::Crlf);
    }

    #[test]
    fn unencodable_characters_are_reported() {
        let format = FileFormat {
            encoding: Encoding::Windows1252,
            ..FileFormat::default()
        };
        let err = encode(["ab\u{3B1}"], format).unwrap_err();
        assert_eq!(err.index, 2);
        assert_eq!(err.ch, '\u{3B1}');
        // U+0080 has no Windows-1252 byte (0x80 is the euro sign).
        assert!(encode(["\u{80}"], format).is_err());
    }
}
