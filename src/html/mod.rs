//! Platform-independent MARC → HTML rendering (Phase 3).
//!
//! Rules (docs/architecture.md §3):
//!
//! * depends only on `crate::marc` (plus `std`) — no file I/O, no Win32,
//!   no WebView2, no Double Commander types; CI enforces this;
//! * all record content is HTML-escaped — record data is untrusted input;
//! * receives parsed records, returns HTML strings. Page chrome (theme,
//!   fonts, zoom, security bars, settings panel) lives in
//!   [`templates`], which absorbs MDView's format-agnostic page
//!   scaffolding (see docs/mdview-code-reuse.md §3).

pub mod render;
pub mod templates;

pub use render::{render_record, RenderOptions};
pub use templates::{wrap_page, PageLook, Theme};
