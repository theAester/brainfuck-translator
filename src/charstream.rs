// text_stream.rs
// AI GENERATED
// why tf is this not a part of rust std???? god knows...
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(unused)]
pub enum Encoding {
    Utf8,
    Utf16LE,
    Utf16BE,
    Utf32LE,
    Utf32BE,
    Ascii,
    Iso8859_1,
}

#[derive(Debug)]
#[allow(unused)]
pub struct FileMeta {
    pub size_bytes: u64,
    pub encoding: Encoding,
}
/// File metadata plus a guessed (or fallback) text encoding.
///
/// This function opens the file, reads a small prefix for BOM/heuristics,
/// and returns the file size along with the selected encoding.
///
/// Note: encoding detection here is based on BOM presence and a small UTF-8
/// validity heuristic on the sampled prefix. It does not guarantee the entire
/// file is valid under the guessed encoding.
///
/// # Errors
/// Returns an `io::Error` if the file cannot be opened, read, or queried.
///
/// # Examples
/// ```ignore
/// let meta = file\_meta\_and\_encoding("input.txt", Encoding::Iso8859\_1)?;
/// println!("{:?}", meta.encoding);
/// ```
pub fn file_meta_and_encoding<P: AsRef<Path>>(path: P, fallback: Encoding) -> io::Result<FileMeta> {
    let f = File::open(&path)?;
    let size_bytes = f.metadata()?.len();

    let mut r = BufReader::new(f);

    let mut head = [0u8; 4];
    let n = r.read(&mut head)?;
    let head = &head[..n];

    let enc = detect_encoding_by_bom_or_heuristic(head, fallback);

    Ok(FileMeta {
        size_bytes,
        encoding: enc,
    })
}

fn detect_encoding_by_bom_or_heuristic(head: &[u8], fallback: Encoding) -> Encoding {
    if head.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Encoding::Utf8;
    }
    if head.starts_with(&[0xFF, 0xFE]) {
        return Encoding::Utf16LE;
    }
    if head.starts_with(&[0xFE, 0xFF]) {
        return Encoding::Utf16BE;
    }
    if head.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        return Encoding::Utf32LE;
    }
    if head.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        return Encoding::Utf32BE;
    }

    if is_probably_utf8(head) {
        Encoding::Utf8
    } else {
        fallback
    }
}

fn is_probably_utf8(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}

/// A streaming character iterator over a file’s contents.
///
/// `CharStream` decodes the underlying file bytes according to the chosen
/// `Encoding` and yields `char`s one by one without loading the entire file
/// into memory.
///
/// The iterator yields:
/// - `Some(Ok(char))` for decoded characters,
/// - `None` when reaching a normal end-of-file,
/// - `Some(Err(_))` for decode errors (including unexpected/truncated
///   sequences).
///
/// # Errors
/// Decoding errors are reported via `Iterator<Item = io::Result<char>>`.
pub struct CharStream {
    reader: BufReader<File>,
    encoding: Encoding,

    utf8_pending: Vec<u8>,
    done: bool,
}

impl CharStream {
    /// A streaming character iterator over a file’s contents.
    ///
    /// `CharStream` decodes the underlying file bytes according to the chosen
    /// `Encoding` and yields `char`s one by one without loading the entire file
    /// into memory.
    ///
    /// The iterator yields:
    /// - `Some(Ok(char))` for decoded characters,
    /// - `None` when reaching a normal end-of-file,
    /// - `Some(Err(_))` for decode errors (including unexpected/truncated
    ///   sequences).
    ///
    /// # Errors
    /// Decoding errors are reported via `Iterator<Item = io::Result<char>>`.
    pub fn open<P: AsRef<Path>>(path: P, encoding: Encoding) -> io::Result<Self> {
        let file = File::open(path)?;
        Ok(CharStream {
            reader: BufReader::new(file),
            encoding,
            utf8_pending: Vec::new(),
            done: false,
        })
    }
    /// Open a file and create a streaming decoder and attempt to detect encoding from the file prefix.
    ///
    /// The detector uses BOM (when present) and otherwise falls back to a heuristic
    /// (e.g., “looks like UTF-8”) or the provided `fallback`.
    ///
    /// # Errors
    /// Returns an `io::Error` if the file cannot be opened.
    pub fn open_detected<P: AsRef<Path>>(path: P, fallback: Encoding) -> io::Result<Self> {
        let meta = file_meta_and_encoding(&path, fallback)?;
        Self::open(path, meta.encoding)
    }

    /// Read up to `buf.len()` bytes from the underlying reader.
    ///
    /// Returns the number of bytes read:
    /// - `0` indicates normal EOF,
    /// - `buf.len()` indicates the buffer was completely filled.
    ///
    /// # Errors
    /// Returns an `io::Error` on I/O failure.
    fn read_exact_or_eof(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // Fill as much as possible, return 0 on immediate EOF.
        let mut read = 0;
        while read < buf.len() {
            let n = self.reader.read(&mut buf[read..])?;
            if n == 0 {
                break;
            }
            read += n;
        }
        Ok(read)
    }
}

impl CharStream {
    /// UTF-8 decoder for a single next `char`.
    ///
    /// Uses incremental buffering to handle UTF-8 characters that span multiple reads.
    /// - Returns `None` on normal EOF with no pending bytes.
    /// - Returns `Some(Ok(char))` when a full valid UTF-8 character is decoded.
    /// - Returns `Some(Err(_))` if the stream ends unexpectedly or contains invalid UTF-8.
    fn next_utf8_char(&mut self) -> Option<io::Result<char>> {
        loop {
            // Try to decode the pending bytes as valid UTF-8.
            // If it's valid and contains at least one complete char, emit the first char.
            if let Ok(s) = std::str::from_utf8(&self.utf8_pending) {
                if let Some(ch) = s.chars().next() {
                    let ch_len = ch.len_utf8();
                    if ch_len <= self.utf8_pending.len() {
                        self.utf8_pending.drain(0..ch_len);
                        return Some(Ok(ch));
                    }
                }
            }

            // Need more bytes
            let mut b = [0u8; 1];
            let n = match self.reader.read(&mut b) {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };

            if n == 0 {
                // EOF
                if self.utf8_pending.is_empty() {
                    self.done = true;
                    return None; // normal EOF
                } else {
                    // Incomplete/invalid UTF-8 at end
                    return Some(Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid or incomplete UTF-8 at EOF",
                    )));
                }
            }

            self.utf8_pending.push(b[0]);

            // Cap pending growth to avoid unbounded buffering on garbage
            if self.utf8_pending.len() > 4 {
                return Some(Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid UTF-8 sequence (too many pending bytes)",
                )));
            }
        }
    }

    /// ASCII decoder for a single next `char`.
    ///
    /// Only accepts bytes in `0x00..=0x7F`.
    /// - Returns `None` on EOF.
    /// - Returns `Some(Ok(char))` for valid ASCII.
    /// - Returns `Some(Err(_))` if a non-ASCII byte is encountered or on I/O errors.
    fn next_ascii_char(&mut self) -> Option<io::Result<char>> {
        let mut b = [0u8; 1];
        let n = match self.reader.read(&mut b) {
            Ok(n) => n,
            Err(e) => return Some(Err(e)),
        };

        if n == 0 {
            self.done = true;
            return None;
        }

        let x = b[0];
        if x <= 0x7F {
            Some(Ok(x as char))
        } else {
            Some(Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Non-ASCII byte: 0x{:<02X}", x),
            )))
        }
    }

    /// ISO-8859-1 (Latin-1) decoder for a single next `char`.
    ///
    /// Maps each byte `b` directly to Unicode scalar value `U+00b`.
    /// - Returns `None` on EOF.
    /// - Returns `Some(Ok(char))` for each byte.
    /// - Returns `Some(Err(_))` on I/O errors.
    fn next_iso8859_1_char(&mut self) -> Option<io::Result<char>> {
        let mut b = [0u8; 1];
        let n = match self.reader.read(&mut b) {
            Ok(n) => n,
            Err(e) => return Some(Err(e)),
        };

        if n == 0 {
            self.done = true;
            return None;
        }

        Ok(b[0] as char).into()
    }

    /// UTF-16 decoder (LE) for a single next `char`.
    ///
    /// Handles surrogate pairs and rejects invalid/truncated sequences.
    fn next_utf16_char_le(&mut self) -> Option<io::Result<char>> {
        self.next_utf16_char_endian(true)
    }

    /// UTF-16 decoder (BE) for a single next `char`.
    ///
    /// Handles surrogate pairs and rejects invalid/truncated sequences.
    fn next_utf16_char_be(&mut self) -> Option<io::Result<char>> {
        self.next_utf16_char_endian(false)
    }

    /// UTF-16 decoder (LE or BE) for a single next `char`.
    ///
    /// Handles surrogate pairs and rejects invalid/truncated sequences.
    fn next_utf16_char_endian(&mut self, le: bool) -> Option<io::Result<char>> {
        let mut buf = [0u8; 2];
        let n = match self.read_exact_or_eof(&mut buf) {
            Ok(n) => n,
            Err(e) => return Some(Err(e)),
        };

        if n == 0 {
            self.done = true;
            return None; // normal EOF
        }
        if n < 2 {
            return Some(Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Truncated UTF-16 code unit",
            )));
        }

        let u = if le {
            u16::from_le_bytes(buf)
        } else {
            u16::from_be_bytes(buf)
        };

        // Surrogates
        if (0xD800..=0xDBFF).contains(&u) {
            let mut buf2 = [0u8; 2];
            let n2 = match self.read_exact_or_eof(&mut buf2) {
                Ok(n2) => n2,
                Err(e) => return Some(Err(e)),
            };

            if n2 == 0 {
                return Some(Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Truncated UTF-16 surrogate pair (missing low surrogate)",
                )));
            }
            if n2 < 2 {
                return Some(Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Truncated UTF-16 low surrogate code unit",
                )));
            }

            let v = if le {
                u16::from_le_bytes(buf2)
            } else {
                u16::from_be_bytes(buf2)
            };

            if !(0xDC00..=0xDFFF).contains(&v) {
                return Some(Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid UTF-16 surrogate pair",
                )));
            }

            let codepoint = 0x10000 + (((u as u32 - 0xD800) << 10) | (v as u32 - 0xDC00));
            Some(std::char::from_u32(codepoint).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid UTF-16 codepoint")
            }))
        } else if (0xDC00..=0xDFFF).contains(&u) {
            Some(Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Unexpected low surrogate",
            )))
        } else {
            let ch = std::char::from_u32(u as u32).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid UTF-16 code unit")
            });
            Some(ch)
        }
    }

    /// UTF-32 decoder (LE) for a single next `char`.
    ///
    /// Validates that the resulting code point is a valid Unicode scalar value.
    fn next_utf32_char_le(&mut self) -> Option<io::Result<char>> {
        self.next_utf32_char_endian(true)
    }

    /// UTF-32 decoder (BE) for a single next `char`.
    ///
    /// Validates that the resulting code point is a valid Unicode scalar value.
    fn next_utf32_char_be(&mut self) -> Option<io::Result<char>> {
        self.next_utf32_char_endian(false)
    }

    /// UTF-32 decoder (LE or BE) for a single next `char`.
    ///
    /// Validates that the resulting code point is a valid Unicode scalar value.
    fn next_utf32_char_endian(&mut self, le: bool) -> Option<io::Result<char>> {
        let mut buf = [0u8; 4];
        let n = match self.read_exact_or_eof(&mut buf) {
            Ok(n) => n,
            Err(e) => return Some(Err(e)),
        };

        if n == 0 {
            self.done = true;
            return None;
        }
        if n < 4 {
            return Some(Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Truncated UTF-32 code unit",
            )));
        }

        let x = if le {
            u32::from_le_bytes(buf)
        } else {
            u32::from_be_bytes(buf)
        };

        Some(
            std::char::from_u32(x).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid UTF-32 code point")
            }),
        )
    }
}

// --------- Fix the Iterator match properly (separate from above) ---------

impl Iterator for CharStream {
    type Item = io::Result<char>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let out = match self.encoding {
            Encoding::Utf8 => self.next_utf8_char(),
            Encoding::Ascii => self.next_ascii_char(),
            Encoding::Iso8859_1 => self.next_iso8859_1_char(),
            Encoding::Utf16LE => self.next_utf16_char_le(),
            Encoding::Utf16BE => self.next_utf16_char_be(),
            Encoding::Utf32LE => self.next_utf32_char_le(),
            Encoding::Utf32BE => self.next_utf32_char_be(),
        };

        out
    }
}
