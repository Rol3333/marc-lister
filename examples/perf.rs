//! Measure the stages of opening a `.mrc` file and navigating between its
//! records (architecture §10). What the viewer does on every serve is
//! read + index + parse-one + render — stages 1–3 below; stage 4 measures
//! that complete path, and stage 5 what a per-viewer cache of the bytes and
//! index would leave per navigation.
//!
//! Usage:
//!
//! ```text
//! cargo run --release --example perf -- [MB] [records]
//! ```
//!
//! Generates a synthetic multi-record file (default 100 MB worth of
//! ~1 kB records — a large library export), then times:
//!
//! 1. reading the file from disk (`fs::read`);
//! 2. `RecordIndex::build` (the pass-1 leader walk — what every open costs);
//! 3. parsing and rendering one record (parse/render only — **not** the
//!    complete navigation, see 4);
//! 4. the complete serve path the viewer runs per navigation today:
//!    read + index + parse + render;
//! 5. the cached alternative: index once, then metadata check + parse +
//!    render per navigation.
//!
//! What is **not** measured here: WebView2 (initialisation, page navigation,
//! first paint) — that only exists on the Windows host; the numbers below
//! are the plugin's own work, measured on the machine that runs this
//! example. Treat them as relative, not as guarantees.
//!
//! Run in `--release`: the numbers are meaningless in debug builds.

use marc_lister_wlx::html::render::{RenderOptions, record_page};
use marc_lister_wlx::marc::{LEADER_LEN, MarcRecord, RecordIndex};
use std::time::{Duration, Instant};

/// One synthetic record with a realistic shape: control fields, a 245 with
/// subfields, name/subject entries — ~1 kB, mostly ASCII.
fn record_bytes(n: usize) -> Vec<u8> {
    let title = format!("Synthetic record number {n} : a benchmark fixture /");
    let author = format!("Doe, Jane {n},");
    let subject = "Machine-readable bibliographic records. Benchmarks.";
    let fields: Vec<(&str, Vec<u8>)> = vec![
        ("001", format!("bn{n:08}").into_bytes()),
        ("003", b"MARCLISTER".to_vec()),
        ("005", b"20261231000000.0".to_vec()),
        ("008", b"261231s2026    ne      000 0 eng  ".to_vec()),
        (
            "020",
            format!("\x1fa978-9-{n:09}-8\x1fqhardcover").into_bytes(),
        ),
        ("100", format!("1 \x1fa{author}\x1feauthor.").into_bytes()),
        (
            "245",
            format!("10\x1fa{title}\x1fcby Jane Doe {n}.").into_bytes(),
        ),
        (
            "260",
            b"  \x1faAmsterdam :\x1fbMARC Lister Press,\x1fc2026.".to_vec(),
        ),
        (
            "300",
            b"  \x1faxv, 755 pages :\x1fbillustrations ;\x1fc30 cm.".to_vec(),
        ),
        (
            "500",
            b"  \x1faThis record is synthetic (examples/perf.rs).".to_vec(),
        ),
        ("650", format!(" 0\x1fa{subject}").into_bytes()),
    ];
    let mut directory = Vec::new();
    let mut data = Vec::new();
    for (tag, mut field) in fields {
        field.push(0x1E);
        directory
            .extend_from_slice(format!("{}{:04}{:05}", tag, field.len(), data.len()).as_bytes());
        data.extend_from_slice(&field);
    }
    let base = LEADER_LEN + directory.len() + 1;
    let total = base + data.len() + 1;
    let mut out = format!("{total:05}nam a22{base:05}   4500").into_bytes();
    out.extend(directory);
    out.push(0x1E);
    out.extend(data);
    out.push(0x1D);
    out
}

fn main() {
    let mb: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(100);
    let record_count: usize = std::env::args()
        .nth(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or(0);

    // Generate the corpus (not timed).
    let mut file: Vec<u8> = Vec::new();
    let mut n = 0usize;
    let target_bytes = mb * 1024 * 1024;
    while file.len() < target_bytes {
        file.extend(record_bytes(n));
        n += 1;
        if record_count > 0 && n >= record_count {
            break;
        }
    }
    let path = std::env::temp_dir().join(format!("marc-lister-perf-{}.mrc", std::process::id()));
    std::fs::write(&path, &file).expect("write corpus");

    println!(
        "corpus: {:.1} MB, {} records ({:.0} bytes/record) -> {}",
        file.len() as f64 / (1024.0 * 1024.0),
        n,
        file.len() / n,
        path.display()
    );
    println!(
        "environment: {}, release build; file in the OS cache after the first read; WebView2 not included (Windows-only)",
        std::env::consts::OS
    );

    // 1. Read the file.
    let t = Instant::now();
    let bytes = std::fs::read(&path).expect("read corpus");
    let read = t.elapsed();
    println!(
        "1. read:                {:>10.1?}  ({:.0} MB/s)",
        read,
        bytes.len() as f64 / 1024.0 / 1024.0 / read.as_secs_f64()
    );

    // 2. Index (what every open costs before any record is parsed).
    let t = Instant::now();
    let index = RecordIndex::build(&bytes);
    let indexed = t.elapsed();
    assert_eq!(index.len(), n, "the index covers the file exactly");
    println!(
        "2. index (every open):  {:>10.1?}  ({:.0} MB/s, {} records)",
        indexed,
        bytes.len() as f64 / 1024.0 / 1024.0 / indexed.as_secs_f64(),
        index.len()
    );

    // 3. Parse + render one record (parse/render only — the rest of the
    //    navigation cost is stage 4).
    let t = Instant::now();
    let record: MarcRecord = index.parse_at(&bytes, n / 2).expect("parse");
    let parsed = t.elapsed();
    let t = Instant::now();
    let page = record_page(
        &record,
        n / 2,
        n,
        &[],
        &index.errors,
        &RenderOptions::default(),
    );
    let rendered = t.elapsed();
    println!(
        "3. parse + render 1:    {:>10.1?}  (parse {:.1?}, render {:.1?}, page {:.0} kB)",
        parsed + rendered,
        parsed,
        rendered,
        page.len() as f64 / 1024.0
    );

    // Upper bound: parse + render ALL records (never done by the viewer).
    let t = Instant::now();
    let mut total_html = 0usize;
    for i in 0..index.len() {
        if let Ok(record) = index.parse_at(&bytes, i) {
            total_html +=
                record_page(&record, i, index.len(), &[], &[], &RenderOptions::default()).len();
        }
    }
    let all = t.elapsed();
    println!(
        "   parse + render all:  {:>10.1?}  ({:.0} records/s, {:.1} MB of HTML; the viewer renders one record per serve)",
        all,
        index.len() as f64 / all.as_secs_f64(),
        total_html as f64 / 1024.0 / 1024.0
    );

    // 4. The complete serve path the viewer runs on EVERY navigation today
    //    (viewer.rs `create_virtual_resource_response`): read the whole
    //    file, index it, parse the requested record, render it. First run
    //    separate from the rest: the first read also warms the OS cache.
    const SERVES: usize = 11;
    let mut serve: Vec<Duration> = Vec::new();
    for _ in 0..SERVES {
        let t = Instant::now();
        let bytes = std::fs::read(&path).expect("read corpus");
        let index = RecordIndex::build(&bytes);
        let record = index.parse_at(&bytes, n / 2).expect("parse");
        let page = record_page(
            &record,
            n / 2,
            index.len(),
            &[],
            &index.errors,
            &RenderOptions::default(),
        );
        serve.push(t.elapsed());
        drop(page);
    }
    let warm: Duration = serve[1..].iter().sum::<Duration>() / (SERVES - 1) as u32;
    println!(
        "4. serve path (today):  {:>10.1?}  first, then ~{:.1?} per navigation  (read + index + parse + render; every navigation pays this)",
        serve[0], warm
    );

    // 5. The cached alternative (per-viewer bytes + index): a metadata
    //    check per serve, then parse + render of the requested record.
    let bytes = std::fs::read(&path).expect("read corpus");
    let index = RecordIndex::build(&bytes); // paid once per open, not per navigation
    const CACHED_SERVES: usize = 101;
    let mut cached: Vec<Duration> = Vec::new();
    for i in 0..CACHED_SERVES {
        let t = Instant::now();
        let _ = std::fs::metadata(&path).expect("stat"); // the staleness check
        let record = index.parse_at(&bytes, (n / 2 + i) % n).expect("parse");
        let page = record_page(
            &record,
            (n / 2 + i) % n,
            index.len(),
            &[],
            &index.errors,
            &RenderOptions::default(),
        );
        cached.push(t.elapsed());
        drop(page);
    }
    let cached_avg: Duration = cached.iter().sum::<Duration>() / CACHED_SERVES as u32;
    println!(
        "5. cached navigation:   {:>10.1?}  per navigation  (metadata check + parse + render; read + index paid once per open)",
        cached_avg
    );

    let _ = std::fs::remove_file(&path);
}
