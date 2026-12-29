//! WebView2 host: window creation, environment/controller lifecycle and
//! page navigation for the Lister viewer.
//!
//! Placeholder: adapt from MDView `src/viewer.rs` in Phase 1 (MPL-2.0).
//! Disposition and notes: see docs/mdview-code-reuse.md.
//!
//! ## What MARC Lister keeps from MDView's viewer
//!
//! * WebView2 environment creation with a **separate user-data folder**
//!   (`%LOCALAPPDATA%\MarcLister\WebView2\{host}-{elevated|normal}` — the
//!   per-host subfolder scheme is MDView's and is worth keeping).
//! * The **virtual-URL navigation path**: the viewer computes a virtual URL
//!   for the loaded file and calls `Navigate`; a `WebResourceRequested`
//!   handler serves the generated HTML from an in-memory stream
//!   (`SHCreateMemStream`). This avoids `NavigateToString`, which is
//!   capped at ~2 MB — too small for multi-record `.mrc` renderings.
//! * `NavigateToString` only for small generated pages (placeholder in
//!   Phase 1, error pages later).
//! * Initialization timeout, `execute_script_sync` with timeout, window
//!   sizing/parenting to the Lister window, dark-mode detection.
//!
//! ## What MARC Lister changes
//!
//! * The served content is produced by `crate::html` from `crate::marc`
//!   output instead of `crate::markdown`.
//! * Multi-record files: the viewer holds a record index (offsets into the
//!   file buffer) and re-serves the page when the user navigates records —
//!   see docs/architecture.md §8.
//! * Parse failures render an error page with a raw-bytes fallback instead
//!   of failing silently — see docs/architecture.md §9.
