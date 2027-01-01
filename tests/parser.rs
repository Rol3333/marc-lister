//! Parser integration tests against the synthetic fixtures in
//! tests/fixtures/ (see tests/fixtures/README.md — the records are fake, and
//! their structure is verified independently by tests/fixture_sanity.rs).
//!
//! Malformed-input behaviour is tested by mutating bytes in code (in the
//! unit tests in src/marc/record.rs) rather than by committing broken
//! binary fixtures: the mutations are self-documenting and every case stays
//! reproducible.

use marc_lister_wlx::marc::{Encoding, Field, MarcFile, MarcRecord, ParseWarningKind, RecordIndex};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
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
        assert!(
            file.index.errors.is_empty(),
            "{name}: {:?}",
            file.index.errors
        );
        for (i, record) in file.records.iter().enumerate() {
            assert!(
                record.warnings.is_empty(),
                "{name} record {i} warned: {:?}",
                record.warnings
            );
        }
        // Per-record warnings live on the records; the walk itself warned
        // about nothing either.
        assert!(
            file.index.warnings.is_empty(),
            "{name}: {:?}",
            file.index.warnings
        );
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
    assert_eq!(
        record.subfield_values("245", 'b'),
        vec!["a fake record for testing MARC Lister /"]
    );
    assert_eq!(record.subfield_values("245", 'c'), vec!["by Jane Doe."]);
    assert_eq!(
        record.subfield_values("020", 'a'),
        vec!["978-9-0123-4567-8"]
    );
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
    assert_eq!(
        record_of(&file, 2).subfield_values("245", 'a'),
        vec!["Minimal record."]
    );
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
        ParseWarningKind::RecordLengthRepaired {
            declared: actual + 1,
            actual
        }
    );
    let text = record.warnings[0].to_string();
    assert!(text.contains("repaired"), "{text}");
    assert!(text.contains(&format!("{actual}")), "{text}");
}

// --- real-world records (provenance: tests/fixtures/README.md) ----------

/// Four catalogue records for the same book — Grimaldi & Engel, *Evolution
/// of the insects* (Cambridge University Press, 2005) — one per source
/// catalogue: Library of Congress, Columbia University Libraries, and two
/// Harvard records (brief, and full with holdings).
const REAL_WORLD: &[&str] = &[
    "evolution-of-insects-loc-185739055.mrc",
    "evolution-of-insects-columbia-237714723.mrc",
    "evolution-of-insects-harvard-653243931.mrc",
    "evolution-of-insects-harvard-4290743.mrc",
];

#[test]
fn real_world_records_parse_cleanly_and_round_trip() {
    for name in REAL_WORLD {
        let bytes = fixture(name);
        let index = RecordIndex::build(&bytes);
        assert_eq!(index.spans.len(), 1, "{name}: expected a single record");
        assert!(index.errors.is_empty(), "{name}: {:?}", index.errors);
        assert!(index.warnings.is_empty(), "{name}: {:?}", index.warnings);
        let record = index
            .parse_at(&bytes, 0)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(record.warnings.is_empty(), "{name}: {:?}", record.warnings);
        assert_eq!(
            record.raw.len(),
            bytes.len(),
            "{name}: the record is the whole file"
        );
        assert_eq!(
            record.to_bytes(),
            record.raw,
            "{name}: must round-trip byte-exactly"
        );
        // The single-record entry point agrees.
        let single = MarcRecord::parse(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(single.fields, record.fields, "{name}");
    }
}

#[test]
fn real_world_record_renders_with_subfield_labels() {
    // The renderer fixture: the LoC record's 245 with its subfields must
    // show code, MARC 21 label and value together (the label is part of
    // the formatted view only — the raw section is untouched).
    let bytes = fixture("evolution-of-insects-loc-185739055.mrc");
    let record = MarcRecord::parse(&bytes).unwrap();
    let page = marc_lister_wlx::html::render::record_page(
        &record,
        0,
        1,
        &[],
        &[],
        &marc_lister_wlx::html::render::RenderOptions::default(),
    );
    // Each label sits directly in front of its value (the title also
    // appears in the page heading, so adjacency is what is checked).
    assert!(
        page.contains(
            "<div class=\"marc-subfield-content\">\
             <span class=\"marc-sf-desc\">Title proper</span>\
             <span class=\"marc-sf-value\">Evolution of the insects /</span></div>"
        ),
        "{page}"
    );
    assert!(
        page.contains(
            "<div class=\"marc-subfield-content\">\
             <span class=\"marc-sf-desc\">Statement of responsibility</span>\
             <span class=\"marc-sf-value\">David Grimaldi, Michael S. Engel.</span></div>"
        ),
        "{page}"
    );
    // One row per subfield of the 245 (the field is one entry; other
    // fields have their own rows).
    let row = page
        .find("<td class=\"marc-tag\" title=\"field 245\">")
        .expect("the 245 field");
    let start = row
        + page[row..]
            .find("<td class=\"marc-data\">")
            .expect("the 245 content cell");
    let end = start + page[start..].find("</td>").expect("the 245 cell ends");
    let cell = &page[start..end];
    assert_eq!(
        cell.matches("<div class=\"marc-subfield-row\">").count(),
        2,
        "one row per 245 subfield: {page}"
    );
    // Codes stay visible next to their labels.
    assert!(page.contains("$a"), "{page}");
    assert!(page.contains("$c"), "{page}");
}

#[test]
fn real_world_records_describe_the_same_book() {
    for name in REAL_WORLD {
        let record = MarcRecord::parse(&fixture(name)).unwrap();
        assert_eq!(
            record.subfield_values("100", 'a'),
            vec!["Grimaldi, David A."],
            "{name}"
        );
        assert_eq!(
            record.subfield_values("245", 'a'),
            vec!["Evolution of the insects /"],
            "{name}"
        );
        assert_eq!(
            record.subfield_values("245", 'c'),
            vec!["David Grimaldi, Michael S. Engel."],
            "{name}"
        );
        assert_eq!(
            record.subfield_values("260", 'b'),
            vec!["Cambridge University Press,"],
            "{name}"
        );
        assert_eq!(
            record.leader.encoding(),
            Encoding::Utf8,
            "{name}: all four declare UTF-8"
        );
    }
}

#[test]
fn real_world_record_details() {
    // LoC 2016: control number with leading blanks, 003 = DLC, two 856 links.
    let record = MarcRecord::parse(&fixture("evolution-of-insects-loc-185739055.mrc")).unwrap();
    assert_eq!(record.fields.len(), 18);
    assert_eq!(
        record.subfield_values("010", 'a'),
        vec!["  2004054605"],
        "leading blanks preserved"
    );
    match &record.fields[1] {
        Field::Control(f) => assert_eq!((f.tag.as_str(), f.data.as_str()), ("003", "DLC")),
        other => panic!("003 is a control field, got {other:?}"),
    }
    assert_eq!(record.fields.iter().filter(|f| f.tag() == "856").count(), 2);
    assert!(
        record
            .subfield_values("856", 'u')
            .iter()
            .any(|u| u.contains("catdir/toc/cam051"))
    );

    // Columbia: three 035 fields (repeated tags), RDA fields, bare authority
    // URIs in $0.
    let record =
        MarcRecord::parse(&fixture("evolution-of-insects-columbia-237714723.mrc")).unwrap();
    assert_eq!(record.fields.len(), 23);
    assert_eq!(
        record.fields.iter().filter(|f| f.tag() == "035").count(),
        3,
        "repeated tags"
    );
    assert_eq!(record.subfield_values("336", 'a'), vec!["text"]);
    assert_eq!(
        record.subfield_values("100", '0'),
        vec!["http://id.loc.gov/authorities/names/nr89007536"],
        "Columbia's $0 is a bare URI"
    );

    // Harvard brief: local fields 988 and 906.
    let record = MarcRecord::parse(&fixture("evolution-of-insects-harvard-653243931.mrc")).unwrap();
    assert_eq!(record.fields.len(), 18);
    assert!(
        record.fields.iter().any(|f| f.tag() == "988"),
        "local field 988"
    );
    assert!(
        record.fields.iter().any(|f| f.tag() == "906"),
        "local field 906"
    );

    // Harvard full: a directory that is not in ascending tag order (001
    // follows 008), holdings fields, caret-padded control number and
    // "(uri)"-prefixed authority links in $0.
    let record = MarcRecord::parse(&fixture("evolution-of-insects-harvard-4290743.mrc")).unwrap();
    assert_eq!(record.fields.len(), 23);
    assert_eq!(record.fields[0].tag(), "005");
    assert_eq!(
        record.fields[2].tag(),
        "001",
        "the directory is not tag-sorted; field order is kept"
    );
    assert_eq!(
        record.subfield_values("010", 'a'),
        vec!["^^2004054605"],
        "caret-padded control number"
    );
    assert!(
        record.fields.iter().any(|f| f.tag() == "852"),
        "holdings location"
    );
    assert!(
        record.fields.iter().any(|f| f.tag() == "876"),
        "holdings item"
    );
    assert_eq!(
        record.subfield_values("700", '0').len(),
        2,
        "loc.gov and viaf URIs"
    );
    assert!(
        record.subfield_values("700", '0')[1].contains("viaf.org/viaf/sourceID/LC|"),
        "a literal '|' in the viaf URI"
    );
    assert!(record.subfield_values("520", 'a')[0].starts_with("\"This book chronicles"));
}
