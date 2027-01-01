//! ISO2709 directory: the entry list between the leader and the first field.
//!
//! Entry layout is taken from the leader's entry map (bytes 20–23), never
//! hardcoded to 12 bytes: an entry is the 3-byte tag, then `m0` length
//! digits and `m1` start digits (MARC21: `4500` → 3 + 4 + 5 = 12).

use crate::marc::record::{FIELD_TERMINATOR, ParseError, ParseErrorKind};

/// One directory entry: tag, field length and start offset (relative to the
/// base address of data).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// 3 ASCII digits, e.g. `245`.
    pub tag: String,
    /// Field length in bytes, including the field terminator.
    pub length: usize,
    /// Start offset relative to the base address.
    pub start: usize,
}

/// The parsed directory of one record, in directory order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Directory {
    pub entries: Vec<DirectoryEntry>,
}

impl Directory {
    /// Parse `bytes` (exactly the entry area, without the trailing 0x1E).
    /// `len_digits` / `start_digits` come from the leader's entry map
    /// (bytes 20 / 21); with them, `entry_length` is
    /// `3 + len_digits + start_digits`. `None` when the area is ragged or
    /// any entry is malformed (non-digit tag, length or start): the caller
    /// then falls back to scanning the data area.
    pub fn parse(bytes: &[u8], len_digits: usize, start_digits: usize) -> Option<Directory> {
        if len_digits == 0 || start_digits == 0 {
            return None;
        }
        let entry_length = 3 + len_digits + start_digits;
        if bytes.len() % entry_length != 0 {
            return None;
        }
        let mut entries = Vec::new();
        for chunk in bytes.chunks_exact(entry_length) {
            let tag = std::str::from_utf8(&chunk[..3]).ok()?;
            if !tag.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let length = digit_field(&chunk[3..3 + len_digits])?;
            let start = digit_field(&chunk[3 + len_digits..3 + len_digits + start_digits])?;
            entries.push(DirectoryEntry {
                tag: tag.to_string(),
                length,
                start,
            });
        }
        Some(Directory { entries })
    }

    /// Whether the entries' spans exactly tile `data` (the area from the
    /// base address to just before the record terminator), each field ending
    /// at a field terminator, in ascending order. Only then is the directory
    /// trusted as-is; otherwise the caller repairs by scanning.
    pub fn spans_tile_data(&self, data: &[u8]) -> bool {
        let mut expected_start = 0usize;
        for entry in &self.entries {
            if entry.start != expected_start {
                return false;
            }
            let end = entry.start + entry.length;
            if entry.length == 0 || end > data.len() {
                return false;
            }
            if data[end - 1] != FIELD_TERMINATOR {
                return false;
            }
            expected_start = end;
        }
        expected_start == data.len()
    }
}

/// ASCII digits → number; `None` if empty or not all digits.
fn digit_field(bytes: &[u8]) -> Option<usize> {
    if bytes.is_empty() || !bytes.iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

/// Scan the data area into field spans, each ending at a 0x1E. This is the
/// repair path for drifted directory offsets: the data area is
/// self-delimiting, so the fields can be recovered without the directory.
/// Returns the spans (start, length) and the number of trailing bytes that
/// belonged to no field (junk before the record terminator).
pub fn scan_field_spans(data: &[u8]) -> (Vec<(usize, usize)>, usize) {
    let mut spans = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        match data[pos..].iter().position(|&b| b == FIELD_TERMINATOR) {
            Some(k) => {
                let end = pos + k + 1;
                spans.push((pos, end - pos));
                pos = end;
            }
            None => {
                // No more field terminators: the rest is trailing junk.
                return (spans, data.len() - pos);
            }
        }
    }
    (spans, 0)
}

/// The error for a structurally unusable record (no field terminators in the
/// data area).
pub fn bad_directory_error(offset: usize, detail: &str) -> ParseError {
    ParseError {
        kind: ParseErrorKind::BadDirectory,
        offset,
        detail: detail.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // MARC21 entries: 3 + 4 + 5 = 12 bytes.
    #[test]
    fn test_directory_parses_marc21_entries() {
        // 001 (length 11, start 0), 020 (length 14, start 11),
        // 245 (length 17, start 25).
        let bytes = b"001001100000020001400011245001700025";
        let dir = Directory::parse(bytes, 4, 5).unwrap();
        assert_eq!(dir.entries.len(), 3);
        assert_eq!(dir.entries[0].tag, "001");
        assert_eq!((dir.entries[0].length, dir.entries[0].start), (11, 0));
        assert_eq!(dir.entries[2].tag, "245");
        assert_eq!((dir.entries[2].length, dir.entries[2].start), (17, 25));
    }

    #[test]
    fn test_malformed_entries_are_rejected() {
        assert!(
            Directory::parse(b"xx100001100000", 4, 5).is_none(),
            "non-digit tag"
        );
        assert!(
            Directory::parse(b"00100ab000000", 4, 5).is_none(),
            "non-digit length"
        );
        assert!(
            Directory::parse(b"001000110000x", 4, 5).is_none(),
            "non-digit start"
        );
        assert!(Directory::parse(b"00100011", 4, 5).is_none(), "ragged area");
    }

    #[test]
    fn test_tiling_validation() {
        // Two fields: [0,11) and [11,26), data 26 bytes ending in 0x1E.
        let mut data = vec![b'x'; 26];
        data[10] = FIELD_TERMINATOR;
        data[25] = FIELD_TERMINATOR;
        let dir = Directory {
            entries: vec![
                DirectoryEntry {
                    tag: "001".into(),
                    length: 11,
                    start: 0,
                },
                DirectoryEntry {
                    tag: "245".into(),
                    length: 15,
                    start: 11,
                },
            ],
        };
        assert!(dir.spans_tile_data(&data));
        // A field that does not end at a terminator breaks the tiling.
        let drifted = Directory {
            entries: vec![
                DirectoryEntry {
                    tag: "001".into(),
                    length: 10,
                    start: 0,
                },
                DirectoryEntry {
                    tag: "245".into(),
                    length: 15,
                    start: 11,
                },
            ],
        };
        assert!(!drifted.spans_tile_data(&data));
        // Data longer than the entries tile is not clean either.
        let longer = vec![b'x'; 27];
        assert!(!dir.spans_tile_data(&longer));
        // An empty directory tiles only empty data.
        assert!(Directory::default().spans_tile_data(&[]));
        assert!(!Directory::default().spans_tile_data(&data));
    }

    #[test]
    fn test_scan_recovers_field_spans() {
        let mut data = Vec::new();
        data.extend_from_slice(b"12345");
        data.push(FIELD_TERMINATOR);
        data.extend_from_slice(b"\x1faTitle\x1fbRest");
        data.push(FIELD_TERMINATOR);
        data.extend_from_slice(b"junk"); // no terminator: trailing bytes
        let (spans, junk) = scan_field_spans(&data);
        assert_eq!(spans, vec![(0, 6), (6, 14)]);
        assert_eq!(junk, 4);
        assert_eq!(&data[spans[0].0..spans[0].0 + spans[0].1], b"12345\x1e");
        // A data area without any terminator yields no spans at all.
        let (spans, junk) = scan_field_spans(b"no terminators here");
        assert!(spans.is_empty());
        assert_eq!(junk, 19);
    }
}
