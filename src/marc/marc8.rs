//! MARC-8 → Unicode conversion (Phase 5).
//!
//! Implements the MARC-8 character set as documented by the Library of
//! Congress (MARC 21 Specifications, Character Sets): a G0/G1 state machine
//! over ISO 2022-style escape sequences, where the default G0 is Basic
//! Latin and the default G1 is Extended Latin (ANSEL). Combining marks
//! (ANSEL 0xE0–0xFB, 0xFE) precede their base character in MARC-8; the
//! decoder emits base-then-mark, which is Unicode canonical order. The
//! output is therefore decomposed (NFD-style) rather than precomposed —
//! there is no normalisation crate, by design (the parser is std-only).
//!
//! Scope, honestly: all **single-byte** scripts convert (Basic/Extended
//! Latin, Hebrew, Arabic incl. Extended, Cyrillic incl. Extended, Greek,
//! subscripts, superscripts, Greek symbols). The **EACC set (0x31, East
//! Asian)** does not: its thousands of multibyte entries are not carried,
//! and EACC-designated content is shown as replacement characters with a
//! visible notice (`unmapped` count > 0 → a parser warning). MARC-8 records
//! with CJK content are increasingly rare (libraries moved to UTF-8), and
//! the raw view always shows the original bytes.
//!
//! Bytes MARC Lister cannot map at all also become U+FFFD and are counted,
//! so the record page can say so — never silent mojibake (architecture D4).
//!
//! The mapping table is generated from the LC code tables;
//! see `marc8_table.rs` and `scripts/gen_marc8_table.py`.

use crate::marc::marc8_table::{Mapping, charset};

/// Basic Latin (ASCII): the default G0.
const BASIC_LATIN: u8 = 0x42;
/// Extended Latin (ANSEL): the default G1.
const ANSEL: u8 = 0x45;
/// EACC (Chinese/Japanese/Korean): known but not mapped.
const EACC: u8 = 0x31;
/// The escape byte that introduces a charset designation.
const ESCAPE: u8 = 0x1B;

/// A designated charset: its id, and whether it is the (unmapped) multibyte
/// EACC set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Designation {
    id: u8,
    multibyte: bool,
}

impl Designation {
    fn single(id: u8) -> Designation {
        Designation {
            id,
            multibyte: false,
        }
    }

    /// The mapping for `byte`, or None when the byte is not in this set.
    fn map(&self, byte: u8) -> Option<&'static Mapping> {
        if self.multibyte {
            return None; // EACC: not carried
        }
        charset(self.id)?.iter().find(|m| m.byte == byte)
    }
}

/// Convert MARC-8 `bytes` to a Unicode string. Returns the text and the
/// number of characters that could not be mapped (shown as U+FFFD).
pub fn marc8_to_unicode(bytes: &[u8]) -> (String, usize) {
    let mut out = String::with_capacity(bytes.len());
    let mut combining: Vec<char> = Vec::new();
    let mut unmapped = 0usize;
    let mut g0 = Designation::single(BASIC_LATIN);
    let mut g1 = Designation::single(ANSEL);
    let mut pos = 0usize;

    while pos < bytes.len() {
        let byte = bytes[pos];

        // --- charset designation ------------------------------------------
        if byte == ESCAPE {
            match designation(bytes, pos) {
                Some((new_g0, new_g1, consumed)) => {
                    if let Some(set) = new_g0 {
                        g0 = set;
                    }
                    if let Some(set) = new_g1 {
                        g1 = set;
                    }
                    pos += consumed;
                    continue;
                }
                None => {
                    // A truncated or malformed escape: one replacement
                    // character per byte, so nothing is silently dropped.
                    out.push('\u{FFFD}');
                    unmapped += 1;
                    pos += 1;
                    continue;
                }
            }
        }

        // --- one character -------------------------------------------------
        // EACC (designated for G0 or G1) changes the whole graphic stream:
        // three bytes per character, none of which MARC Lister can show.
        if g0.multibyte || g1.multibyte {
            let end = (pos + 3).min(bytes.len());
            out.push('\u{FFFD}');
            unmapped += 1;
            pos = end;
            continue;
        }
        // Bytes 0x81-0x9F are C1 controls MARC-8 does not assign; 0xA0+ come
        // from G1; the rest from G0.
        let set = if byte > 0x7F { &g1 } else { &g0 };
        match set.map(byte) {
            Some(mapping) if mapping.combining => combining.push(mapping.ch),
            Some(mapping) => {
                out.push(mapping.ch);
                if !combining.is_empty() {
                    out.extend(combining.drain(..));
                }
            }
            None if (0x81..=0x9F).contains(&byte) => {
                // C1 control: MARC-8 does not assign these; show them as-is
                // (invisible controls, like pymarc does).
                out.push(byte as char);
            }
            None => {
                out.push('\u{FFFD}');
                unmapped += 1;
            }
        }
        pos += 1;
    }

    // Combining marks with no base after them: keep them rather than drop.
    out.extend(combining);
    (out, unmapped)
}

/// Parse the escape sequence at `pos` (bytes[pos] == ESCAPE). Returns the
/// new designations — only the set the sequence designates; the other stays
/// as `None` — and how many bytes the sequence occupies, or None when the
/// sequence is truncated or malformed.
///
/// Supported (per the MARC-8 specification): `ESC ( F` and `ESC ) F`
/// (single-byte G0/G1), `ESC $ ( F` and `ESC $ ) F` (multibyte G0/G1 —
/// only EACC exists, which maps to the lossy path), and `ESC s`, a
/// real-world variant meaning "back to Basic Latin".
fn designation(
    bytes: &[u8],
    pos: usize,
) -> Option<(Option<Designation>, Option<Designation>, usize)> {
    let mut g0 = None;
    let mut g1 = None;
    // `i` ends up just past the last byte of the sequence.
    let mut i = pos + 1;

    if bytes.get(i) == Some(&b'$') {
        // Multibyte designation: ESC $ ( F or ESC $ ) F.
        i += 1;
        let to_g0 = match bytes.get(i) {
            Some(&b'(') => true,
            Some(&b')') => false,
            _ => return None,
        };
        i += 1;
        let id = *bytes.get(i)?;
        i += 1;
        let set = Designation {
            id,
            multibyte: id == EACC,
        };
        if to_g0 {
            g0 = Some(set);
        } else {
            g1 = Some(set);
        }
    } else {
        match bytes.get(i)? {
            &b'(' | &b')' => {
                let to_g0 = bytes[i] == b'(';
                let id = *bytes.get(i + 1)?;
                i += 2;
                let set = Designation::single(id);
                if to_g0 {
                    g0 = Some(set);
                } else {
                    g1 = Some(set);
                }
            }
            // 's': back to Basic Latin (seen in real data; pymarc reads it
            // the same way).
            &0x73 => {
                i += 1;
                g0 = Some(Designation::single(BASIC_LATIN));
            }
            _ => return None,
        }
    }
    Some((g0, g1, i - pos))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(bytes: &[u8]) -> String {
        marc8_to_unicode(bytes).0
    }

    fn unmapped(bytes: &[u8]) -> usize {
        marc8_to_unicode(bytes).1
    }

    #[test]
    fn test_ascii_is_unchanged() {
        assert_eq!(text(b"Plain ASCII text"), "Plain ASCII text");
        assert_eq!(unmapped(b"Plain ASCII text"), 0);
    }

    #[test]
    fn test_ansel_combining_marks_follow_their_base() {
        // MARC-8: the combining acute (0xE2) precedes the 'e' it applies
        // to; the output is base-then-mark (canonical order, decomposed).
        assert_eq!(text(b"Caf\xE2e au lait"), "Cafe\u{301} au lait");
        // A caron over a c, then a plain word.
        assert_eq!(text(b"\xE9czech"), "c\u{30C}zech");
        assert_eq!(unmapped(b"Caf\xE2e au lait"), 0);
    }

    #[test]
    fn test_ansel_standalone_characters() {
        assert_eq!(text(b"\xA6"), "\u{152}"); // OE ligature
        assert_eq!(text(b"\xB1"), "\u{142}"); // ł (Polish l with stroke)
        assert_eq!(text(b"\xB2"), "\u{F8}"); // ø
        assert_eq!(text(b"\xC7"), "\u{DF}"); // ß
    }

    #[test]
    fn test_g1_is_used_for_high_bytes_by_default() {
        // Without any escape, bytes > 0x7F come from G1 = ANSEL.
        assert_eq!(text(b"\xA1\xA2"), "\u{141}\u{D8}"); // Ł Ø
    }

    #[test]
    fn test_escape_designates_g0() {
        // ESC ( B: back to Basic Latin (no visible change, but state moves).
        assert_eq!(text(b"ab\x1B(Bcd"), "abcd");
        // ESC ( S: Basic Greek for G0. Greek letters occupy the LOW range
        // (0x41 = capital alpha) because they replace G0's ASCII.
        let greek = b"\x1B(S\x41\x42\x44";
        let (t, _) = marc8_to_unicode(greek);
        assert_eq!(t, "\u{391}\u{392}\u{393}", "Α Β Γ");
        // After designating Greek for G0, high bytes still come from G1
        // (ANSEL) — the sets are independent.
        let mixed = b"\x1B(S\x41\xB2";
        let (t, _) = marc8_to_unicode(mixed);
        assert_eq!(t, "\u{391}\u{F8}", "Α then ø from ANSEL G1");
    }

    #[test]
    fn test_escape_designates_g1() {
        // ESC ) 1 designates EACC for G1: high bytes become lossy.
        let bytes = b"caf\x1B)\x31\xE9e";
        let (t, u) = marc8_to_unicode(bytes);
        assert!(t.contains("caf"), "{t}");
        assert!(u >= 1, "EACC content is counted as unmapped: {t}");
        assert!(t.contains('\u{FFFD}'), "{t}");
    }

    #[test]
    fn test_eacc_multibyte_is_lossy_but_counted() {
        // ESC $ ) 1: multibyte EACC designation for G1; from then on each
        // 3-byte character becomes one replacement character.
        let bytes = b"caf\x1B$\x29\x31\x21\x21\x21\x21\x21\x21";
        let (t, u) = marc8_to_unicode(bytes);
        assert_eq!(t, "caf\u{FFFD}\u{FFFD}", "{t}");
        assert_eq!(u, 2);
    }

    #[test]
    fn test_truncated_escape_and_unmapped_bytes() {
        // Escape at the very end: one replacement character.
        assert_eq!(marc8_to_unicode(b"ab\x1B"), ("ab\u{FFFD}".to_string(), 1));
        // 0xA0 is not assigned in ANSEL: lossy, counted.
        assert_eq!(marc8_to_unicode(b"\xA0"), ("\u{FFFD}".to_string(), 1));
        // An unknown designation id: every subsequent byte is unmapped.
        let bytes = b"\x1B(\x5Ax";
        let (t, u) = marc8_to_unicode(bytes);
        assert!(t.contains('\u{FFFD}'), "{t}");
        assert!(u >= 1);
    }

    #[test]
    fn test_c1_controls_pass_through() {
        // 0x81-0x9F are unassigned C1 controls; they pass through invisibly.
        let (t, u) = marc8_to_unicode(b"a\x85b");
        assert_eq!(t.chars().count(), 3);
        assert_eq!(u, 0);
    }

    #[test]
    fn test_trailing_combining_mark_is_kept() {
        // A combining mark with no base after it: kept at the end rather
        // than dropped.
        let (t, u) = marc8_to_unicode(b"caf\xE2");
        assert_eq!(t, "caf\u{301}");
        assert_eq!(u, 0);
    }

    #[test]
    fn test_every_table_entry_decodes() {
        // Sanity over the generated table: every mapping of every carried
        // charset produces its own character. The set is designated for BOTH
        // graphic planes first, because bytes above 0x7F always come from
        // G1 — designating only G0 would test the wrong plane for sets
        // living in the high range (e.g. Extended Arabic).
        for id in [
            0x42, 0x45, 0x32, 0x33, 0x34, 0x4E, 0x51, 0x53, 0x62, 0x67, 0x70,
        ] {
            let Some(set) = charset(id) else { continue };
            for mapping in set {
                let bytes = [ESCAPE, b'(', id, ESCAPE, b')', id, mapping.byte];
                let (text, unmapped) = marc8_to_unicode(&bytes);
                assert_eq!(
                    unmapped,
                    0,
                    "0x{byte:02X} in set 0x{id:02X}",
                    byte = mapping.byte
                );
                assert!(
                    text.contains(mapping.ch),
                    "set 0x{id:02X} byte 0x{:02X}",
                    mapping.byte
                );
            }
        }
    }
}
