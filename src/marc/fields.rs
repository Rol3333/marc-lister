//! Field and subfield model (types only; populated by Phase 2 parsing).
//!
//! ## Encoding note (Phase 2 API decision)
//!
//! `String` values assume the record payload decodes as UTF-8. For MARC-8
//! records (leader/09 = blank) that is not true. Phase 2 must decide how
//! MARC-8 payloads are represented until full MARC-8 support lands in
//! Phase 5 — the leading options:
//!
//! 1. lossy UTF-8 decode at parse time plus a `ParseWarning`
//!    (simplest; the Phase 3 renderer shows a "characters may be wrong"
//!    notice when [`crate::marc::Encoding::Marc8`] is reported);
//! 2. keep raw bytes in the field values and decode lazily.
//!
//! The roadmap recommends option 1 for Phase 2–4 and revisits it in Phase 5.

/// A MARC field: control field (tag 00X) or data field.
#[derive(Debug, Clone)]
pub enum Field {
    Control(ControlField),
    Data(DataField),
}

impl Field {
    pub fn tag(&self) -> &str {
        match self {
            Field::Control(f) => &f.tag,
            Field::Data(f) => &f.tag,
        }
    }
}

/// Control field (tags 001–009): plain data, no indicators or subfields.
#[derive(Debug, Clone)]
pub struct ControlField {
    pub tag: String,
    pub data: String,
}

/// Data field: two indicators plus subfields.
#[derive(Debug, Clone)]
pub struct DataField {
    pub tag: String,
    /// Indicator 1; `' '` when blank. Rendered separately from subfields.
    pub indicator1: char,
    pub indicator2: char,
    pub subfields: Vec<Subfield>,
}

/// One subfield: 0x1F delimiter, one code, then the value.
#[derive(Debug, Clone)]
pub struct Subfield {
    pub code: char,
    pub value: String,
}
