# MDView Code Reuse and Provenance

**Status:** Phase 0 deliverable · December 2026
**Upstream:** [MDView](https://github.com/rweijnen/MDView) by Remko Weijnen,
MPL-2.0, inspected at `main` (v1.0.2).

---

## 1. Relationship to MDView

MARC Lister is an **independent fork with preserved history**, not a
patch-set:

* the repository starts as `git clone` of MDView (remotes: `origin` =
  marc-lister, `upstream` = MDView);
* MDView remains a separate, living project; upstream changes are reviewed
  and selectively cherry-picked, never merged wholesale;
* both plugins must remain installable side by side (separate DLL, ini,
  registry key, WebView2 profile, window class).

## 2. What was inspected (and what wasn't)

Inspected directly (via upstream raw files): `README.md`, `Cargo.toml`,
`pluginst.inf`, `LICENSE`, `src/` listing, `src/lib.rs` (WLX exports),
`src/settings.rs` (ini/registry/UDF), `src/shortcuts.rs` (key forwarding),
`src/markdown.rs` (page scaffolding), `src/viewer.rs` (navigation/serving
paths).

⚠ **Not yet inspected:** the interiors of the modules marked ⚠ below, plus
`main.rs`, `build.rs`, `build.ps1`, `.github/workflows/`, `tests/`. Their
roles are inferred from names, README and call sites seen in the inspected
files. **Phase 1 begins with a confirmation pass over the local clone** —
read every file before moving/renaming it; this document is then updated
with the confirmed dispositions.

## 3. File-by-file disposition

Disposition key: **Keep** (copy, rename identity strings only) · **Adapt**
(keep the structure, change format-specific logic) · **Remove** ·
**Replace** (new file takes over the responsibility).

| MDView file | Purpose | Disposition | Notes |
|---|---|---|---|
| `src/lib.rs` | WLX exports: `ListSetDefaultParams`, `ListGetDetectString`, `ListLoad(W)`, `ListCloseWindow`, `ListSearchText(W)`, `ListSendCommand`, `ListPrint(W)` | **Adapt** | detection → `EXT="MRC"`; ini name; dark-mode flag stays; no `ListLoadNext` upstream — keep it that way (architecture D5) |
| `src/viewer.rs` | WebView2 host: window, env/controller, virtual-URL navigation, `WebResourceRequested` serving, `execute_script_sync` | **Adapt** | keep serving mechanism (architecture D1); window class rename; content source moves from `markdown` to `html` |
| `src/markdown.rs` | 1347 lines: markdown rendering **plus** generic page shell (zoom steps, `PageLook`, `Bar`/`PageBars`, `SETTINGS_SCRIPT`, `PANEL_SCRIPT`, `MESSAGE_SCRIPT`, `--mdview-*` CSS vars) | **Split** | markdown half (pulldown-cmark, heading anchors, link rewriting) → removed; shell half → new `src/html/templates.rs`. Markdown-only ini keys (CodeFont/CodeSize) go with it |
| `src/settings.rs` | ini `[MDView]`, registry `HKCU\Software\MDView`, WebView2 UDF `%LOCALAPPDATA%\MDView\WebView2\{host}-{elevated\|normal}` | **Adapt** | full rename per architecture §6; keep per-host UDF scheme; review which keys survive (open question 3) |
| `src/shortcuts.rs` | shortcut tables (plugin/standalone), `lister_key` N/P/digit forwarding allowlist | **Adapt** | add record-navigation entries (Phase 4); allowlist pattern is reused as-is |
| `src/files.rs` | file open/read ⚠ | **Adapt** | `.mrc` handling; content read stays behind zone check |
| `src/links.rs` | `is_markdown`, link handling ⚠ | **Adapt** | → `is_marc`; link opening stays for 856 URLs |
| `src/settings_page.rs` | in-page settings panel ⚠ | **Adapt** | trim markdown-only controls |
| `src/messages.rs` | window/message helpers ⚠ | **Keep** | confirm role at extraction |
| `src/history.rs` | back/forward history ⚠ | **Keep** | useful for record navigation too |
| `src/clipboard.rs` | clipboard ⚠ | **Keep** | LC_COPY path |
| `src/contextmenu.rs` | context menu ⚠ | **Keep** | add record-nav items in Phase 4 |
| `src/dark_menu.rs` | dark Win32 menus ⚠ | **Keep** | |
| `src/droptarget.rs` | COM drop target (`windows-core` `#[implement]`) ⚠ | **Keep** | same `windows-core` version as `windows` crate |
| `src/fonts.rs` | font enumeration/validation ⚠ | **Keep** | validation also guards CSS injection |
| `src/linkstatus.rs` | link status ⚠ | **Keep** | |
| `src/vpath.rs` | virtual path scheme ⚠ | **Keep** | core of D1 serving |
| `src/watch.rs` | file change watch / auto-refresh ⚠ | **Keep** | |
| `src/zone.rs` | Mark-of-the-Web checks ⚠ | **Keep** | security-relevant; confirm early |
| `src/terminal.rs` | standalone ANSI/terminal mode ⚠ | **Remove** | markdown-specific; drags in `unicode-general-category` (open question 2) |
| `src/main.rs` | standalone exe (GUI + terminal) | **Adapt** | reduced to a stub; final keep/drop is open question 1 |
| `build.rs`, `build.ps1` | winresource metadata; packaging/renames | **Adapt** | Phase 1: port with `marc-lister` output names; zip layout for TC/DC |
| `pluginst.inf` | TC auto-install | **Adapt** | already rewritten in this scaffold |
| `.github/workflows/` | CI ⚠ | **Replace** | new minimal CI (Ubuntu tests + Windows build) already in scaffold; port useful bits later |
| `assets/` | README screenshots | **Remove** | new screenshots when there is something to show |
| `tests/` ⚠ | upstream tests | **Review** | port tests belonging to kept modules; markdown tests go |

## 4. Dependency disposition

| Crate | In MDView because | MARC Lister |
|---|---|---|
| `pulldown-cmark` | markdown | **remove** |
| `unicode-general-category` | terminal/wrapping ⚠ | **remove** (confirm no kept module imports it) |
| `windows` (0.61, feature list) | host layer | **keep**, moved under `cfg(windows)` |
| `webview2-com` (0.38) | WebView2 | **keep**, cfg-gated |
| `windows-core` (0.61) | `#[implement]` drop target | **keep**, cfg-gated |
| `widestring` | wide-string paths | **keep**, cfg-gated |
| `mime_guess` | virtual-file serving | **keep** (review once vpath is confirmed) |
| `winresource` (build-dep) | DLL/exe metadata | **re-add in Phase 1** with ported `build.rs` |

New dependencies: **none**. The parser and renderer are std-only; the
scaffold's `Cargo.toml` documents this and CI enforces it.

## 5. Identity rename inventory

Exact strings to replace during Phase 1 (mechanical but must be done
per-occurrence, not blind sed — see §6):

| MDView string | MARC Lister string | Where |
|---|---|---|
| `mdview_wlx` (lib name) | `marc_lister_wlx` | `Cargo.toml` |
| `mdview.wlx64` / `mdview.wlx` | `marc-lister.wlx64` / `marc-lister.wlx` | packaging, `pluginst.inf` |
| `mdview.ini` / section `[MDView]` | `marc-lister.ini` / `[MARCLister]` | `lib.rs`, `settings.rs` |
| `HKCU\Software\MDView` | `HKCU\Software\MarcLister` | `settings.rs` |
| `MDVIEW_DEBUG` | `MARC_LISTER_DEBUG` ⚠ confirm exact name at extraction | logging module |
| `mdview_debug.log` | `marc-lister-debug.log` | logging module |
| `%LOCALAPPDATA%\MDView\WebView2` | `%LOCALAPPDATA%\MarcLister\WebView2` | `settings.rs` |
| `EXT="MD" \| EXT="MARKDOWN"` | `EXT="MRC"` | `lib.rs` |
| `--mdview-*` CSS variables | `--marc-lister-*` | page shell (→ `html/templates.rs`) |
| window class in `RegisterClass` ⚠ | new `MARC_LISTER_*` class | `viewer.rs` |
| `defaultdir=mdview` | `defaultdir=marc-lister` | `pluginst.inf` |
| `is_markdown` | `is_marc` | `links.rs` |
| `mdview` URLs/scheme in `vpath.rs` ⚠ | `marc-lister` scheme | `vpath.rs` |

## 6. Do-not-rename list

Blind replacement of `mdview`/`MDView` would break things. Do **not**
touch:

* Win32 / WebView2 API identifiers (`CreateCoreWebView2EnvironmentWithOptions`
  etc.) and `windows`-crate paths;
* WLX interface names and constants (`ListLoad`, `LCP_DARKMODE`,
  `LISTPLUGIN_OK`, `LC_COPY`, `LCS_*` …);
* host-provided strings (e.g. TC's `lsplugin.ini` path passed to
  `ListSetDefaultParams`);
* MDView's GitHub URLs in provenance comments and licence headers — those
  must keep pointing at upstream;
* MDView issue references in comments (`#34`, `#55`, …) — they document
  *why* code exists; keep them and add a MARC Lister note if the reason
  changes.

## 7. MPL-2.0 compliance

MPL-2.0 obligations for this fork:

1. **§3.1 source availability** — satisfied: the complete source is
   published in the public `marc-lister` repository (keep it that way,
   including for release tags).
2. **§3.4 notices** — every file kept from MDView retains its original
   copyright/licence header; modified files additionally note modification,
   e.g. `// Modified for MARC Lister (marc-lister), <year>`.
3. **§3.5 modified files** — the table in §3 of this document is the
   modification record; update it as dispositions change.
4. **§3.6/§4 larger work** — new files (`src/marc/*`, `src/html/*`, docs)
   are part of the same MPL-2.0 project; no licence mixing.
5. `LICENSE` (MPL-2.0 text) is copied unchanged into the repository.
6. README attribution to MDView is in place.

Preserved git history doubles as provenance evidence for which lines
originated upstream.

## 8. Phase 1 extraction order

On branch `bootstrap/independent-plugin`:

1. Confirmation pass: read every ⚠ file in the local clone; update §3.
2. Identity renames from §5 — file by file, commit per group (rename
   inventory in the commit message).
3. Remove `terminal.rs`, markdown half of `markdown.rs`; move the shell half
   to `src/html/templates.rs` (structure only at this point).
4. Port `build.rs`/`build.ps1` with new output names; re-add `winresource`.
5. Align this scaffold's files (Cargo.toml, CI, pluginst.inf, placeholders)
   with the clone — the scaffold is the target layout, the clone is the
   starting point.
6. Placeholder page for `.mrc`; coexistence smoke test against installed
   MDView.
7. Merge to `main` after the Phase 1 acceptance checklist
   (docs/development-roadmap.md) passes.
