//! Platform-independent MARC21 / ISO2709 parsing (Phase 2).
//!
//! Rules (docs/architecture.md §3):
//!
//! * `std` only — no Win32, no WebView2, no Double Commander types. CI
//!   fails the build if this module imports either.
//! * **Lenient by default**: real library exports contain records whose
//!   leader lengths and directory offsets are off by a few bytes. When the
//!   record's own bytes give unambiguous evidence (e.g. the position of
//!   the 0x1D record terminator), recover and report a
//!   [`ParseWarning`](record::ParseWarning) instead of failing. Hard errors
//!   are for input that cannot be interpreted as ISO2709 at all.
//! * Original record bytes are **retained** so the raw view never has to
//!   reconstruct a record from parsed values.
//!
//! The exact public API is finalised in Phase 2; the items re-exported
//! below are the planned shape, not a commitment.

pub mod directory;
pub mod encoding;
pub mod fields;
pub mod record;

pub use directory::{Directory, DirectoryEntry};
pub use encoding::Encoding;
pub use fields::{ControlField, DataField, Field, Subfield};
pub use record::{Leader, MarcFile, MarcRecord, ParseError, ParseWarning};
