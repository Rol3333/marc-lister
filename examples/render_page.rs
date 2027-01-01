//! Render a `.mrc` file to a standalone HTML page — a development tool.
//!
//! Usage:
//!
//! ```text
//! cargo run --example render_page -- FILE.mrc [OUT.html] [--dark] [--record=N]
//! ```
//!
//! Uses the same parser, renderer and page shell as the plugin, so layout,
//! themes and record navigation can be checked without a file manager.
//! `OUT.html` defaults to the file name with `.html`; `--record=N` renders
//! that record of a multi-record file (clamped to what the file holds).
//! Without `--dark`, the page renders in light mode.
//!
//! Platform-independent: only `crate::marc` and `crate::html` are used.

use marc_lister_wlx::html::render::{RenderOptions, not_marc_page, parse_error_page, record_page};
use marc_lister_wlx::html::templates::{PageLook, wrap_html};
use marc_lister_wlx::marc::RecordIndex;

fn main() {
    let mut file = None;
    let mut out = None;
    let mut dark = false;
    let mut record = 0usize;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--dark" => dark = true,
            a if a.starts_with("--record=") => {
                record = a["--record=".len()..].parse().unwrap_or(0);
            }
            _ if file.is_none() => file = Some(arg),
            _ if out.is_none() => out = Some(arg),
            _ => {
                eprintln!(
                    "usage: cargo run --example render_page -- FILE.mrc [OUT.html] [--dark] [--record=N]"
                );
                std::process::exit(2);
            }
        }
    }
    let Some(file) = file else {
        eprintln!(
            "usage: cargo run --example render_page -- FILE.mrc [OUT.html] [--dark] [--record=N]"
        );
        std::process::exit(2);
    };
    let out = out.unwrap_or_else(|| format!("{}.html", file.trim_end_matches(".mrc")));

    let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("cannot read {file}: {e}"));
    let index = RecordIndex::build(&bytes);
    let body = if !index.recognized() {
        not_marc_page(&file, &bytes)
    } else {
        let count = index.len();
        let number = record.min(count.saturating_sub(1));
        match index.parse_at(&bytes, number) {
            Ok(record) => {
                let walk_warnings: Vec<_> = index
                    .warnings
                    .iter()
                    .filter(|(i, _)| *i == number)
                    .map(|(_, warning)| warning.clone())
                    .collect();
                record_page(
                    &record,
                    number,
                    count,
                    &walk_warnings,
                    &index.errors,
                    &RenderOptions::default(),
                )
            }
            Err(e) => parse_error_page(&file, &e, &bytes, number, count),
        }
    };
    let page = wrap_html(&body, dark, &[], &PageLook::default());
    std::fs::write(&out, page).unwrap_or_else(|e| panic!("cannot write {out}: {e}"));
    println!(
        "{} -> {} ({} bytes, record {} of {})",
        file,
        out,
        bytes.len(),
        record.min(index.len().saturating_sub(1)) + 1,
        index.len()
    );
}
