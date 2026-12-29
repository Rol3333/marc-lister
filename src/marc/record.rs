//! ISO2709 record and file model — planned API (implemented in Phase 2).
//!
//! Two entry points are planned:
//!
//! * [`MarcRecord::parse`] — one record from its own bytes (leader length
//!   drives the extent).
//! * [`MarcFile`] — all records in a `.mrc` file. For large files Phase 2
//!   must decide between an eager `parse` and a lazy
//!   index-then-parse-on-demand design (leader-length scan producing
//!   offsets, parse only the current record). The roadmap recommends the
//!   lazy design; see docs/development-roadmap.md, Phase 2.

use crate::marc::directory::Directory;
use crate::marc::fields::Field;

/// A parsed MARC21 record.
#[derive(Debug, Clone)]
pub struct MarcRecord {
    /// Original record bytes (leader through 0x1D), retained for the raw
    /// view. Phase 2 decides: owned copy vs. offsets into the file buffer.
    pub raw: Vec<u8>,
    pub leader: Leader,
    pub fields: Vec<Field>,
}

/// The 24-byte leader, decoded into the positions MARC Lister uses.
///
/// Byte positions that are not named (8, 17–19) stay accessible via
/// [`Leader::raw`].
#[derive(Debug, Clone)]
pub struct Leader {
    /// Bytes 0–4: declared record length.
    pub record_length: usize,
    /// Byte 5: record status.
    pub record_status: u8,
    /// Byte 6: type of record.
    pub record_type: u8,
    /// Byte 7: bibliographic level.
    pub bibliographic_level: u8,
    /// Byte 9: character coding scheme (`b'a'` = UTF-8, `b' '` = MARC-8).
    pub character_coding: u8,
    /// Bytes 12–16: base address of data.
    pub base_address: usize,
    /// Bytes 20–23: entry map (MARC21: `4500`, i.e. 12-byte entries).
    pub entry_map: [u8; 4],
    /// The raw 24 leader bytes.
    pub raw: [u8; 24],
}

impl Leader {
    /// Directory entry length in bytes: tag length plus the lengths encoded
    /// in entry-map positions 0 and 1 (MARC21: 3 + 4 + 5 = 12).
    pub fn entry_length(&self) -> usize {
        3 + (self.entry_map[0] - b'0') as usize + (self.entry_map[1] - b'0') as usize
    }
}

/// All records in one `.mrc` file (concatenated ISO2709 records).
#[derive(Debug, Clone)]
pub struct MarcFile {
    pub records: Vec<MarcRecord>,
    /// Warnings that did not prevent parsing (per record, by index).
    pub warnings: Vec<ParseWarning>,
}

/// Error for input that cannot be interpreted as ISO2709 at all.
#[derive(Debug, Clone)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    /// Byte offset where the problem was detected.
    pub offset: usize,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    /// Fewer bytes than a leader + terminator.
    Truncated,
    /// Leader is not 24 ASCII digits/padded digits where digits are required.
    MalformedLeader,
    /// Declared length disagrees with the record's own terminators and the
    /// disagreement is not safely recoverable.
    BadRecordLength { declared: usize, actual: usize },
    /// Directory entry points outside the record or does not end at a
    /// field terminator, with no consistent recovery.
    BadDirectory,
}

/// A recoverable inconsistency: the record parsed, but the data was not
/// clean. The viewer surfaces these (e.g. "leader length off by 2").
#[derive(Debug, Clone)]
pub struct ParseWarning {
    pub record_index: usize,
    pub kind: String, // structured in Phase 2
    pub detail: String,
}

impl MarcRecord {
    /// Parse a single record starting at `bytes[0]`.
    pub fn parse(bytes: &[u8]) -> Result<MarcRecord, ParseError> {
        todo!("Phase 2")
    }
}

impl MarcFile {
    /// Parse every record in the file.
    pub fn parse(bytes: &[u8]) -> Result<MarcFile, ParseError> {
        todo!("Phase 2 — see the lazy-index alternative in the module docs")
    }
}
