//! Platform-independent MARC → HTML rendering.
//!
//! Rules (docs/architecture.md §3):
//!
//! * `std` only plus `crate::marc` — no file I/O, no Win32, no WebView2, no
//!   Double Commander types. CI enforces this by building and testing this
//!   module on Ubuntu and by rejecting `windows::`/`webview2` imports.
//!
//! * [`templates`] is the page shell (colours, fonts, zoom, bars, panels and
//!   the page script), adapted from MDView's `src/markdown.rs`; it defines
//!   the cross-platform [`templates::FontSettings`] that the Windows-side
//!   `settings` module reads and writes.
//!
//! * [`render`] turns parsed records into HTML body fragments. Phase 1
//!   ships a placeholder page; Phase 3 renders formatted records.

pub mod render;
pub mod templates;

pub use render::{placeholder_page_html, render_record, RenderOptions};
pub use templates::{
    Bar, BarButton, BarShow, CLOSE_CHOICE, DocumentChoices, DOWNLOAD_GATE, PageLook, FontSettings,
    NOT_MARC, NO_ADDRESS,
};
