//! # MARC Lister — WLX Lister plugin for MARC21 records
//!
//! Displays MARC21 bibliographic records stored in binary ISO2709 `.mrc`
//! files inside the Double Commander / Total Commander Lister (F3) window.
//!
//! Derived from MDView <https://github.com/rweijnen/MDView> (MPL-2.0).
//! Architecture: [docs/architecture.md](../docs/architecture.md).
//!
//! ## Module map
//!
//! | Layer | Modules | May depend on |
//! |---|---|---|
//! | WLX plugin interface | this file | viewer, files, settings, shortcuts |
//! | WebView2 host | `viewer`, `vpath`, `clipboard`, `contextmenu`, `dark_menu`, `droptarget`, `fonts`, `history`, `linkstatus`, `messages`, `watch`, `zone` | Win32, WebView2 |
//! | Format layer | `links`, `files` | host layer |
//! | MARC parser | `marc` | **std only** |
//! | HTML renderer | `html` | **`marc` only** |
//! | Configuration | `settings`, `settings_page` | std, Win32 |
//!
//! The parser and renderer are deliberately buildable and testable on any
//! OS (the Win32/WebView2 dependencies in `Cargo.toml` are `cfg(windows)`
//! gated). CI enforces this: see `.github/workflows/ci.yml`.
//!
//! ## Phase 0 scaffold
//!
//! The modules below are placeholders. Phase 1 (branch
//! `bootstrap/independent-plugin`) fills the host layer from MDView and
//! adds the WLX exports adapted from MDView's `src/lib.rs`:
//!
//! * `ListSetDefaultParams` — locate `marc-lister.ini` next to the host's
//!   ini (MDView issue #34 behaviour).
//! * `ListGetDetectString` — returns `EXT="MRC"`.
//! * `ListLoad` / `ListLoadW` — check dark-mode flag, verify the file is
//!   readable, create the viewer window.
//! * `ListCloseWindow`, `ListSearchText(W)`, `ListSendCommand`
//!   (copy / select-all), `ListPrint(W)`.
//!
//! MDView does not export `ListLoadNext`; next/previous-file navigation is
//! handled by the page forwarding N/P keys to the host (see `shortcuts`).
//! MARC Lister keeps that model and adds in-page record navigation.

#![allow(dead_code)] // scaffold: placeholders are filled in Phase 1+

// -- WebView2 host layer (adapted from MDView in Phase 1) --------------
pub mod viewer;

pub mod clipboard;
pub mod contextmenu;
pub mod dark_menu;
pub mod droptarget;
pub mod fonts;
pub mod history;
pub mod linkstatus;
pub mod messages;
pub mod vpath;
pub mod watch;
pub mod zone;

// -- File and link handling (adapted from MDView in Phase 1) ----------
pub mod files;
pub mod links;

// -- Configuration (adapted from MDView in Phase 1) -------------------
pub mod settings;
pub mod settings_page;
pub mod shortcuts;

// -- Platform-independent MARC parser (new, Phase 2) ------------------
pub mod marc;

// -- Platform-independent MARC→HTML renderer (new, Phase 3) -----------
pub mod html;
