# MARC Lister — Development Roadmap

**Status:** Phase 0 deliverable · December 2026
Supersedes the phase plan in the original development-plan document; changes
from it are marked *(amended)*.

Branch per phase, merge to `main` only after review: `bootstrap/independent-plugin`,
`feature/iso2709-parser`, `feature/marc-html-renderer`,
`feature/multi-record-navigation`, `release/1.0`.

---

## Phase 0 — Assessment and architecture ✅ (this scaffold)

Done: MDView inspected (see docs/mdview-code-reuse.md §2), architecture and
layer rules defined, target layout scaffolded, CI sketched, synthetic
fixtures generated and structure-verified.

Remaining before Phase 1: confirmation pass over the local clone (⚠ items in
mdview-code-reuse.md §3), decisions on architecture §12 open questions.

## Phase 1 — Independent plugin foundation

**Branch:** `bootstrap/independent-plugin`
**Goal:** a buildable, installable plugin with its own identity showing a
placeholder page for `.mrc`.

Tasks (extraction order in mdview-code-reuse.md §8) — code complete
December 2026, Windows runtime verification pending:

- [x] Confirmation pass over every module of the MDView clone.
- [x] Identity renames (mdview-code-reuse.md §5), respecting §6.
- [x] Remove terminal mode, standalone exe and markdown rendering; move page
      shell to `src/html/templates.rs` (resolved decisions 1–3).
- [x] Port `build.rs` + `build.ps1` (`marc-lister.wlx64` outputs, zip
      packaging); `winresource` kept.
- [x] Separate WebView2 user-data folder and ini (`marc-lister.ini`,
      `[MARC Lister]`).
- [x] Detection `EXT="MRC"`; placeholder HTML page on open (leader sanity
      check, non-MARC notice, encoding hint).
- [x] CI enabled *(amended: was Phase 5)* — Ubuntu tests + layer grep guard +
      Windows tests and build in `.github/workflows/ci.yml`.

**Acceptance:**

- [ ] Windows x64 build succeeds in CI (push to GitHub to trigger).
- [ ] Plugin installs in Double Commander (manual add) and Total Commander
      (pluginst.inf).
- [ ] MDView and MARC Lister coexist: no DLL, ini, window-class or
      WebView2-profile conflicts (MARC Lister writes no registry keys).
- [ ] F3 opens MARC Lister for `.mrc`; placeholder page renders.
- [ ] Original MDView installation unaffected.

## Phase 2 — MARC21 ISO2709 parser

**Branch:** `feature/iso2709-parser`
**Goal:** std-only parser, tested against fixtures, lenient per D3.

Scope:

- Leader: validate 24 bytes, decode named positions; entry-map-driven entry
  size (no hardcoded 12).
- Directory: entries, offsets, base address; detect and repair off-by-N
  offsets when field terminators give unambiguous evidence.
- Fields: control + data, indicators, subfields, terminators.
- Multi-record files: **lazy two-pass** — `index(bytes)` scans leader
  lengths to offsets; `parse_at(index, i)` parses one record *(amended: was
  eager "handle multiple records"; the lazy design is required for large
  files, see architecture D2)*.
- Leniency taxonomy *(amended — this is the biggest real-world risk)*:
  - leader length wrong but terminator position consistent → repair +
    warning;
  - CRLF pollution around terminators → strip + warning;
  - directory offsets drifted but fields still land on terminators →
    repair + warning;
  - not ISO2709 at all (non-numeric leader, no terminators) → hard error.
- Encoding: expose `Encoding` from leader/09 immediately (D4); MARC-8
  payloads lossily decoded **without** a warning until Phase 5 (the renderer
  shows the notice); only a UTF-8-declaring record with invalid UTF-8 warns.
- Retain raw record bytes for the raw view.
- Warnings surfaced to the caller (viewer shows them).

**As implemented** (December 2026): `RecordIndex::build` is the pass-1 walk
(declared lengths, recovery scan for broken ones, CR/LF separators between
records skipped with a warning, per-record isolation — records indexed before
a walk error stay usable); `RecordIndex::parse_at` is pass 2;
`MarcFile::parse` is the eager convenience; `MarcRecord::parse` handles a
single record; `MarcRecord::to_bytes` re-serializes (round-trip). Repairs
also cover a wrong base address (directory end found by scanning) and
unreadable directory entries (field spans recovered by scanning the
self-delimiting data area). API documented in `src/marc/mod.rs`.

Tests (`cargo test`, run on Ubuntu CI) — all green:

- [x] fixtures parse; field/subfield/indicator extraction asserted
      (`tests/parser.rs`: 8 synthetic + 3 real-world tests);
- [x] **real-world records** *(added during Phase 2 review)*: four
      *Evolution of the insects* catalogue records (LoC, Columbia, Harvard
      brief + full with holdings) parse warning-free and round-trip
      byte-exactly — exercising repeated tags, a non-tag-sorted directory,
      holdings fields, `$0` authority URIs and vendor quirks (caret-padded
      control numbers). The analysis also hardened the index: a trailing
      newline after the last record is skipped silently instead of warning
      about a nonexistent record;
- [x] malformed leader, bad offsets, truncated record, CRLF pollution →
      expected error or warning (unit tests; malformed input is built by
      mutating bytes in code, not by committing broken fixtures);
- [x] multi-record file: index covers file exactly; per-record isolation;
- [x] **round-trip property test** *(amended)*: `to_bytes()` equals the
      source bytes for every warning-free record, fixtures included;
- [x] **random truncation/corruption fuzz** *(amended)*: 500 deterministic
      mutations (byte flips, truncations, junk overwrites) through index,
      eager parse and single-record parse — no panics.

**Acceptance:** all tests green on Ubuntu (50 tests: 35 unit, 11 integration,
3 doc, 1 fixture sanity); parser has no Win32/WebView2 imports (CI grep —
a doc comment in `html/mod.rs` that tripped the grep's literal patterns was
reworded, which also un-reds the Ubuntu CI job on `main`); API documented in
`src/marc/mod.rs`.

## Phase 3 — MARC HTML renderer

**Branch:** `feature/marc-html-renderer`
**Goal:** `MarcRecord` → readable HTML through the WebView2 host.

Features — implemented December 2026 (`src/html/render.rs`, wired into
`viewer.rs`):

- [x] tag numbers clearly visible; field descriptions where known (~120
      common MARC21 tags; unknown tags get an honest "unknown tag" label
      rather than being hidden);
- [x] indicators displayed separately; subfield codes distinguished from
      values;
- [x] control fields readable (008 broken into labelled positions: entered,
      date type, dates, place, index, literary form, language);
- [x] raw view from retained record bytes, in a collapsible `<details>`:
      the leader plus one line per field walked from the original
      directory, `$` for subfield delimiters; a plain text dump when the
      directory cannot be walked — never reconstructed from parsed values;
- [x] light/dark themes via the ported shell (all colours through
      `--marc-lister-*` vars; the renderer knows no colours);
- [x] all content HTML-escaped (untrusted input);
- [x] MARC-8 notice when `Encoding::Marc8` *(amended: no silent mojibake
      before Phase 5)*; parser repairs shown as notices (record-level and
      file-level separately);
- [x] error pages with raw fallback for unparseable input (architecture
      §9), and `not_marc_page` for files that are not ISO2709 at all;
- [x] page header: title from 245$a(+b), field count, encoding, and
      "Record n of N" for multi-record files (navigation itself is Phase 4).

The viewer parses the file on every serve (index + record 0), so reload
(Ctrl+R) and the file watch re-render current content.

Renderer tests on Ubuntu CI: escaping, tag/description/indicator/subfield
structure, 008 labels, MARC-8 notice, warnings, raw view, error pages, and
one real-world record (LoC fixture).

**Acceptance:** a real `.mrc` renders as a formatted record in the Lister
window in both themes — code complete and unit-tested; the in-Lister
verification happens on Windows with the next build.

## Phase 4 — Viewer functionality

**Branch:** `feature/multi-record-navigation`
**Goal:** practical browsing.

**As implemented** (December 2026): the record number lives in the page's
virtual URL (`?record=N`), so navigation, history (Back steps through
records), reload and the file watch all flow through the existing serve
path — every serve re-reads and re-indexes the file and renders the
requested record (clamped when the file changed).

- [x] Record index from Phase 2 wired into the viewer; position indicator
      (`Record 3 of 120`) in the record bar.
- [x] Record navigation: **Shift+N / Shift+P** (resolved decision 4) +
      on-page ‹/› buttons with disabled ends; N/P still forwarded to the
      host for file navigation (Shift+N/Shift+P are intercepted by the page
      script only when the record bar is present, i.e. multi-record files).
- [x] A broken record does not trap the reader: the error page carries the
      record bar too (per-record isolation).
- [x] Walk errors that stop the index are listed on the page ("Reading
      stopped early: record N: …").
- [x] `ListSearchText` in-record search kept from MDView (`window.find`);
      **cross-record search deferred** — not cheap to do well (the index
      holds offsets, not text). Phase 5 measurement: a full-text walk of
      185k records is the 5.9 s "parse all" row — too slow to do on every
      search keypress, so it stays deferred.
- [x] Large-file behaviour: index-only until a record is viewed (D2, from
      Phase 2); only the current record is parsed per serve. Measured in
      Phase 5 (see the performance table): ~110 ms to open 100 MB, ~60 µs
      per navigation.
- [x] Auto-refresh on file change (the ported `watch.rs`) re-serves the
      same URL, so the position is preserved (clamped if the file shrank).

**Acceptance:** comfortable navigation of a 100 MB export; no UI freezes;
position indicator correct after refresh — code complete and unit-tested;
in-Lister verification happens on Windows with the next build.

## Phase 5 — Compatibility, testing, release

**Branch:** `release/1.0`
**Goal:** v1.0.

- [x] MARC-8 → Unicode conversion: hand-generated table (no new
      dependency) from the LC code tables as vendored by pymarc; all
      single-byte scripts convert (Basic/Extended Latin, Hebrew, Arabic
      incl. Extended, Cyrillic incl. Extended, Greek, subscripts,
      superscripts, Greek symbols). EACC (East Asian) content is counted
      as unmapped, shown as U+FFFD with a visible notice — the raw view
      always shows the original bytes. Diacritics come out decomposed
      (MARC-8 combining marks precede their base; base-then-mark is
      Unicode canonical order, and there is no normalisation crate by
      design). Decision recorded in mdview-code-reuse.md §7b.
- [x] UTF-8 edge cases; encoding-declaration mismatches (leader says `a`
      but bytes aren't UTF-8 → warning).
- [x] Malformed/incomplete/oversized corpus tests; extended fuzzing
      (Phase 3/4 corpus tests + real-world records + the
      every-table-entry decoder sanity test).
- [x] Performance numbers (below), recorded via `examples/perf.rs`.
- [x] Packaging polish; release zip via `.github/workflows/release.yml`
      (a `v*` tag builds, tests, packages with build.ps1 and attaches the
      zip to a GitHub release; the source is the repository itself, MPL
      §3.1).
- [x] User documentation: README (install, supported formats and
      limitations, troubleshooting incl. the WebView2 blank-window case).
- [x] MPL-2.0 notice audit (mdview-code-reuse.md §7; one missing header
      line fixed in src/lib.rs).

### Performance (architecture §10)

`cargo run --release --example perf` — synthetic 100 MB corpus, 185,522
records (~565 B each), release build, measured on the development
sandbox (a shared Linux VM; the file is in the OS cache after the first
read; absolute numbers will be faster on the reference Windows machine,
the ratios are what matter):

| Stage | Cost | Notes |
|---|---|---|
| 1. `fs::read` | 23–94 ms | the disk read (warm vs first read); not under our control |
| 2. `RecordIndex::build` | 12–14 ms (~8 GB/s) | the pass-1 leader walk, what **opening** the file costs |
| 3. parse + render 1 record | ~60 µs | **parse/render only**, NOT the complete navigation (parse ~18 µs, render ~45 µs, ~7 kB page) |
| 4. complete serve path (1.0, per navigation) | ~26 ms warm | read + index + parse + render — what 1.0 pays on **every** record navigation and reload |
| 5. cached navigation | ~32 µs | metadata check + parse + render, with read + index paid once per open |
| upper bound: parse + render all | 5.9 s | never done by the viewer (one record per serve) |

Reading the table: in 1.0 every Shift+N / Shift+P re-reads and re-indexes
the whole file (~26 ms warm on this machine for 100 MB — more on a cold
cache or slower disk), which stage 3 alone never showed. A per-viewer
cache of the file bytes and record index (stage 5) cuts that to ~32 µs:
roughly 800× less, and it removes a full-file allocation per navigation.
The cache decision and its rules are recorded with the cache change.

Not measured here — and never implied by these numbers: WebView2
initialisation, page navigation and first paint. Those only exist on the
Windows host; if preview latency ever matters, measure them there before
touching the parser.

## Risk register

| Risk | Mitigation |
|---|---|
| Real-world MARC is dirtier than fixtures | D3 leniency; gather problem records early; fuzzing |
| `NavigateToString` 2 MB cap on big renders | D1 virtual-URL serving; lazy per-record pages |
| WebView2 init dominates preview latency | stage-separated measurement before optimizing anything |
| Blind rename breaks host/API names | rename inventory + do-not-rename list (mdview-code-reuse.md §5–6) |
| Upstream drift makes cherry-picks painful | keep Phase 1 renames mechanical and well-committed |

## Review gates

One focused assignment per phase; after each phase: inspect diff, review
architecture decisions, run stated tests, verify acceptance checklist, merge
to `main`, start next phase from updated `main`. An agent never starts the
next phase without review of the current one.

## Immediate next steps

1. ~~Create the `marc-lister` GitHub repository~~ — done:
   https://github.com/Rol3333/marc-lister (Phase 0 scaffold pushed as the
   initial commit).
2. Record MDView's history: the local repository fetches
   `rweijnen/MDView` as `upstream` and links its history with a
   tree-preserving merge (`-s ours`, see architecture §12) — no force-push
   needed.
3. Push `main` (upload-artifact fixes + resolved-decisions docs) and the
   `bootstrap/independent-plugin` branch (the Phase 1 transformation).
4. On a Windows machine: build, install into Double Commander, run the
   Phase 1 acceptance checklist above.
5. Merge the branch into `main` after the checklist passes; start Phase 2
   (ISO2709 parser) from the updated `main`.
