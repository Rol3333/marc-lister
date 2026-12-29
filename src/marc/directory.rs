//! ISO2709 directory parsing — planned API (implemented in Phase 2).
//!
//! The directory sits between the leader and the first field, one entry per
//! field, terminated by 0x1E. Entry layout is taken from the leader's entry
//! map (bytes 20–23), **not** hardcoded to 12 bytes — MARC Lister must
//! compute it via [`crate::marc::record::Leader::entry_length`].

/// One directory entry: tag, field length and start offset (relative to the
/// base address of data).
#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    /// 3 ASCII digits, e.g. `245`.
    pub tag: String,
    /// Field length in bytes, including the field terminator.
    pub length: usize,
    /// Start offset relative to the base address.
    pub start: usize,
}

/// The parsed directory of one record.
#[derive(Debug, Clone)]
pub struct Directory {
    pub entries: Vec<DirectoryEntry>,
}

impl Directory {
    /// Parse the directory starting at `leader_len` (24) and ending at the
    /// 0x1E terminator. Returns the directory and the base address of data
    /// (byte after the terminator).
    pub fn parse(_bytes: &[u8], _entry_length: usize) -> Result<(Directory, usize), crate::marc::record::ParseError> {
        todo!("Phase 2")
    }
}
