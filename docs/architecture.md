# MARC Lister — Architecture

**Status:** Phase 0 deliverable · December 2026
**Basis:** inspection of MDView `main` (README, `Cargo.toml`, `pluginst.inf`,
`src/` listing, `src/lib.rs`, `src/settings.rs`, `src/shortcuts.rs`,
`src/markdown.rs`, `src/viewer.rs` — navigation paths). Items marked ⚠ are
inferred from module names / README and must be confirmed against the local
clone during Phase 1 extraction.

---

## 1. Purpose and scope

MARC Lister is a Double Commander / Total Commander Lister (WLX) plugin that
displays MARC21 bibliographic records stored in binary ISO2709 `.mrc` files,
rendered as readable HTML in a WebView2 host.

**In scope:** `.mrc` (binary ISO2709, MARC21), UTF-8 records from the start,
MARC-8 in Phase 5, multi-record files, light/dark themes.

**Out of scope (for v1.0):** editing records, MARCXML / text-format MARC,
non-bibliographic MARC flavours, remote catalogue access.

## 2. Component overview

```
                 Double Commander / Total Commander
                                │  WLX interface (ListLoad, ListSearchText, …)
                                ▼
┌───────────────────────────── src/lib.rs ─────────────────────────────┐
│  plugin interface: detection (EXT="MRC"), viewer lifecycle, search,  │
│  copy/select-all, print, dark-mode flag                              │
└──────┬───────────────────────────────────────────────────┬──────────┘
       ▼                                                   ▼
┌─ host layer ─────────────────────┐        ┌─ configuration ──────────┐
│  viewer.rs     WebView2 window   │        │  settings.rs             │
│  vpath.rs      virtual URLs      │        │   marc-lister.ini        │
│  messages, clipboard, menus,     │        │   HKCU\Software\MarcLister│
│  fonts, history, watch, zone ⚠   │        │   WebView2 user-data dir │
└──────┬───────────────────────────┘        └──────────────────────────┘
       │ file bytes                    ▲
       ▼                               │ parsed records / render options
┌─ marc/ (Phase 2) ─────────┐   ┌──────┴── html/ (Phase 3) ───────┐
│  ISO2709 → MarcRecord     │──▶│  MarcRecord → HTML body        │
│  std-only, lenient,       │   │  templates: theme/zoom/shell   │
│  keeps raw bytes          │   │  depends on marc/ only         │
└───────────────────────────┘   └────────────────────────────────┘
       ▲
       └── tests/fixtures/*.mrc (synthetic, verified)
```

## 3. Layer rules

| Layer | Modules | May depend on | Must NOT depend on |
|---|---|---|---|
| WLX interface | `lib` | viewer, files, settings, shortcuts | parser/renderer internals |
| WebView2 host | `viewer`, `vpath`, `clipboard`, `contextmenu`, `dark_menu`, `droptarget`, `fonts`, `history`, `linkstatus`, `messages`, `watch`, `zone` | Win32, WebView2 | `marc`, `html` internals |
| File/link handling | `files`, `links` | host layer | — |
| MARC parser | `marc` | **std only** | Win32, WebView2, DC |
| HTML renderer | `html` | `marc`, std | Win32, WebView2, DC, file I/O |
| Configuration | `settings`, `settings_page` | std, Win32 | MDView names/paths |

**Enforcement (not just convention):**

1. Win32/WebView2 dependencies in `Cargo.toml` are `cfg(windows)`-gated, so
   `cargo test` builds the parser and renderer on Linux.
2. CI runs `cargo test` on Ubuntu.
3. CI greps `src/marc` and `src/html` for `windows::` / `webview2` imports
   and fails the build if found.

The host layer talks to the format layer through two narrow calls:
`marc::…::parse(bytes)` and `html::…::render(record, options)`. This is what
makes the presentation engine replaceable later without touching parsing.

## 4. Repository layout

The layout extends the initial sketch with MDView's host-layer modules
rather than collapsing them into `viewer.rs` — MDView's separation is sound,
and merging would create 2000+ line files and noisy diffs against upstream.

```
marc-lister/
├── .github/workflows/ci.yml     Ubuntu tests + Windows x64 build
├── docs/                        Phase 0 deliverables (this file et al.)
├── src/
│   ├── lib.rs                   WLX plugin interface        (Phase 1)
│   ├── main.rs                  optional standalone viewer  (deferred ⚠)
│   ├── viewer.rs                WebView2 host               (Phase 1)
│   ├── files.rs                 file access + .mrc detect   (Phase 1)
│   ├── links.rs                 link handling, is_marc      (Phase 1)
│   ├── settings.rs              ini/registry/UDF            (Phase 1)
│   ├── settings_page.rs         in-page settings panel      (Phase 1)
│   ├── shortcuts.rs             key tables + Lister forward (Phase 1)
│   ├── messages.rs, history.rs, clipboard.rs, contextmenu.rs,
│   ├── dark_menu.rs, droptarget.rs, fonts.rs, linkstatus.rs,
│   ├── vpath.rs, watch.rs, zone.rs        host utilities ⚠  (Phase 1)
│   ├── marc/                    ISO2709 parser — NEW        (Phase 2)
│   │   ├── mod.rs               re-exports, layer rules
│   │   ├── record.rs            Leader, MarcRecord, MarcFile, errors
│   │   ├── directory.rs         directory entries (entry map aware)
│   │   ├── fields.rs            Field / ControlField / DataField / Subfield
│   │   └── encoding.rs          leader/09 → Utf8 | Marc8 | Unknown
│   └── html/                    renderer — NEW              (Phase 3)
│       ├── mod.rs               re-exports, layer rules
│       ├── render.rs            record → HTML body fragment
│       └── templates.rs         page shell (theme, zoom, scripts)
├── tests/
│   ├── fixture_sanity.rs        fixture structure checks (no parser)
│   └── fixtures/                synthetic .mrc + generator + README
├── Cargo.toml                   deps cfg(windows)-gated; rlib for tests
├── build.rs                     placeholder → winresource in Phase 1
├── pluginst.inf                 TC auto-install metadata
└── README.md
```

## 5. Module reference

| Module | Responsibility | Origin | Phase |
|---|---|---|---|
| `lib` | WLX exports: detect string, load/close, search, commands, print | MDView `lib.rs`, adapted | 1 |
| `viewer` | WebView2 env/controller, window lifecycle, navigation | MDView `viewer.rs`, adapted | 1 |
| `vpath` | virtual URL scheme, in-memory serving via `WebResourceRequested` | MDView `vpath.rs` ⚠ | 1 |
| `settings` | ini (plugin) / registry (standalone) / user-data folder | MDView `settings.rs`, adapted | 1 |
| `settings_page` | in-page settings UI (shadow root) | MDView, adapted | 1 |
| `shortcuts` | shortcut tables, `lister_key` forwarding allowlist | MDView `shortcuts.rs`, adapted | 1 |
| `files`, `links` | file open/read; extension + link checks | MDView, adapted | 1 |
| `messages`, `history`, `clipboard`, `contextmenu`, `dark_menu`, `droptarget`, `fonts`, `linkstatus`, `watch`, `zone` | host utilities ⚠ | MDView, adapted | 1 |
| `marc` | ISO2709 → structured records | **new** | 2 |
| `html` | records → safe HTML | **new** (shell from MDView `markdown.rs`) | 3 |

## 6. Application identity and coexistence

Everything MDView-named gets a MARC Lister equivalent. Coexistence with an
installed MDView (DLL, settings, WebView2 profile) is a Phase 1 acceptance
criterion.

| Artifact | MDView | MARC Lister |
|---|---|---|
| GitHub repository | `rweijnen/MDView` | `marc-lister` (owner TBD) |
| crate name | `mdview` | `marc-lister` |
| cdylib | `mdview_wlx.dll` → `mdview.wlx64` / `mdview.wlx` | `marc_lister_wlx.dll` → `marc-lister.wlx64` / `marc-lister.wlx` |
| standalone exe | `mdview.exe` | `marc-lister.exe` (optional, see §12) |
| plugin ini | `mdview.ini`, section `[MDView]` | `marc-lister.ini`, section `[MARCLister]` |
| registry (standalone) | `HKCU\Software\MDView` | `HKCU\Software\MarcLister` |
| debug env var | `MDVIEW_DEBUG` | `MARC_LISTER_DEBUG` ⚠ (confirm mechanics at extraction) |
| debug log | `%TEMP%\mdview_debug.log` | `%TEMP%\marc-lister-debug.log` |
| WebView2 user-data folder | `%LOCALAPPDATA%\MDView\WebView2\{host}-{elevated\|normal}` | `%LOCALAPPDATA%\MarcLister\WebView2\{host}-{elevated\|normal}` (keep the per-host subfolder scheme) |
| detection string | `EXT="MD" \| EXT="MARKDOWN"` | `EXT="MRC"` |
| window class | in `viewer.rs` (RegisterClass — confirm at extraction) | new `MARC_LISTER_*` class |
| CSS variables | `--mdview-*` | `--marc-lister-*` |
| pluginst.inf `defaultdir` | `mdview` | `marc-lister` |
| DC registration | — | manual: Options → Plugins → Listers → Add + `mrc` extension |

MDView's per-host WebView2 subfolder (`totalcmd64-elevated`,
`double_commander-normal`) is retained as-is: it prevents profile locks when
the same plugin runs under different hosts.

## 7. Key design decisions

**D1 — Serve pages through virtual URLs, not `NavigateToString`.**
MDView's normal path computes a virtual URL and serves the HTML from an
in-memory stream in a `WebResourceRequested` handler. `NavigateToString`
(2 MB cap) is only for small generated pages. MARC Lister keeps this: a
200-record file rendered to one HTML string would exceed the cap, and the
virtual-URL path also inherits MDView's CSP/sandbox headers.

**D2 — Lazy, two-pass multi-record handling.** Pass 1 scans leader lengths
to index record offsets (cheap, no parsing). Pass 2 parses and renders only
the current record. Navigation re-serves the page through D1. This makes
100 MB library exports usable and keeps per-record errors isolated.

**D3 — Lenient parser with warnings.** Real records ship with wrong leader
lengths and directory offsets. Rules: trust the record's own terminators
when they contradict the leader; repair when the evidence is unambiguous;
emit `ParseWarning` (shown in the UI) when repaired; hard-fail only when the
bytes cannot be ISO2709 at all. See roadmap Phase 2 for the taxonomy.

**D4 — Encoding is visible from day one.** `marc::Encoding` decodes
leader/09 immediately. MARC-8 records render (lossily) with a clear notice
until Phase 5 adds real conversion. Silent mojibake is the failure mode to
avoid.

**D5 — Record navigation is in-page, file navigation stays with the host.**
MDView forwards N/P and digit keys from page JS to the Lister (its
`lister_key` allowlist) and does not export `ListLoadNext`. MARC Lister
keeps that split: N/P = next/previous *file* (forwarded); proposed
Shift+N / Shift+P = next/previous *record* (handled in page JS) — final
choice in Phase 4, with on-page buttons as the mouse equivalent.

**D6 — Implement `ListSearchText`.** MDView already wires it to
`window.find` via `execute_script_sync`. Kept as-is; cross-record search is
a Phase 4 stretch goal built on the record index, not on the DOM.

**D7 — CI from Phase 1, not Phase 5.** Ubuntu job proves the layer rules
(§3); Windows job proves the plugin builds. "Windows x64 build succeeds" is
a Phase 1 acceptance criterion, so the check must be automated from then on.

**D8 — Total Commander compatibility stays.** The WLX surface is
host-agnostic; `pluginst.inf` costs nothing. DC users install manually.

**D9 — Fork with history.** The repository starts as a clone of MDView
(remotes: `origin` = marc-lister, `upstream` = MDView). Preserved history
is also the MPL-2.0 provenance trail. Useful upstream fixes are
cherry-picked after review, never merged wholesale.

## 8. Viewing pipeline (Phase 3+)

```
ListLoad(path)
  ├─ files: open read-only (readability check)
  ├─ zone ⚠: Mark-of-the-Web check (downloaded files)
  ├─ read file bytes
  ├─ marc: index records (leader scan)          [D2]
  ├─ marc: parse current record (lenient)       [D3]
  ├─ html:  render body fragment; wrap in shell [D1]
  └─ viewer: serve via virtual URL + Navigate
       ▲
       └─ record navigation: parse+render target record, re-serve
```

Placeholder page (Phase 1) replaces the marc/html steps with static HTML.

## 9. Error handling and non-MARC input

Detection is by extension, so the plugin will be opened on files that share
`.mrc` (notably mIRC scripts) and on corrupt exports.

* Wrong extension → decline (return error from `ListLoad`) so the host falls
  back to another viewer — mirrors MDView's `is_markdown` check (its #55).
* Extension right, bytes not ISO2709 → **error page** explaining what was
  found (e.g. "not an ISO2709 record: leader is not numeric"), with a
  raw-bytes/text fallback view. Never a silent blank window.
* Record-level parse failures in a multi-record file → error page for that
  record; neighbouring records remain reachable (D2 isolation).

## 10. Performance measurement

Three stages measured separately (per the development plan):

1. file read; 2. index + parse + HTML generation; 3. WebView2 init + render.

Expectation to verify: stage 3 dominates on first open (WebView2
initialization), so parser micro-optimization is not where preview latency
will be won. Measurements are recorded in Phase 4/5 with real fixtures.

## 11. Security posture (inherited from MDView)

* All record content HTML-escaped in `html::render` — record data is
  untrusted input (`.mrc` from anywhere).
* No remote content loaded into pages; 856 URLs render as plain links opened
  through the host's link handling, not in-page.
* CSP sandbox headers on served pages (MDView's `PASSIVE_FILE_HEADERS`
  pattern).
* Zone checks (⚠ confirm `zone.rs`) before rendering downloaded files.

## 12. Open questions (decide before/at Phase 1)

| # | Question | Recommendation |
|---|---|---|
| 1 | Keep the standalone exe? | Defer the decision; ship plugin-first, drop `main.rs` if nobody asks for standalone |
| 2 | Keep terminal mode (`terminal.rs`)? | Drop — markdown/ANSI specific, drags in a dependency (`unicode-general-category`) |
| 3 | Keep `settings_page` in-page settings UI in Phase 1? | Yes, but trim markdown-only keys (CodeFont/CodeSize); RemoteImages/NetworkFiles keys likely removable since MARC pages load no remote content |
| 4 | Final record-navigation keys | Shift+N / Shift+P + on-page buttons (D5); confirm no clash with DC conventions |
| 5 | Repo owner/name | `marc-lister` decided; GitHub owner TBD |
| 6 | Which host is the reference test platform | Double Commander x64 on Windows 11; TC as compatibility target |
