//! Character-encoding declaration of a record (leader byte 9).

/// Character coding scheme declared by the record.
///
/// MARC-8 → Unicode conversion is **Phase 5**; until then the renderer
/// displays a "characters may be wrong" notice for [`Encoding::Marc8`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// Leader/09 = `a`. The record payload is UTF-8.
    Utf8,
    /// Leader/09 = blank (or `b`, a discontinued ANSEL marker). The payload
    /// is MARC-8 / ANSEL; not yet converted before Phase 5.
    Marc8,
    /// Anything else (non-standard leaders exist in the wild).
    Unknown(u8),
}

impl Encoding {
    /// Decode leader byte 9.
    pub fn from_leader_byte(byte: u8) -> Encoding {
        match byte {
            b'a' => Encoding::Utf8,
            b' ' | b'b' => Encoding::Marc8,
            other => Encoding::Unknown(other),
        }
    }

    pub fn is_utf8(self) -> bool {
        self == Encoding::Utf8
    }
}

#[cfg(test)]
mod tests {
    use super::Encoding;

    #[test]
    fn leader_byte_decoding() {
        assert_eq!(Encoding::from_leader_byte(b'a'), Encoding::Utf8);
        assert_eq!(Encoding::from_leader_byte(b' '), Encoding::Marc8);
        assert_eq!(Encoding::from_leader_byte(b'b'), Encoding::Marc8);
        assert_eq!(Encoding::from_leader_byte(b'z'), Encoding::Unknown(b'z'));
    }
}
