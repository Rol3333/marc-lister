//! Page shell: theme, fonts, zoom and generic page scaffolding (Phase 3).
//!
//! This module absorbs the **format-agnostic** parts of MDView's
//! `src/markdown.rs` (which despite its name is mostly page scaffolding):
//!
//! * `PageLook` / `ZOOM_STEPS` zoom stepping;
//! * the CSS-variable theme system (MDView's `--mdview-*` variables become
//!   `--marc-lister-*`) with `light` / `dark` / `auto`;
//! * `SETTINGS_SCRIPT` (in-page settings panel in a closed shadow root);
//! * `MESSAGE_SCRIPT` (in-page message boxes);
//! * `PANEL_SCRIPT` key forwarding (N/P and digit keys are forwarded to the
//!   host Lister — see `shortcuts::lister_key`).
//!
//! The markdown-specific parts (pulldown-cmark rendering, heading anchors,
//! link rewriting, markdown security bars) are **not** carried over.

/// Colour theme for the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Auto,
    Light,
    Dark,
}

/// Font and zoom configuration for the page (from `settings`).
#[derive(Debug, Clone)]
pub struct PageLook {
    pub text_font: String,
    pub text_size: u32,
    pub zoom: u32,
}

/// Wrap a rendered body fragment in the full HTML document shell.
pub fn wrap_page(title: &str, body: &str, theme: Theme, look: &PageLook) -> String {
    todo!("Phase 3")
}
