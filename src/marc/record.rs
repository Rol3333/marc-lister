//! ISO2709 records: the leader, single-record parsing, the lazy file index
//! and the eager whole-file parse.
//!
//! ## Leniency (docs/architecture.md D3)
//!
//! Real library exports contain records whose leader lengths and directory
//! offsets are off by a few bytes. The parser repairs what the record's own
//! terminators make unambiguous, and reports a
//! [`ParseWarning`] for every repair; it fails with a [`ParseError`] only
//! for input that cannot be interpreted as ISO2709 at all.
//!
//! * Declared record length wrong, but the 0x1D terminator is findable →
//!   repaired extent + warning.
//! * Base address wrong → the 0x1E that ends the directory is found by
//!   scanning → warning.
//! * Directory offsets drifted or entries unreadable → the data area is
//!   self-delimiting, so field spans are recovered by scanning → warning.
//! * CR/LF around values and between records → stripped/skipped + warning.
//! * Leader not numeric, no field terminators, no record terminator → hard
//!   error.

use crate::marc::directory::{self, Directory};
use crate::marc::encoding::Encoding;
use crate::marc::fields::{ExtractionNotes, Field, extract_field};

/// Ends each field (and the directory).
pub const FIELD_TERMINATOR: u8 = 0x1E;
/// Ends each record.
pub const RECORD_TERMINATOR: u8 = 0x1D;
/// Introduces each subfield code.
pub const SUBFIELD_DELIMITER: u8 = 0x1F;
/// The leader's length in bytes.
pub const LEADER_LEN: usize = 24;
/// Leader + empty directory + record terminator: the smallest record.
const MIN_RECORD_LEN: usize = 26;

// ---------------------------------------------------------------------------
// Errors and warnings
// ---------------------------------------------------------------------------

/// Error for input that cannot be interpreted as ISO2709 at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    /// Byte offset where the problem was detected (relative to the input
    /// that was parsed).
    pub offset: usize,
    pub detail: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at byte {}: {}", self.kind, self.offset, self.detail)
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    /// Fewer bytes than a record needs.
    Truncated,
    /// The leader is not 24 numeric/padded digits where digits are required.
    MalformedLeader,
    /// The declared record length disagrees with the record's own
    /// terminators, and the disagreement is not safely recoverable.
    BadRecordLength { declared: usize, actual: usize },
    /// The directory cannot be read and the data area cannot make up for it.
    BadDirectory,
}

impl std::fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseErrorKind::Truncated => write!(f, "truncated record"),
            ParseErrorKind::MalformedLeader => write!(f, "malformed leader"),
            ParseErrorKind::BadRecordLength { declared, actual } => {
                write!(
                    f,
                    "record length {declared} disagrees with the record ({actual} bytes)"
                )
            }
            ParseErrorKind::BadDirectory => write!(f, "unusable directory"),
        }
    }
}

/// A recoverable inconsistency: the record parsed, but the data was not
/// clean. The viewer surfaces these; the kind's Display is the
/// human-readable text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseWarning {
    pub kind: ParseWarningKind,
}

impl std::fmt::Display for ParseWarning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.kind.fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseWarningKind {
    /// The leader's record length was wrong; the extent was taken from the
    /// 0x1D terminator instead.
    RecordLengthRepaired { declared: usize, actual: usize },
    /// The leader's base address was wrong; the directory end was found by
    /// scanning for the 0x1E.
    BaseAddressRepaired { declared: usize, actual: usize },
    /// The directory's offsets were unusable; the field spans were recovered
    /// by scanning the data area. `declared` entries were claimed,
    /// `scanned` fields were found.
    DirectoryOffsetsRepaired { declared: usize, scanned: usize },
    /// The directory area was not a whole number of entries; the leftover
    /// bytes were ignored.
    RaggedDirectory { extra_bytes: usize },
    /// The entry map does not describe MARC21's 12-byte entries.
    NonstandardEntryMap { entry_length: usize },
    /// Leader positions 10/11 do not say "2 indicators, 1-char codes";
    /// MARC21 layout is assumed anyway.
    NonstandardIndicatorCounts { indicators: u8, subfield_codes: u8 },
    /// Values had trailing CR/LF stripped.
    CrlfStripped { values: usize },
    /// The leader declares UTF-8 but values were not valid UTF-8; they were
    /// decoded lossily.
    InvalidUtf8 { values: usize },
    /// Bytes between the last field and the record terminator belonged to no
    /// field.
    TrailingBytes { count: usize },
    /// A data field shorter than its two indicators, or with bytes outside
    /// any subfield.
    MalformedField { tag: String },
    /// CR/LF bytes between records were skipped while indexing.
    SeparatorBytesSkipped { count: usize },
    /// MARC-8 characters that could not be converted (EACC / unassigned).
    Marc8Unmapped { count: usize },
}

impl std::fmt::Display for ParseWarningKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseWarningKind::RecordLengthRepaired { declared, actual } => {
                write!(f, "record length {declared} repaired to {actual}")
            }
            ParseWarningKind::BaseAddressRepaired { declared, actual } => {
                write!(f, "base address {declared} repaired to {actual}")
            }
            ParseWarningKind::DirectoryOffsetsRepaired { declared, scanned } => {
                write!(
                    f,
                    "directory offsets repaired by scanning ({declared} entries claimed, {scanned} fields found)"
                )
            }
            ParseWarningKind::RaggedDirectory { extra_bytes } => {
                write!(f, "ragged directory: {extra_bytes} bytes ignored")
            }
            ParseWarningKind::NonstandardEntryMap { entry_length } => {
                write!(
                    f,
                    "nonstandard entry map (entry length {entry_length}, MARC21 is 12)"
                )
            }
            ParseWarningKind::NonstandardIndicatorCounts {
                indicators,
                subfield_codes,
            } => {
                write!(
                    f,
                    "nonstandard indicator/subfield counts ({indicators}/{subfield_codes})"
                )
            }
            ParseWarningKind::CrlfStripped { values } => {
                write!(f, "CR/LF stripped from {values} values")
            }
            ParseWarningKind::InvalidUtf8 { values } => {
                write!(
                    f,
                    "{values} values are not valid UTF-8 although the leader declares UTF-8"
                )
            }
            ParseWarningKind::TrailingBytes { count } => {
                write!(f, "{count} trailing bytes belonged to no field")
            }
            ParseWarningKind::MalformedField { tag } => {
                write!(f, "malformed field {tag}")
            }
            ParseWarningKind::SeparatorBytesSkipped { count } => {
                write!(f, "{count} CR/LF bytes skipped between records")
            }
            ParseWarningKind::Marc8Unmapped { count } => {
                write!(
                    f,
                    "{count} MARC-8 characters could not be converted (shown as \u{FFFD})"
                )
            }
        }
    }
}

fn warning(kind: ParseWarningKind) -> ParseWarning {
    ParseWarning { kind }
}

// ---------------------------------------------------------------------------
// Leader
// ---------------------------------------------------------------------------

/// The 24-byte leader, decoded into the positions MARC Lister uses.
///
/// Byte positions that are not named (8, 17–19) stay accessible via
/// [`Leader::raw`].
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// Bytes 20–23: entry map (MARC21: `4500`).
    pub entry_map: [u8; 4],
    /// The raw 24 leader bytes.
    pub raw: [u8; LEADER_LEN],
}

impl Leader {
    /// Decode and validate the leader. `at` is the record's start offset,
    /// used in error positions.
    pub fn parse(raw: [u8; LEADER_LEN], at: usize) -> Result<Leader, ParseError> {
        let digits = |range: std::ops::Range<usize>, what: &str| -> Result<usize, ParseError> {
            let bytes = &raw[range.clone()];
            if bytes.len() != range.len() || !bytes.iter().all(|b| b.is_ascii_digit()) {
                return Err(ParseError {
                    kind: ParseErrorKind::MalformedLeader,
                    offset: at + range.start,
                    detail: format!(
                        "leader bytes {}..{} ({}) are not numeric",
                        range.start, range.end, what
                    ),
                });
            }
            Ok(std::str::from_utf8(bytes).unwrap().parse().unwrap())
        };
        let record_length = digits(0..5, "record length")?;
        let base_address = digits(12..17, "base address")?;
        if !raw[20..24].iter().all(|b| b.is_ascii_digit()) {
            return Err(ParseError {
                kind: ParseErrorKind::MalformedLeader,
                offset: at + 20,
                detail: "leader bytes 20..24 (entry map) are not numeric".to_string(),
            });
        }
        Ok(Leader {
            record_length,
            record_status: raw[5],
            record_type: raw[6],
            bibliographic_level: raw[7],
            character_coding: raw[9],
            base_address,
            entry_map: [raw[20], raw[21], raw[22], raw[23]],
            raw,
        })
    }

    /// Directory entry length in bytes: tag length plus the lengths encoded
    /// in entry-map positions 0 and 1 (MARC21: 3 + 4 + 5 = 12).
    pub fn entry_length(&self) -> usize {
        3 + (self.entry_map[0] - b'0') as usize + (self.entry_map[1] - b'0') as usize
    }

    /// (length digits, start digits) of a directory entry, from the entry map.
    fn entry_digit_widths(&self) -> (usize, usize) {
        (
            (self.entry_map[0] - b'0') as usize,
            (self.entry_map[1] - b'0') as usize,
        )
    }

    /// The character coding the record declares.
    pub fn encoding(&self) -> Encoding {
        Encoding::from_leader_byte(self.character_coding)
    }
}

// ---------------------------------------------------------------------------
// MarcRecord
// ---------------------------------------------------------------------------

/// A parsed MARC21 record.
#[derive(Debug, Clone)]
pub struct MarcRecord {
    /// Original record bytes (leader through 0x1D), retained for the raw
    /// view and round-tripping.
    pub raw: Vec<u8>,
    pub leader: Leader,
    pub fields: Vec<Field>,
    /// Repairs and inconsistencies that did not prevent parsing.
    pub warnings: Vec<ParseWarning>,
}

impl MarcRecord {
    /// Parse the single record starting at `bytes[0]`. The extent is the
    /// declared record length when it agrees with the 0x1D terminator;
    /// otherwise the first 0x1D after the leader is used (with a warning).
    pub fn parse(bytes: &[u8]) -> Result<MarcRecord, ParseError> {
        if bytes.len() < MIN_RECORD_LEN {
            return Err(ParseError {
                kind: ParseErrorKind::Truncated,
                offset: 0,
                detail: format!(
                    "{} bytes; a record needs at least {MIN_RECORD_LEN}",
                    bytes.len()
                ),
            });
        }
        let mut raw_leader = [0u8; LEADER_LEN];
        raw_leader.copy_from_slice(&bytes[..LEADER_LEN]);
        let leader = Leader::parse(raw_leader, 0)?;
        let declared = leader.record_length;
        let end = if declared >= MIN_RECORD_LEN
            && declared <= bytes.len()
            && bytes[declared - 1] == RECORD_TERMINATOR
        {
            declared
        } else {
            match bytes[LEADER_LEN..]
                .iter()
                .position(|&b| b == RECORD_TERMINATOR)
            {
                Some(k) => {
                    let actual = LEADER_LEN + k + 1;
                    if actual < MIN_RECORD_LEN {
                        return Err(ParseError {
                            kind: ParseErrorKind::BadRecordLength { declared, actual },
                            offset: 0,
                            detail: format!(
                                "the first record terminator makes the record {actual} bytes"
                            ),
                        });
                    }
                    let mut record = parse_span(bytes, 0, actual)?;
                    record.warnings.insert(
                        0,
                        warning(ParseWarningKind::RecordLengthRepaired { declared, actual }),
                    );
                    return Ok(record);
                }
                None => {
                    return Err(ParseError {
                        kind: ParseErrorKind::Truncated,
                        offset: bytes.len(),
                        detail: "no record terminator (0x1D) found".to_string(),
                    });
                }
            }
        };
        parse_span(bytes, 0, end)
    }

    /// The values of one subfield code in one data field, in order: all
    /// `245$a` values as `record.subfield_values("245", 'a')`.
    pub fn subfield_values(&self, tag: &str, code: char) -> Vec<&str> {
        self.fields
            .iter()
            .filter_map(|field| match field {
                Field::Data(f) if f.tag == tag => Some(
                    f.subfields
                        .iter()
                        .filter(|s| s.code == code)
                        .map(|s| s.value.as_str()),
                ),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// Re-serialize the record from its parsed values, as UTF-8. For UTF-8
    /// records parsed without warnings this reproduces the source bytes
    /// exactly (the round-trip property tested in `tests/parser.rs`);
    /// values that were repaired, stripped or lossily decoded are written as
    /// parsed. MARC-8 records deliberately do not round-trip: their values
    /// were converted to Unicode, so the output is the UTF-8 form.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut body = Vec::new();
        let mut directory_bytes = Vec::new();
        for field in &self.fields {
            let start = body.len();
            match field {
                Field::Control(f) => body.extend_from_slice(f.data.as_bytes()),
                Field::Data(f) => {
                    body.push(f.indicator1 as u8);
                    body.push(f.indicator2 as u8);
                    for subfield in &f.subfields {
                        body.push(SUBFIELD_DELIMITER);
                        body.push(subfield.code as u8);
                        body.extend_from_slice(subfield.value.as_bytes());
                    }
                }
            }
            body.push(FIELD_TERMINATOR);
            let length = body.len() - start;
            directory_bytes
                .extend_from_slice(format!("{}{:04}{:05}", field.tag(), length, start).as_bytes());
        }
        let base = LEADER_LEN + directory_bytes.len() + 1;
        let total = base + body.len() + 1;
        let mut leader = self.leader.raw;
        leader[..5].copy_from_slice(format!("{total:05}").as_bytes());
        leader[12..17].copy_from_slice(format!("{base:05}").as_bytes());
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&leader);
        out.extend_from_slice(&directory_bytes);
        out.push(FIELD_TERMINATOR);
        out.extend_from_slice(&body);
        out.push(RECORD_TERMINATOR);
        out
    }
}

/// Parse one record occupying `bytes[start..end]` (end exclusive, at the
/// record terminator). Shared by [`MarcRecord::parse`] and
/// [`RecordIndex::parse_at`]; length-repair warnings are the caller's (the
/// index already knows about them).
fn parse_span(bytes: &[u8], start: usize, end: usize) -> Result<MarcRecord, ParseError> {
    let len = end - start;
    if len < MIN_RECORD_LEN {
        return Err(ParseError {
            kind: ParseErrorKind::Truncated,
            offset: start,
            detail: format!("{len} bytes; a record needs at least {MIN_RECORD_LEN}"),
        });
    }
    let rec = &bytes[start..end];
    let mut raw_leader = [0u8; LEADER_LEN];
    raw_leader.copy_from_slice(&rec[..LEADER_LEN]);
    let leader = Leader::parse(raw_leader, start)?;
    if rec[len - 1] != RECORD_TERMINATOR {
        return Err(ParseError {
            kind: ParseErrorKind::BadRecordLength {
                declared: leader.record_length,
                actual: len,
            },
            offset: start + len - 1,
            detail: "the span does not end at a record terminator (0x1D)".to_string(),
        });
    }

    let mut warnings = Vec::new();
    if leader.entry_length() != 12 {
        warnings.push(warning(ParseWarningKind::NonstandardEntryMap {
            entry_length: leader.entry_length(),
        }));
    }
    if leader.raw[10] != b'2' || leader.raw[11] != b'2' {
        warnings.push(warning(ParseWarningKind::NonstandardIndicatorCounts {
            indicators: leader.raw[10],
            subfield_codes: leader.raw[11],
        }));
    }

    // --- base address: where the directory ends and the data begins ------
    let mut base = leader.base_address;
    let in_range = (LEADER_LEN + 1..len).contains(&base) && rec[base - 1] == FIELD_TERMINATOR;
    if !in_range {
        let declared = base;
        base = match rec[LEADER_LEN..len - 1]
            .iter()
            .position(|&b| b == FIELD_TERMINATOR)
        {
            Some(k) => LEADER_LEN + k + 1,
            None => {
                return Err(directory::bad_directory_error(
                    start + LEADER_LEN,
                    "no field terminator (0x1E) after the leader",
                ));
            }
        };
        warnings.push(warning(ParseWarningKind::BaseAddressRepaired {
            declared,
            actual: base,
        }));
    }

    // --- directory --------------------------------------------------------
    let dir_area_len = base - LEADER_LEN - 1;
    let (len_digits, start_digits) = leader.entry_digit_widths();
    let entry_length = leader.entry_length();
    let usable = dir_area_len - dir_area_len % entry_length;
    if usable != dir_area_len {
        warnings.push(warning(ParseWarningKind::RaggedDirectory {
            extra_bytes: dir_area_len - usable,
        }));
    }
    let directory = Directory::parse(
        &rec[LEADER_LEN..LEADER_LEN + usable],
        len_digits,
        start_digits,
    );
    let data = &rec[base..len - 1]; // excludes the record terminator

    // --- field spans: the directory when it tiles the data, else a scan ---
    let mut tags: Vec<String> = Vec::new();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let directory_clean = directory.as_ref().is_some_and(|d| d.spans_tile_data(data));
    if directory_clean {
        let d = directory.as_ref().unwrap();
        for entry in &d.entries {
            tags.push(entry.tag.clone());
            spans.push((entry.start, entry.length));
        }
    } else {
        let (scanned, junk) = directory::scan_field_spans(data);
        if scanned.is_empty() && !data.is_empty() {
            return Err(directory::bad_directory_error(
                start + base,
                "no field terminator (0x1E) in the data area",
            ));
        }
        if junk > 0 {
            warnings.push(warning(ParseWarningKind::TrailingBytes { count: junk }));
        }
        warnings.push(warning(ParseWarningKind::DirectoryOffsetsRepaired {
            declared: directory.as_ref().map_or(0, |d| d.entries.len()),
            scanned: scanned.len(),
        }));
        for (i, span) in scanned.iter().enumerate() {
            // The directory's tags are used by position when available;
            // spans beyond it (or with no readable directory) get "###",
            // which the renderer shows as an anomalous field.
            let tag = directory
                .as_ref()
                .and_then(|d| d.entries.get(i).map(|e| e.tag.clone()))
                .unwrap_or_else(|| "###".to_string());
            tags.push(tag);
            spans.push(*span);
        }
    }

    // --- fields ------------------------------------------------------------
    let mut notes = ExtractionNotes::default();
    let mut fields = Vec::with_capacity(spans.len());
    for (tag, (s, l)) in tags.into_iter().zip(spans) {
        // A span always ends at the field terminator; the data excludes it.
        fields.push(extract_field(
            &tag,
            &data[s..s + l - 1],
            leader.encoding(),
            &mut notes,
        ));
    }
    if notes.crlf_stripped > 0 {
        warnings.push(warning(ParseWarningKind::CrlfStripped {
            values: notes.crlf_stripped,
        }));
    }
    if notes.invalid_utf8 > 0 && leader.encoding() == Encoding::Utf8 {
        warnings.push(warning(ParseWarningKind::InvalidUtf8 {
            values: notes.invalid_utf8,
        }));
    }
    if notes.marc8_unmapped > 0 {
        warnings.push(warning(ParseWarningKind::Marc8Unmapped {
            count: notes.marc8_unmapped,
        }));
    }
    for tag in notes.short_fields.iter().chain(notes.junk_fields.iter()) {
        warnings.push(warning(ParseWarningKind::MalformedField {
            tag: tag.clone(),
        }));
    }

    Ok(MarcRecord {
        raw: rec.to_vec(),
        leader,
        fields,
        warnings,
    })
}

// ---------------------------------------------------------------------------
// RecordIndex and MarcFile
// ---------------------------------------------------------------------------

/// A lazy index over a multi-record file: pass 1 of the two-pass design
/// (docs/architecture.md D2). Building it walks the declared record lengths
/// (cheap: no field parsing); the records are then parsed on demand with
/// [`RecordIndex::parse_at`].
#[derive(Debug, Clone, Default)]
pub struct RecordIndex {
    /// Each record's (start, end) span, end exclusive at the 0x1D.
    pub spans: Vec<(usize, usize)>,
    /// Walk-level warnings, tagged with the record they belong to (the
    /// record about to start, for separator skips).
    pub warnings: Vec<(usize, ParseWarning)>,
    /// Walk-level errors that stopped the index before more records could be
    /// found, tagged with the would-be record number. Records indexed before
    /// the error remain usable (per-record isolation).
    pub errors: Vec<(usize, ParseError)>,
}

impl RecordIndex {
    /// Walk the file: at each record start, the declared leader length is
    /// used when it lands on a 0x1D; otherwise the extent is recovered by
    /// scanning for the next 0x1D that is followed by another record (or the
    /// end of the file). CR/LF bytes between records are skipped; a trailing
    /// newline after the last record is skipped silently (files saved by
    /// text-mode tooling end that way — it is normal, not a repair).
    pub fn build(bytes: &[u8]) -> RecordIndex {
        let mut index = RecordIndex::default();
        let mut pos = 0usize;
        while pos < bytes.len() {
            // Skip CR/LF between records (common in library exports) and at
            // the end of the file (a trailing newline after the last record
            // is normal and not warned about).
            let record_start = pos;
            while pos < bytes.len() && (bytes[pos] == b'\r' || bytes[pos] == b'\n') {
                pos += 1;
            }
            if pos >= bytes.len() {
                break;
            }
            let skipped = pos - record_start;
            if skipped > 0 {
                index.warnings.push((
                    index.spans.len(),
                    warning(ParseWarningKind::SeparatorBytesSkipped { count: skipped }),
                ));
            }
            let n = index.spans.len();
            if bytes.len() - pos < LEADER_LEN {
                index.errors.push((
                    n,
                    ParseError {
                        kind: ParseErrorKind::Truncated,
                        offset: pos,
                        detail: format!(
                            "{} trailing bytes; a leader needs {LEADER_LEN}",
                            bytes.len() - pos
                        ),
                    },
                ));
                break;
            }
            let mut raw_leader = [0u8; LEADER_LEN];
            raw_leader.copy_from_slice(&bytes[pos..pos + LEADER_LEN]);
            let leader = match Leader::parse(raw_leader, pos) {
                Ok(leader) => leader,
                Err(e) => {
                    index.errors.push((n, e));
                    break;
                }
            };
            let declared = leader.record_length;
            if declared >= MIN_RECORD_LEN
                && pos + declared <= bytes.len()
                && bytes[pos + declared - 1] == RECORD_TERMINATOR
            {
                index.spans.push((pos, pos + declared));
                pos += declared;
            } else {
                // Recover: find the first 0x1D followed by another record
                // start (after optional CR/LF) or by the end of the file.
                let found = bytes[pos + LEADER_LEN..]
                    .iter()
                    .position(|&b| b == RECORD_TERMINATOR)
                    .filter(|&k| {
                        let terminator = pos + LEADER_LEN + k;
                        let after = terminator + 1;
                        let mut j = after;
                        while j < bytes.len() && (bytes[j] == b'\r' || bytes[j] == b'\n') {
                            j += 1;
                        }
                        j >= bytes.len() || looks_like_leader(bytes, j)
                    });
                match found {
                    Some(k) => {
                        let end = pos + LEADER_LEN + k + 1;
                        index.warnings.push((
                            n,
                            warning(ParseWarningKind::RecordLengthRepaired {
                                declared,
                                actual: end - pos,
                            }),
                        ));
                        index.spans.push((pos, end));
                        pos = end;
                    }
                    None => {
                        index.errors.push((
                            n,
                            ParseError {
                                kind: ParseErrorKind::BadRecordLength {
                                    declared,
                                    actual: bytes.len() - pos,
                                },
                                offset: pos,
                                detail: "no recoverable record terminator".to_string(),
                            },
                        ));
                        break;
                    }
                }
            }
        }
        index
    }

    /// How many records were indexed.
    pub fn len(&self) -> usize {
        self.spans.len()
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// Whether the file looked like MARC at all: at least one record was
    /// indexed. False for empty files and files whose first bytes are not a
    /// leader (e.g. mIRC scripts).
    pub fn recognized(&self) -> bool {
        !self.spans.is_empty()
    }

    /// Parse record `index` on demand. The extent comes from the walk, so
    /// length repairs are already recorded in [`RecordIndex::warnings`].
    pub fn parse_at(&self, bytes: &[u8], index: usize) -> Result<MarcRecord, ParseError> {
        let Some(&(start, end)) = self.spans.get(index) else {
            return Err(ParseError {
                kind: ParseErrorKind::Truncated,
                offset: bytes.len(),
                detail: format!(
                    "record {index} is not in the index ({} records)",
                    self.spans.len()
                ),
            });
        };
        parse_span(bytes, start, end)
    }
}

/// Whether `at` could be the start of another record's leader: five length
/// digits and five base-address digits.
fn looks_like_leader(bytes: &[u8], at: usize) -> bool {
    at + LEADER_LEN <= bytes.len()
        && bytes[at..at + 5].iter().all(|b| b.is_ascii_digit())
        && bytes[at + 12..at + 17].iter().all(|b| b.is_ascii_digit())
}

/// All records in one `.mrc` file, parsed eagerly. Convenient for tests and
/// small files; the viewer uses [`RecordIndex`] + `parse_at` so that a
/// 100 MB export is indexed without parsing every record (D2).
///
/// Per-record isolation: records that fail to parse at all are collected in
/// `failures` while the others are returned; walk-level errors (which stop
/// the index) are in [`MarcFile::index`]. Only input that never looked like
/// MARC yields no records at all — check [`RecordIndex::recognized`] via
/// `file.index.recognized()`.
#[derive(Debug, Clone)]
pub struct MarcFile {
    /// The index the records were parsed through (spans, walk warnings,
    /// walk errors).
    pub index: RecordIndex,
    pub records: Vec<MarcRecord>,
    /// (record number, error) for records that could not be parsed.
    pub failures: Vec<(usize, ParseError)>,
}

impl MarcFile {
    /// Index and parse every record in the file.
    pub fn parse(bytes: &[u8]) -> MarcFile {
        let index = RecordIndex::build(bytes);
        let mut records = Vec::with_capacity(index.spans.len());
        let mut failures = Vec::new();
        for i in 0..index.spans.len() {
            match index.parse_at(bytes, i) {
                Ok(record) => records.push(record),
                Err(e) => failures.push((i, e)),
            }
        }
        MarcFile {
            index,
            records,
            failures,
        }
    }

    /// How many records the file contains (including ones that failed to
    /// parse).
    pub fn record_count(&self) -> usize {
        self.index.spans.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marc::fields::{ControlField, Subfield};

    /// A test-record builder: the same layout as tests/fixtures/make_fixtures.py.
    /// Values are raw bytes so tests can inject invalid UTF-8.
    enum B {
        Ctl(&'static str, &'static [u8]),
        D(&'static str, char, char, Vec<(char, &'static [u8])>),
    }

    /// &str values as raw bytes (valid UTF-8 by construction).
    fn s(value: &'static str) -> &'static [u8] {
        value.as_bytes()
    }

    fn build_record(fields: &[B], encoding: u8) -> Vec<u8> {
        let mut directory = Vec::new();
        let mut data = Vec::new();
        for field in fields {
            let field_bytes = match field {
                B::Ctl(_, value) => {
                    let mut b = value.to_vec();
                    b.push(FIELD_TERMINATOR);
                    b
                }
                B::D(_, i1, i2, subs) => {
                    let mut b = vec![*i1 as u8, *i2 as u8];
                    for (code, value) in subs {
                        b.push(SUBFIELD_DELIMITER);
                        b.push(*code as u8);
                        b.extend_from_slice(value);
                    }
                    b.push(FIELD_TERMINATOR);
                    b
                }
            };
            let tag = match field {
                B::Ctl(tag, _) => tag,
                B::D(tag, ..) => tag,
            };
            directory.extend_from_slice(
                format!("{}{:04}{:05}", tag, field_bytes.len(), data.len()).as_bytes(),
            );
            data.extend_from_slice(&field_bytes);
        }
        let base = LEADER_LEN + directory.len() + 1;
        let total = base + data.len() + 1;
        let leader = format!("{total:05}nam {}22{base:05}   4500", encoding as char);
        assert_eq!(leader.len(), LEADER_LEN);
        let mut out = leader.into_bytes();
        out.extend(directory);
        out.push(FIELD_TERMINATOR);
        out.extend(data);
        out.push(RECORD_TERMINATOR);
        out
    }

    fn sample() -> Vec<u8> {
        build_record(
            &[
                B::Ctl("001", s("12345")),
                B::Ctl("008", s("261229s2026    ne      000 0 eng d")),
                B::D(
                    "245",
                    '1',
                    '0',
                    vec![('a', s("A synthetic fixture :")), ('c', s("by Jane Doe."))],
                ),
                B::D("650", ' ', '0', vec![('a', s("Machine-readable records."))]),
            ],
            b'a',
        )
    }

    #[test]
    fn test_clean_record_parses_without_warnings() {
        let bytes = sample();
        let record = MarcRecord::parse(&bytes).unwrap();
        assert!(record.warnings.is_empty(), "{:?}", record.warnings);
        assert_eq!(record.leader.record_length, bytes.len());
        assert_eq!(record.leader.base_address, LEADER_LEN + 4 * 12 + 1);
        assert_eq!(record.leader.encoding(), Encoding::Utf8);
        assert_eq!(record.fields.len(), 4);
        assert_eq!(
            record.fields[0],
            Field::Control(ControlField {
                tag: "001".into(),
                data: "12345".into()
            })
        );
        match &record.fields[2] {
            Field::Data(f) => {
                assert_eq!((f.indicator1, f.indicator2), ('1', '0'));
                assert_eq!(
                    f.subfields,
                    vec![
                        Subfield {
                            code: 'a',
                            value: "A synthetic fixture :".into()
                        },
                        Subfield {
                            code: 'c',
                            value: "by Jane Doe.".into()
                        },
                    ]
                );
            }
            other => panic!("expected a data field, got {other:?}"),
        }
        assert_eq!(
            record.subfield_values("245", 'a'),
            vec!["A synthetic fixture :"]
        );
        // The raw bytes are retained.
        assert_eq!(record.raw, bytes);
    }

    #[test]
    fn test_round_trip_reproduces_clean_bytes() {
        // Non-ASCII (valid UTF-8) must round-trip too.
        let bytes = build_record(
            &[
                B::Ctl("001", s("1")),
                B::D("245", '1', '0', vec![('a', s("Kierkegård, Søren :"))]),
            ],
            b'a',
        );
        let record = MarcRecord::parse(&bytes).unwrap();
        assert!(record.warnings.is_empty());
        assert_eq!(record.to_bytes(), bytes);
        // And the fixture-sized sample.
        let record = MarcRecord::parse(&sample()).unwrap();
        assert_eq!(record.to_bytes(), sample());
    }

    #[test]
    fn test_wrong_declared_length_is_repaired() {
        let mut bytes = sample();
        let actual = bytes.len();
        // Off by one: the declared length no longer lands on the 0x1D.
        bytes[..5].copy_from_slice(format!("{:05}", actual + 1).as_bytes());
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(record.fields.len(), 4, "the fields still parse");
        assert_eq!(
            record.warnings[0].kind,
            ParseWarningKind::RecordLengthRepaired {
                declared: actual + 1,
                actual
            }
        );
        assert_eq!(record.raw.len(), actual);

        // Declared length far too small: same repair via the first 0x1D.
        let mut bytes = sample();
        bytes[..5].copy_from_slice(b"00030");
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(record.fields.len(), 4);
        assert!(matches!(
            record.warnings[0].kind,
            ParseWarningKind::RecordLengthRepaired { .. }
        ));
    }

    #[test]
    fn test_truncated_records_error() {
        let bytes = sample();
        for cut in 0..bytes.len() {
            let result = MarcRecord::parse(&bytes[..cut]);
            if cut >= MIN_RECORD_LEN {
                // Enough bytes for a leader, but the record is incomplete:
                // an error (which kind depends on where it was cut).
                assert!(result.is_err(), "cut at {cut} must not parse cleanly");
            } else {
                assert!(matches!(
                    result.unwrap_err().kind,
                    ParseErrorKind::Truncated
                ));
            }
        }
        // The complete record parses.
        assert!(MarcRecord::parse(&bytes).is_ok());
    }

    #[test]
    fn test_malformed_leader_errors() {
        let mut bytes = sample();
        bytes[0] = b'x';
        assert!(matches!(
            MarcRecord::parse(&bytes).unwrap_err().kind,
            ParseErrorKind::MalformedLeader
        ));
        let mut bytes = sample();
        bytes[14] = b' ';
        assert!(matches!(
            MarcRecord::parse(&bytes).unwrap_err().kind,
            ParseErrorKind::MalformedLeader
        ));
    }

    #[test]
    fn test_wrong_base_address_is_repaired() {
        let mut bytes = sample();
        let declared =
            usize::from_str_radix(std::str::from_utf8(&bytes[12..17]).unwrap(), 10).unwrap();
        // Shift the base by one: the byte before the claimed directory end
        // is no longer the 0x1E.
        bytes[12..17].copy_from_slice(format!("{:05}", declared + 1).as_bytes());
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(record.fields.len(), 4, "the fields still parse");
        assert_eq!(
            record.warnings[0].kind,
            ParseWarningKind::BaseAddressRepaired {
                declared: declared + 1,
                actual: declared
            }
        );
    }

    #[test]
    fn test_drifted_directory_offsets_are_repaired_by_scanning() {
        let mut bytes = sample();
        // Add 1 to every entry's start offset: no span ends at a 0x1E any
        // more, but the data area is intact. sample() has 4 fields.
        for i in 0..4 {
            let at = LEADER_LEN + i * 12 + 7;
            let start = usize::from_str_radix(std::str::from_utf8(&bytes[at..at + 5]).unwrap(), 10)
                .unwrap();
            bytes[at..at + 5].copy_from_slice(format!("{:05}", start + 1).as_bytes());
        }
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(record.fields.len(), 4, "the fields still parse");
        assert_eq!(
            record.subfield_values("245", 'a'),
            vec!["A synthetic fixture :"]
        );
        assert!(matches!(
            record.warnings[0].kind,
            ParseWarningKind::DirectoryOffsetsRepaired { .. }
        ));
    }

    #[test]
    fn test_crlf_pollution_is_stripped_with_a_warning() {
        let bytes = build_record(
            &[
                B::Ctl("001", b"12345\r\n"),
                B::D("245", '1', '0', vec![('a', b"Title\r\n")]),
            ],
            b'a',
        );
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(record.subfield_values("245", 'a'), vec!["Title"]);
        assert_eq!(
            record.fields[0],
            Field::Control(ControlField {
                tag: "001".into(),
                data: "12345".into()
            })
        );
        assert_eq!(
            record.warnings[0].kind,
            ParseWarningKind::CrlfStripped { values: 2 }
        );
    }

    #[test]
    fn test_marc8_values_are_converted() {
        // MARC-8: the combining acute (0xE2) precedes its base 'e'.
        let bytes = build_record(
            &[B::D("245", '1', '0', vec![('a', b"Caf\xE2e au lait")])],
            b' ',
        );
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(record.leader.encoding(), Encoding::Marc8);
        assert!(record.warnings.is_empty(), "{:?}", record.warnings);
        assert_eq!(
            record.subfield_values("245", 'a'),
            vec!["Cafe\u{301} au lait"]
        );
        // Standalone ANSEL graphics: 0xB1 is ł, 0xF2 is the combining dot
        // below (which precedes its base in MARC-8).
        let bytes = build_record(&[B::D("245", '1', '0', vec![('a', b"\xB1\xF2d")])], b' ');
        let record = MarcRecord::parse(&bytes).unwrap();
        assert!(record.warnings.is_empty(), "{:?}", record.warnings);
        assert_eq!(record.subfield_values("245", 'a'), vec!["\u{142}d\u{323}"]);
    }

    #[test]
    fn test_marc8_unmapped_bytes_warn() {
        // 0xA0 is not assigned in ANSEL: one unmapped character, warned.
        let bytes = build_record(&[B::D("245", '1', '0', vec![('a', b"caf\xA0e")])], b' ');
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(
            record.warnings[0].kind,
            ParseWarningKind::Marc8Unmapped { count: 1 }
        );
        assert_eq!(record.subfield_values("245", 'a'), vec!["caf\u{FFFD}e"]);
    }

    #[test]
    fn test_utf8_declaration_mismatch_still_warns() {
        // The same bytes with a UTF-8 leader: invalid UTF-8, warned.
        let bytes = build_record(
            &[B::D("245", '1', '0', vec![('a', b"Caf\xe9-titel")])],
            b'a',
        );
        let record = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(
            record.warnings[0].kind,
            ParseWarningKind::InvalidUtf8 { values: 1 }
        );
    }

    #[test]
    fn test_index_walks_multiple_records() {
        let a = sample();
        let b = build_record(&[B::Ctl("001", s("2"))], b'a');
        let c = build_record(&[B::D("245", '0', '0', vec![('a', s("Minimal."))])], b'a');
        let mut file_bytes = Vec::new();
        file_bytes.extend_from_slice(&a);
        file_bytes.extend_from_slice(b"\r\n"); // separators between records
        file_bytes.extend_from_slice(&b);
        file_bytes.extend_from_slice(&c);

        let index = RecordIndex::build(&file_bytes);
        assert!(index.errors.is_empty(), "{:?}", index.errors);
        assert_eq!(index.spans.len(), 3);
        assert_eq!(index.spans[0], (0, a.len()));
        assert_eq!(index.spans[1], (a.len() + 2, a.len() + 2 + b.len()));
        assert_eq!(
            index.spans[2],
            (file_bytes.len() - c.len(), file_bytes.len())
        );
        assert_eq!(index.warnings.len(), 1);
        assert_eq!(
            index.warnings[0].1.kind,
            ParseWarningKind::SeparatorBytesSkipped { count: 2 }
        );
        for i in 0..3 {
            assert!(index.parse_at(&file_bytes, i).is_ok());
        }
        // Eager parse agrees.
        let file = MarcFile::parse(&file_bytes);
        assert_eq!(file.record_count(), 3);
        assert_eq!(file.records.len(), 3);
        assert!(file.failures.is_empty());
    }

    #[test]
    fn test_trailing_newline_at_eof_is_silent() {
        // A newline after the last record terminator is normal (files saved
        // by text-mode tooling); it is not "bytes between records" and must
        // not produce a warning about a record that does not exist.
        let mut bytes = sample();
        bytes.extend_from_slice(b"\r\n");
        let index = RecordIndex::build(&bytes);
        assert_eq!(index.spans.len(), 1);
        assert!(index.warnings.is_empty(), "{:?}", index.warnings);
        assert!(index.errors.is_empty());
        assert!(index.parse_at(&bytes, 0).is_ok());
        // Leading blank lines are still separators about which a warning
        // belongs (a record follows them).
        let mut bytes = sample();
        bytes.splice(0..0, b"\r\n".iter().copied());
        let index = RecordIndex::build(&bytes);
        assert_eq!(index.spans.len(), 1);
        assert_eq!(index.warnings.len(), 1);
    }

    #[test]
    fn test_index_repairs_a_broken_middle_record_length() {
        let a = sample();
        let mut b = build_record(&[B::Ctl("001", s("2"))], b'a');
        let c = build_record(&[B::Ctl("001", s("3"))], b'a');
        // Break b's declared length: it no longer lands on its own 0x1D.
        let actual = b.len();
        b[..5].copy_from_slice(format!("{:05}", actual + 3).as_bytes());
        let mut file_bytes = Vec::new();
        file_bytes.extend_from_slice(&a);
        file_bytes.extend_from_slice(&b);
        file_bytes.extend_from_slice(&c);

        let index = RecordIndex::build(&file_bytes);
        assert!(index.errors.is_empty(), "{:?}", index.errors);
        assert_eq!(index.spans.len(), 3, "all three records are found");
        assert_eq!(index.spans[0], (0, a.len()));
        assert_eq!(index.spans[1], (a.len(), a.len() + actual));
        assert!(matches!(
            index.warnings[0].1.kind,
            ParseWarningKind::RecordLengthRepaired { declared, .. } if declared == actual + 3
        ));
        assert_eq!(index.parse_at(&file_bytes, 1).unwrap().fields.len(), 1);
    }

    #[test]
    fn test_index_stops_at_garbage_but_keeps_earlier_records() {
        let a = sample();
        let mut file_bytes = a.clone();
        file_bytes.extend_from_slice(b"garbage that is not a record at all...");
        let index = RecordIndex::build(&file_bytes);
        assert_eq!(index.spans.len(), 1, "the first record survives");
        assert!(index.parse_at(&file_bytes, 0).is_ok());
        assert!(index.recognized(), "one record was indexed");
        assert_eq!(
            index.errors.len(),
            1,
            "the garbage is reported: {:?}",
            index.errors
        );
    }

    #[test]
    fn test_non_marc_files_are_not_recognized() {
        let index = RecordIndex::build(b"; mIRC script, not a MARC record");
        assert!(!index.recognized());
        assert_eq!(index.errors.len(), 1);
        assert!(matches!(
            index.errors[0].1.kind,
            ParseErrorKind::MalformedLeader
        ));
        // Empty file: no records, no errors.
        let index = RecordIndex::build(b"");
        assert!(!index.recognized() && index.errors.is_empty());
        // Trailing junk after the last record: records kept, error noted.
        let mut file_bytes = sample();
        file_bytes.extend_from_slice(b"xyz");
        let index = RecordIndex::build(&file_bytes);
        assert_eq!(index.spans.len(), 1);
        assert_eq!(index.errors.len(), 1);
    }

    /// A deterministic LCG so the fuzz test needs no dependency and is
    /// reproducible.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }
    }

    #[test]
    fn test_random_corruption_never_panics() {
        let mut file_bytes = sample();
        file_bytes.extend_from_slice(&build_record(&[B::Ctl("001", s("2"))], b'a'));
        let mut rng = Lcg(0x4D415243); // "MARC"
        for _ in 0..500 {
            let mut copy = file_bytes.clone();
            let mutations = 1 + (rng.next() % 3);
            for _ in 0..mutations {
                if copy.is_empty() {
                    break; // a truncation emptied it; nothing left to mutate
                }
                match rng.next() % 3 {
                    0 => {
                        // Flip a random byte.
                        let at = (rng.next() as usize) % copy.len();
                        copy[at] = (rng.next() % 256) as u8;
                    }
                    1 => {
                        // Truncate.
                        let at = (rng.next() as usize) % copy.len();
                        copy.truncate(at);
                    }
                    _ => {
                        // Overwrite a slice with junk.
                        let at = (rng.next() as usize) % copy.len();
                        let len = ((rng.next() as usize) % 8).min(copy.len() - at);
                        for byte in &mut copy[at..at + len] {
                            *byte = (rng.next() % 256) as u8;
                        }
                    }
                }
            }
            let index = RecordIndex::build(&copy);
            for i in 0..index.spans.len() {
                let _ = index.parse_at(&copy, i);
            }
            let _ = MarcFile::parse(&copy);
            if copy.len() > 24 {
                let _ = MarcRecord::parse(&copy);
            }
        }
    }
}
