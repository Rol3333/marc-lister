//! Parser integration tests against the synthetic fixtures in
//! tests/fixtures/ (see tests/fixtures/README.md — the records are fake, and
//! their structure is verified independently by tests/fixture_sanity.rs).
//!
//! Malformed-input behaviour is tested by mutating bytes in code (in the
//! unit tests in src/marc/record.rs) rather than by committing broken
//! binary fixtures: the mutations are self-documenting and every case stays
//! reproducible.

use marc_lister_wlx::marc::{
    Encoding, Field, MarcFile, MarcRecord, ParseWarningKind, RecordIndex,
};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn record_of<'a>(file: &'a MarcFile, i: usize) -> &'a MarcRecord {
    &file.records[i]
}

#[test]
fn fixtures_parse_cleanly() {
    for name in ["synthetic-single.mrc", "synthetic-multi.mrc"] {
        let file = MarcFile::parse(&fixture(name));
        assert!(file.failures.is_empty(), "{name}: {:?}", file.failures);
        assert!(file.index.errors.is_empty(), "{name}: {:?}", file.index.errors);
        for (i, record) in file.records.iter().enumerate() {
            assert!(
                record.warnings.is_empty(),
                "{name} record {i} warned: {:?}",
                record.warnings
            );
        }
        // Per-record warnings live on the records; the walk itself warned
        // about nothing either.
        assert!(file.index.warnings.is_empty(), "{name}: {:?}", file.index.warnings);
    }
}

#[test]
fn single_fixture_record_parses_with_all_fields() {
    let bytes = fixture("synthetic-single.mrc");
    let file = MarcFile::parse(&bytes);
    assert_eq!(file.record_count(), 1);
    let record = record_of(&file, 0);

    assert_eq!(record.leader.record_length, bytes.len());
    assert_eq!(record.leader.base_address, 24 + 20 * 12 + 1, "20 fields");
    assert_eq!(record.leader.encoding(), Encoding::Utf8);
    assert_eq!(record.fields.len(), 20);
    assert_eq!(record.raw, bytes, "the raw bytes are retained");

    // Control fields.
    match &record.fields[0] {
        Field::Control(f) => {
            assert_eq!(f.tag, "001");
            assert_eq!(f.data, "ml00000001");
        }
        other => panic!("001 is a control field, got {other:?}"),
    }

    // Data fields: indicators, subfield codes and values.
    assert_eq!(
        record.subfield_values("245", 'a'),
        vec!["Synthetic MARC fixture :"]
    );
    assert_eq!(record.subfield_values("245", 'b'), vec!["a fake record for testing MARC Lister /"]);
    assert_eq!(record.subfield_values("245", 'c'), vec!["by Jane Doe."]);
    assert_eq!(record.subfield_values("020", 'a'), vec!["978-9-0123-4567-8"]);
    assert_eq!(record.subfield_values("020", 'q'), vec!["hardcover"]);
    assert_eq!(record.subfield_values("700", 'a'), vec!["Doe, John,"]);
    let field_100 = record
        .fields
        .iter()
        .find(|f| f.tag() == "100")
        .expect("field 100");
    match field_100 {
        Field::Data(f) => {
            assert_eq!((f.indicator1, f.indicator2), ('1', ' '));
            assert_eq!(f.subfields.len(), 2);
        }
        other => panic!("100 is a data field, got {other:?}"),
    }
}

#[test]
fn multi_fixture_has_three_records() {
    let bytes = fixture("synthetic-multi.mrc");
    let file = MarcFile::parse(&bytes);
    assert_eq!(file.record_count(), 3);
    assert_eq!(file.records.len(), 3);

    assert_eq!(record_of(&file, 0).fields.len(), 20);
    // Record 2: non-ASCII payload and a URL field.
    let second = record_of(&file, 1);
    assert_eq!(second.fields.len(), 9);
    assert_eq!(
        second.subfield_values("245", 'a'),
        vec!["Über Datenträger und Zeichenfolgen :"]
    );
    assert_eq!(
        second.subfield_values("100", 'a'),
        vec!["Kierkegård, Søren,"]
    );
    assert_eq!(
        second.subfield_values("856", 'u'),
        vec!["https://example.org/marc-lister"]
    );
    // Record 3: minimal.
    assert_eq!(record_of(&file, 2).fields.len(), 3);
    assert_eq!(record_of(&file, 2).subfield_values("245", 'a'), vec!["Minimal record."]);
}

#[test]
fn index_matches_eager_parse() {
    let bytes = fixture("synthetic-multi.mrc");
    let index = RecordIndex::build(&bytes);
    assert_eq!(index.spans.len(), 3);
    // The spans tile the file exactly.
    assert_eq!(index.spans[0].0, 0);
    for window in index.spans.windows(2) {
        assert_eq!(window[0].1, window[1].0, "records are back to back");
    }
    assert_eq!(index.spans[2].1, bytes.len());
    // Lazy and eager agree on every record.
    let file = MarcFile::parse(&bytes);
    for i in 0..index.spans.len() {
        let lazy = index.parse_at(&bytes, i).unwrap();
        assert_eq!(lazy.fields, file.records[i].fields, "record {i}");
        assert!(lazy.warnings.is_empty());
    }
}

#[test]
fn clean_records_round_trip_to_the_source_bytes() {
    for name in ["synthetic-single.mrc", "synthetic-multi.mrc"] {
        let file = MarcFile::parse(&fixture(name));
        for (i, record) in file.records.iter().enumerate() {
            assert!(
                record.warnings.is_empty(),
                "{name} record {i}: only clean records round-trip, but it warned: {:?}",
                record.warnings
            );
            assert_eq!(
                record.to_bytes(),
                record.raw,
                "{name} record {i} must re-serialize to its source bytes"
            );
        }
    }
}

#[test]
fn lazy_parse_of_a_single_record_slice() {
    // MarcRecord::parse on one record's own bytes (the viewer's Phase 4
    // record navigation uses the index spans; this covers the standalone
    // entry point).
    let bytes = fixture("synthetic-multi.mrc");
    let index = RecordIndex::build(&bytes);
    let (start, end) = index.spans[1];
    let record = MarcRecord::parse(&bytes[start..end]).unwrap();
    assert_eq!(record.fields.len(), 9);
    assert!(record.warnings.is_empty());
}

#[test]
fn a_non_marc_file_is_not_recognized() {
    // The .mrc extension is also used by mIRC scripts.
    let index = RecordIndex::build(b"; mIRC script\nalias test { }");
    assert!(!index.recognized());
    assert!(index.spans.is_empty());
    let file = MarcFile::parse(b"; mIRC script\nalias test { }");
    assert!(file.records.is_empty() && file.failures.is_empty());
    assert_eq!(file.index.errors.len(), 1);
}

#[test]
fn warnings_are_human_readable() {
    // A record whose declared length is off by one: the warning must explain
    // itself (the viewer shows these strings).
    let mut bytes = fixture("synthetic-single.mrc");
    let actual = bytes.len();
    bytes[..5].copy_from_slice(format!("{:05}", actual + 1).as_bytes());
    let record = MarcRecord::parse(&bytes).unwrap();
    assert_eq!(
        record.warnings[0].kind,
        ParseWarningKind::RecordLengthRepaired { declared: actual + 1, actual }
    );
    let text = record.warnings[0].to_string();
    assert!(text.contains("repaired"), "{text}");
    assert!(text.contains(&format!("{actual}")), "{text}");
}
