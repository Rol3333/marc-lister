//! Platform-independent MARC21 / ISO2709 parsing (implemented in Phase 2).
//!
//! Rules (docs/architecture.md §3):
//!
//! * `std` only — no Win32, no WebView2, no Double Commander types. CI
//!   fails the build if this module imports either.
//! * **Lenient by default** (docs/architecture.md D3): real library exports
//!   contain records whose leader lengths and directory offsets are off by a
//!   few bytes. When the record's own terminators give unambiguous evidence,
//!   the parser recovers and reports a [`ParseWarning`] instead of failing.
//!   Hard errors ([`ParseError`]) are for input that cannot be interpreted
//!   as ISO2709 at all.
//! * Original record bytes are **retained** ([`MarcRecord::raw`]) so the raw
//!   view never has to reconstruct a record.
//!
//! ## API (as implemented)
//!
//! Lazy — the recommended path for the viewer (two-pass design, D2):
//!
//! ```
//! # use marc_lister_wlx::marc::RecordIndex;
//! # let bytes: Vec<u8> = Vec::new();
//! let index = RecordIndex::build(&bytes);   // pass 1: leader-length walk, no field parsing
//! index.recognized();                       // false: empty file or not a MARC file
//! index.len();                              // how many records
//! let record = index.parse_at(&bytes, 0);   // pass 2: one record on demand, Result
//! ```
//!
//! Eager — for tests and small files:
//!
//! ```
//! # use marc_lister_wlx::marc::MarcFile;
//! # let bytes: Vec<u8> = Vec::new();
//! let file = MarcFile::parse(&bytes);       // records + failures (per-record isolation)
//! ```
//!
//! Single record:
//!
//! ```
//! # use marc_lister_wlx::marc::MarcRecord;
//! # let bytes: Vec<u8> = Vec::new();
//! let record = MarcRecord::parse(&bytes);   // extent from the leader or the first 0x1D
//! ```
//!
//! [`MarcRecord::to_bytes`] re-serializes from parsed values; for records
//! parsed without warnings it reproduces the source bytes exactly (the
//! round-trip property tested in `tests/parser.rs`).
//!
//! Warnings live where they occur: per-record repairs on
//! [`MarcRecord::warnings`], walk-level repairs (broken record lengths,
//! skipped separators) on [`RecordIndex::warnings`]. Walk errors that stop
//! the index are on [`RecordIndex::errors`] — records indexed before the
//! error stay usable.

pub mod directory;
pub mod encoding;
pub mod fields;
pub mod marc8;
pub mod record;

mod marc8_table;

pub use directory::{Directory, DirectoryEntry};
pub use encoding::Encoding;
pub use fields::{ControlField, DataField, Field, Subfield};
pub use record::{
    Leader, MarcFile, MarcRecord, ParseError, ParseErrorKind, ParseWarning, ParseWarningKind,
    RecordIndex, FIELD_TERMINATOR, LEADER_LEN, RECORD_TERMINATOR, SUBFIELD_DELIMITER,
};
