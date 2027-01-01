//! Sanity checks for the committed ISO2709 fixtures.
//!
//! This is deliberately **not** the real parser (that is Phase 2,
//! `src/marc`). It only proves the fixtures are structurally sound:
//! leader lengths walk the file exactly, every record ends with the record
//! terminator (0x1D), directories end with the field terminator (0x1E),
//! and every directory entry points at a field that ends with 0x1E.

use std::fs;
use std::path::PathBuf;

const FIELD_TERMINATOR: u8 = 0x1E;
const RECORD_TERMINATOR: u8 = 0x1D;

fn fixtures() -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut v: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("tests/fixtures must exist")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mrc")))
        .collect();
    v.sort();
    assert!(!v.is_empty(), "no .mrc fixtures found");
    v
}

#[test]
fn fixtures_walk_cleanly_by_leader_length() {
    for path in fixtures() {
        let buf = fs::read(&path).unwrap();
        assert!(buf.len() > 24, "{}: too short for a leader", path.display());

        let mut offset = 0usize;
        let mut records = 0usize;
        while offset < buf.len() {
            // CR/LF between records, and a trailing newline after the last
            // record, are acceptable (the parser skips them too).
            while offset < buf.len() && (buf[offset] == b'\r' || buf[offset] == b'\n') {
                offset += 1;
            }
            if offset >= buf.len() {
                break;
            }
            assert!(
                buf.len() - offset >= 25,
                "{}: truncated record at offset {}",
                path.display(),
                offset
            );
            let leader = &buf[offset..offset + 24];

            // Digits where digits are required.
            for pos in [0, 12] {
                assert!(
                    leader[pos..pos + 5].iter().all(|b| b.is_ascii_digit()),
                    "{}: leader bytes {}..{} at offset {} are not numeric",
                    path.display(),
                    pos,
                    pos + 5,
                    offset
                );
            }
            let length: usize = std::str::from_utf8(&leader[0..5]).unwrap().parse().unwrap();
            let base: usize = std::str::from_utf8(&leader[12..17])
                .unwrap()
                .parse()
                .unwrap();

            assert!(
                length >= 26,
                "{}: implausible record length",
                path.display()
            );
            assert!(
                offset + length <= buf.len(),
                "{}: record at {} overruns the file",
                path.display(),
                offset
            );
            assert_eq!(
                buf[offset + length - 1],
                RECORD_TERMINATOR,
                "{}: record at {} does not end with 0x1D",
                path.display(),
                offset
            );
            assert_eq!(
                buf[offset + base - 1],
                FIELD_TERMINATOR,
                "{}: directory of record at {} does not end with 0x1E",
                path.display(),
                offset
            );

            // Entry size comes from the entry map, not a constant.
            let entry_len = 3 + (leader[20] - b'0') as usize + (leader[21] - b'0') as usize;
            assert_eq!(
                entry_len,
                12,
                "{}: fixtures are MARC21 (12-byte entries)",
                path.display()
            );
            let dir_len = base - 24 - 1;
            assert_eq!(
                dir_len % entry_len,
                0,
                "{}: ragged directory",
                path.display()
            );

            for i in 0..dir_len / entry_len {
                let start = offset + 24 + i * entry_len;
                let entry = &buf[start..start + entry_len];
                let field_len: usize = std::str::from_utf8(&entry[3..7]).unwrap().parse().unwrap();
                let field_pos: usize = std::str::from_utf8(&entry[7..12]).unwrap().parse().unwrap();
                assert_eq!(
                    buf[offset + base + field_pos + field_len - 1],
                    FIELD_TERMINATOR,
                    "{}: field {} of record at {} does not end with 0x1E",
                    path.display(),
                    std::str::from_utf8(&entry[0..3]).unwrap(),
                    offset
                );
            }

            offset += length;
            records += 1;
        }
        assert!(records > 0, "{}: no records found", path.display());
    }
}
