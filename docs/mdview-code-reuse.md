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

## 2. What was inspected

**Complete** (December 2026): all 21 `src/*.rs` files of MDView `main`
(13,210 lines), `Cargo.toml`, `Cargo.lock`, `build.rs`, `build.ps1`,
`pluginst.inf`, `assets/` (manifest, icons), `.github/workflows/`, `tests/`,
`README.md`, `CHANGELOG.md`, `LICENSE`. Phase 1 was executed against the
full source; the dispositions below are confirmed, not inferred.

## 3. File-by-file disposition

Disposition key: **Keep** (copy, rename identity strings only) · **Adapt**
(keep the structure, change format-specific logic) · **Remove** ·
**Replace** (new file takes over the responsibility).

| MDView file | Purpose | Disposition | Notes |
|---|---|---|---|
| `src/lib.rs` | WLX exports: `ListSetDefaultParams`, `ListGetDetectString`, `ListLoad(W)`, `ListCloseWindow`, `ListSearchText(W)`, `ListSendCommand`, `ListPrint(W)` | **Adapt** | detection → `EXT="MRC"`; ini name; dark-mode flag stays; no `ListLoadNext` upstream — keep it that way (architecture D5) |
| `src/viewer.rs` | WebView2 host: window, env/controller, virtual-URL navigation, `WebResourceRequested` serving, `execute_script_sync` | **Adapt** | keep serving mechanism (architecture D1); window class rename; content source moves from `markdown` to `html` |
| `src/markdown.rs` | 2234 lines: markdown rendering **plus** generic page shell (zoom steps, `PageLook`, `Bar`/`PageBars`, `SETTINGS_SCRIPT`, `PANEL_SCRIPT`, `MESSAGE_SCRIPT`, `--mdview-*` CSS vars) | **Split — done** | markdown half (pulldown-cmark rendering, heading anchors, link rewriting, plain-text export) removed; shell half → `src/html/templates.rs` with the remote-images/network-bars machinery also removed (resolved decision 3) |
| `src/settings.rs` | ini `[MDView]`, registry `HKCU\Software\MDView`, WebView2 UDF `%LOCALAPPDATA%\MDView\WebView2\{host}-{elevated\|normal}` | **Adapt — done** | ini → `marc-lister.ini` `[MARC Lister]`; registry store removed (no standalone); UDF → `%LOCALAPPDATA%\MarcLister\WebView2\...`; keys trimmed per resolved decision 3; `FontSettings` moved to `html::templates` (cross-platform) |
| `src/shortcuts.rs` | shortcut tables (plugin/standalone), `lister_key` N/P/digit forwarding allowlist | **Adapt** | add record-navigation entries (Phase 4); allowlist pattern is reused as-is |
| `src/files.rs` | file open/read ⚠ | **Adapt** | `.mrc` handling; content read stays behind zone check |
| `src/links.rs` | `is_markdown`, link handling ⚠ | **Adapt** | → `is_marc`; link opening stays for 856 URLs |
| `src/settings_page.rs` | in-page settings panel ⚠ | **Adapt** | trim markdown-only controls |
| `src/messages.rs` | window/message helpers ⚠ | **Keep** | confirm role at extraction |
| `src/history.rs` | back/forward history ⚠ | **Keep** | useful for record navigation too |
| `src/clipboard.rs` | clipboard ⚠ | **Keep** | LC_COPY path |
| `src/contextmenu.rs` | context menu ⚠ | **Keep** | add record-nav items in Phase 4 |
| `src/dark_menu.rs` | dark Win32 menus | **Remove — done** | standalone-viewer-only (MDView's plugin `lib.rs` never declared it); discovered during integration |
| `src/droptarget.rs` | COM drop target (`#[implement]`) | **Remove — done** | standalone-viewer-only (the plugin refuses drops, MDView #71); removing it also removed the `windows-core` dependency |
| `src/fonts.rs` | font enumeration/validation ⚠ | **Keep** | validation also guards CSS injection |
| `src/linkstatus.rs` | link status ⚠ | **Keep** | |
| `src/vpath.rs` | virtual path scheme (origin `https://mdview.example`) | **Keep — done** | core of D1 serving; origin renamed to `https://marc-lister.example` (incl. `unc.`/`drive-x.` subdomains) |
| `src/watch.rs` | file change watch / auto-refresh ⚠ | **Keep** | |
| `src/zone.rs` | Mark-of-the-Web checks ⚠ | **Keep** | security-relevant; confirm early |
| `src/terminal.rs` | standalone ANSI/terminal mode | **Remove — done** | markdown-specific; `unicode-general-category` dependency removed with it (resolved decision 2) |
| `src/main.rs` | standalone exe (GUI + terminal, 3488 lines) | **Remove — done** | resolved decision 1: plugin first; `[[bin]]` target dropped |
| `build.rs`, `build.ps1` | winresource metadata; packaging/renames | **Adapt — done** | ported with `marc-lister` output names; exe/ARM64 packaging removed; zip `MARC-Lister-v{version}.zip` |
| `pluginst.inf` | TC auto-install | **Adapt** | already rewritten in this scaffold |
| `.github/workflows/` | CI (GUI/security checks, on request/before release) | **Replace — done** | new CI: Ubuntu parser/renderer tests + layer grep guard; Windows tests + x64 build |
| `assets/` | screenshots, poster, `mdview.ico`, `mdview.manifest` | **Adapt — done** | screenshots/poster removed; `marc-lister.manifest` adapted (DPI/common-controls); MDView's icon intentionally not carried over (their artwork); `build.rs` embeds an icon only if `assets/marc-lister.ico` appears |
| `tests/` | upstream tests | **Replace — done** | MARC Lister ships `tests/fixture_sanity.rs` + synthetic ISO2709 fixtures; module unit tests were ported with the modules that own them |

## 4. Dependency disposition

| Crate | In MDView because | MARC Lister |
|---|---|---|
| `pulldown-cmark` | markdown | **removed** (with `markdown.rs`'s rendering half) |
| `unicode-general-category` | terminal wrapping | **removed** (used only by `markdown.rs`/`terminal.rs`, both gone) |
| `windows` (0.61, feature list) | host layer | **kept**, under `cfg(windows)` |
| `webview2-com` (0.38) | WebView2 | **kept**, cfg-gated |
| `windows-core` (0.61) | `#[implement]` drop target | **removed** (the drop target was standalone-only) |
| `widestring` | wide-string paths | **kept**, cfg-gated |
| `mime_guess` | content types for served sub-resources | **removed** (MARC pages load no sub-resources; unknown virtual files are served as `application/octet-stream`) |
| `winresource` (build-dep) | DLL metadata | **kept** with ported `build.rs` |

New dependencies: **none**. The parser and renderer are std-only; CI
enforces it.

## 5. Identity rename inventory

Renames applied during Phase 1 (done per occurrence, never blind sed — see
§6 for what was deliberately left alone):

| MDView string | MARC Lister string | Where |
|---|---|---|
| `mdview_wlx` (lib name) | `marc_lister_wlx` | `Cargo.toml` |
| `mdview.wlx64` / `mdview.wlx` | `marc-lister.wlx64` / `marc-lister.wlx` | packaging, `pluginst.inf` |
| `mdview.ini` / section `[MDView]` | `marc-lister.ini` / `[MARC Lister]` | `lib.rs`, `settings.rs` |
| `MDVIEW_DEBUG` | `MARC_LISTER_DEBUG` | `viewer.rs` (log_debug) |
| `mdview_debug.log` | `marc-lister-debug.log` | `viewer.rs` |
| `%LOCALAPPDATA%\MDView\WebView2` | `%LOCALAPPDATA%\MarcLister\WebView2` | `settings.rs` |
| `EXT="MD" \| EXT="MARKDOWN"` | `EXT="MRC"` | `lib.rs` |
| `MDViewWebView2Host` (window class) | `MarcListerWebView2Host` | `viewer.rs` |
| `WM_MDVIEW_LINK/_NETWORK/_MENU` | `WM_MARCLISTER_LINK/_MENU` | `viewer.rs` |
| `mdview.example` (+ `unc.`/`drive-x.`) | `marc-lister.example` (+ same) | `vpath.rs`, page CSP, tests |
| `--mdview-*` / `mdview-*` / `__mdview*` | `--marc-lister-*` / `marc-lister-*` / `__marcLister*` | `html/templates.rs` |
| `defaultdir=mdview` | `defaultdir=marc-lister` | `pluginst.inf` |
| `is_markdown` / `LinkAction::OpenMarkdown` | `is_marc` / `LinkAction::OpenMarc` | `links.rs`, `droptarget.rs`, `linkstatus.rs` |
| `resolve_virtual_mdview_url` | `resolve_virtual_url` | `viewer.rs` |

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

## 7b. Phase 5 decision: MARC-8 conversion

Decision (recorded per the roadmap): **hand-generated table, no new
dependency.** `src/marc/marc8.rs` + the generated `src/marc/marc8_table.rs`
implement the MARC-8 G0/G1 state machine with the mapping data from the
Library of Congress MARC-8 code tables (US government work, public domain),
as vendored by pymarc (BSD-2-Clause) — regenerated by
`scripts/gen_marc8_table.py`. A maintained conversion crate was not adopted:
the parser must stay std-only (architecture §3), and the LC data is public
domain, so the table is ours to carry. All single-byte scripts convert;
EACC (CJK) is not carried and is shown as replacement characters with a
visible warning and the raw view as fallback.

## 8. Phase 1 extraction order — executed

On branch `bootstrap/independent-plugin` (December 2026):

1. ✅ Confirmation pass: every MDView file read; §2–§4 updated with confirmed
   dispositions.
2. ✅ Identity renames from §5 (per occurrence, respecting §6).
3. ✅ Removed `terminal.rs`, `main.rs`, the markdown half of `markdown.rs`;
   the shell half moved to `src/html/templates.rs` (remote-images and
   network-bars machinery removed with it).
4. ✅ Ported `build.rs`/`build.ps1`; `winresource` kept; manifest adapted.
5. ✅ Placeholder page for `.mrc` (`html::render::placeholder_page_html`)
   with leader sanity check and clear non-MARC notice.
6. ⬜ Windows runtime verification (install in Double Commander, coexistence
   smoke test against installed MDView) — requires a Windows machine; see the
   Phase 1 acceptance checklist in docs/development-roadmap.md.
7. ⬜ Merge to `main` after that checklist passes.
