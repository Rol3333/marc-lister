//! Field and subfield model, and extraction from raw field bytes.
//!
//! ## Encoding policy (Phase 2)
//!
//! Values are decoded as UTF-8, lossily. For records whose leader declares
//! MARC-8 (leader/09 blank) that is expected to produce replacement
//! characters — no warning is raised; the renderer shows a "characters may
//! be wrong" notice, and Phase 5 adds real MARC-8 conversion. When the
//! leader declares UTF-8 but a value is not valid UTF-8, that *is* worth a
//! warning, so the extraction notes count it.

use crate::marc::record::SUBFIELD_DELIMITER;

/// A MARC field: control field (tag 00X) or data field.
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlField {
    pub tag: String,
    pub data: String,
}

/// Data field: two indicators plus subfields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataField {
    pub tag: String,
    /// Indicator 1; `' '` when blank. Rendered separately from subfields.
    pub indicator1: char,
    /// Indicator 2; `' '` when blank.
    pub indicator2: char,
    pub subfields: Vec<Subfield>,
}

/// One subfield: 0x1F delimiter, one code, then the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subfield {
    pub code: char,
    pub value: String,
}

/// Issues found while extracting one record's fields; the record parser
/// turns them into [`crate::marc::record::ParseWarning`]s.
#[derive(Debug, Default)]
pub struct ExtractionNotes {
    /// Values with trailing CR/LF stripped (pollution; well-formed MARC has
    /// none).
    pub crlf_stripped: usize,
    /// Values that were not valid UTF-8 (only warned when the leader
    /// declares UTF-8).
    pub invalid_utf8: usize,
    /// Data fields shorter than the two indicators.
    pub short_fields: Vec<String>,
    /// Data fields with bytes before the first subfield delimiter, or a
    /// delimiter without a code.
    pub junk_fields: Vec<String>,
}

/// A tag in the control range (001–009): no indicators, no subfields.
pub fn is_control_tag(tag: &str) -> bool {
    tag.len() == 3 && tag.as_bytes()[..2] == *b"00" && tag.as_bytes()[2].is_ascii_digit()
}

/// Extract one field from its raw bytes (the field's data, *without* the
/// trailing field terminator).
pub fn extract_field(tag: &str, data: &[u8], notes: &mut ExtractionNotes) -> Field {
    if is_control_tag(tag) {
        let (text, crlf, invalid) = decode_text(data);
        if crlf {
            notes.crlf_stripped += 1;
        }
        if invalid {
            notes.invalid_utf8 += 1;
        }
        Field::Control(ControlField { tag: tag.to_string(), data: text })
    } else {
        Field::Data(extract_data_field(tag, data, notes))
    }
}

fn extract_data_field(tag: &str, data: &[u8], notes: &mut ExtractionNotes) -> DataField {
    let mut subfields = Vec::new();
    if data.len() < 2 {
        // Not even the two indicators: keep the field, visibly empty.
        notes.short_fields.push(tag.to_string());
        return DataField { tag: tag.to_string(), indicator1: ' ', indicator2: ' ', subfields };
    }
    let indicator1 = data[0] as char;
    let indicator2 = data[1] as char;
    let mut pos = 2usize;
    while pos < data.len() {
        if data[pos] != SUBFIELD_DELIMITER {
            // Bytes before a subfield delimiter: skip to the next one.
            notes.junk_fields.push(tag.to_string());
            match data[pos..].iter().position(|&b| b == SUBFIELD_DELIMITER) {
                Some(k) => {
                    pos += k;
                    continue;
                }
                None => break,
            }
        }
        let code_pos = pos + 1;
        if code_pos >= data.len() {
            // A delimiter without a code: junk; nothing more to read.
            notes.junk_fields.push(tag.to_string());
            break;
        }
        let code = data[code_pos] as char;
        let value_start = code_pos + 1;
        let value_end = data[value_start..]
            .iter()
            .position(|&b| b == SUBFIELD_DELIMITER)
            .map(|k| value_start + k)
            .unwrap_or(data.len());
        let (value, crlf, invalid) = decode_text(&data[value_start..value_end]);
        if crlf {
            notes.crlf_stripped += 1;
        }
        if invalid {
            notes.invalid_utf8 += 1;
        }
        subfields.push(Subfield { code, value });
        pos = value_end;
    }
    DataField { tag: tag.to_string(), indicator1, indicator2, subfields }
}

/// Decode a value: strip trailing CR/LF (pollution), then decode as UTF-8,
/// lossily. Returns (text, had CR/LF stripped, was not valid UTF-8).
fn decode_text(raw: &[u8]) -> (String, bool, bool) {
    let mut end = raw.len();
    while end > 0 && (raw[end - 1] == b'\r' || raw[end - 1] == b'\n') {
        end -= 1;
    }
    let trimmed = &raw[..end];
    let stripped = trimmed.len() != raw.len();
    let invalid = std::str::from_utf8(trimmed).is_err();
    let text = if invalid {
        String::from_utf8_lossy(trimmed).into_owned()
    } else {
        // Safety of the unwrap: checked above.
        std::str::from_utf8(trimmed).unwrap().to_string()
    };
    (text, stripped, invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_control_tags() {
        assert!(is_control_tag("001") && is_control_tag("009"));
        assert!(!is_control_tag("010") && !is_control_tag("245") && !is_control_tag("00x"));
        assert!(!is_control_tag("0"));
    }

    #[test]
    fn test_control_field_extraction_strips_crlf() {
        let mut notes = ExtractionNotes::default();
        let field = extract_field("001", b"12345\r\n", &mut notes);
        assert_eq!(
            field,
            Field::Control(ControlField { tag: "001".into(), data: "12345".into() })
        );
        assert_eq!(notes.crlf_stripped, 1);
    }

    #[test]
    fn test_data_field_extraction() {
        let mut notes = ExtractionNotes::default();
        let data = b"10\x1faTitle :\x1fbsubtitle";
        let field = extract_field("245", data, &mut notes);
        assert_eq!(
            field,
            Field::Data(DataField {
                tag: "245".into(),
                indicator1: '1',
                indicator2: '0',
                subfields: vec![
                    Subfield { code: 'a', value: "Title :".into() },
                    Subfield { code: 'b', value: "subtitle".into() },
                ],
            })
        );
        assert_eq!((notes.crlf_stripped, notes.invalid_utf8), (0, 0));
    }

    #[test]
    fn test_short_and_junky_data_fields() {
        let mut notes = ExtractionNotes::default();
        // Shorter than two indicators.
        assert_eq!(
            extract_field("245", b"1", &mut notes),
            Field::Data(DataField { tag: "245".into(), indicator1: ' ', indicator2: ' ', subfields: vec![] })
        );
        // Junk before the first delimiter is skipped (and noted).
        assert_eq!(
            extract_field("245", b"10junk\x1faOk", &mut notes),
            Field::Data(DataField {
                tag: "245".into(),
                indicator1: '1',
                indicator2: '0',
                subfields: vec![Subfield { code: 'a', value: "Ok".into() }],
            })
        );
        // A subfield with an empty value is valid, not junk.
        assert_eq!(
            extract_field("245", b"10\x1fa", &mut notes),
            Field::Data(DataField {
                tag: "245".into(),
                indicator1: '1',
                indicator2: '0',
                subfields: vec![Subfield { code: 'a', value: String::new() }],
            })
        );
        // A delimiter without a code (at the very end) is junk.
        assert_eq!(
            extract_field("245", b"10\x1f", &mut notes),
            Field::Data(DataField {
                tag: "245".into(),
                indicator1: '1',
                indicator2: '0',
                subfields: vec![],
            })
        );
        assert_eq!(notes.short_fields, vec!["245".to_string()]);
        assert_eq!(notes.junk_fields, vec!["245".to_string(), "245".to_string()]);
    }

    #[test]
    fn test_invalid_utf8_is_counted_and_lossily_decoded() {
        let mut notes = ExtractionNotes::default();
        let field = extract_field("245", b"  \x1faCaf\xe9", &mut notes);
        match field {
            Field::Data(f) => {
                assert_eq!(f.subfields[0].value, "Caf\u{FFFD}");
            }
            _ => panic!("expected a data field"),
        }
        assert_eq!(notes.invalid_utf8, 1);
        // Valid UTF-8 (é as two bytes) is not flagged.
        let mut notes = ExtractionNotes::default();
        extract_field("245", b"  \x1faCaf\xc3\xa9", &mut notes);
        assert_eq!(notes.invalid_utf8, 0);
    }
}
