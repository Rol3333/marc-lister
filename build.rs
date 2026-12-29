//! Build script placeholder.
//!
//! Phase 1: port MDView's `build.rs` (winresource: version info, manifest and
//! icon for the DLL and exe) and add `winresource` to `[build-dependencies]`.
//! Until then this script intentionally does nothing.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
}
