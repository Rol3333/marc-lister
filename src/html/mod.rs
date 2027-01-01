//! Platform-independent MARC → HTML rendering.
//!
//! Rules (docs/architecture.md §3):
//!
//! * `std` only plus `crate::marc` — no file I/O, no Win32, no WebView2, no
//!   Double Commander types. CI enforces this by building and testing this
//!   module on Ubuntu and by rejecting Win32 / WebView2 imports.
//!
//! * [`templates`] is the page shell (colours, fonts, zoom, bars, panels and
//!   the page script), adapted from MDView's `src/markdown.rs`; it defines
//!   the cross-platform [`templates::FontSettings`] that the Windows-side
//!   `settings` module reads and writes.
//!
//! * [`render`] turns parsed records into HTML body fragments: the
//!   formatted record view ([`render::record_page`]) and the error pages
//!   ([`render::not_marc_page`], [`render::parse_error_page`]).

pub mod render;
pub mod templates;

pub use render::{RenderOptions, not_marc_page, parse_error_page, record_page, render_record};
pub use templates::{
    Bar, BarButton, BarShow, CLOSE_CHOICE, DOWNLOAD_GATE, DocumentChoices, FontSettings,
    NO_ADDRESS, NOT_MARC, PageLook,
};
