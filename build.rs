//! Windows resource metadata for the plugin DLL.
//!
//! Derived from MDView's build.rs (https://github.com/rweijnen/MDView,
//! MPL-2.0). Compiles only when targeting Windows; when the resource
//! compiler is unavailable (e.g. cross-`cargo check` from Linux) the failure
//! is a warning, not a build error.
// Modified for MARC Lister (https://github.com/Rol3333/marc-lister), 2026.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();

        // Version from Cargo.toml
        let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
        let version_parts: Vec<&str> = version.split('.').collect();
        let major = version_parts.first().unwrap_or(&"0");
        let minor = version_parts.get(1).unwrap_or(&"0");
        let patch = version_parts.get(2).unwrap_or(&"0");

        res.set("FileDescription", "MARC Lister - MARC21 record viewer")
            .set("ProductName", "MARC Lister")
            .set("CompanyName", "Rol3333")
            .set(
                "LegalCopyright",
                "Copyright 2026 Rol3333 - Mozilla Public License 2.0. Derived from MDView by Remko Weijnen.",
            )
            .set("OriginalFilename", "marc_lister_wlx.dll")
            .set("FileVersion", &format!("{}.{}.{}.0", major, minor, patch))
            .set(
                "ProductVersion",
                &format!("{}.{}.{}.0", major, minor, patch),
            );

        // Add icon if it exists (no icon ships yet; MDView's icon is their artwork)
        if std::path::Path::new("assets/marc-lister.ico").exists() {
            res.set_icon("assets/marc-lister.ico");
        }

        // Add manifest for modern visual styles and DPI awareness
        if std::path::Path::new("assets/marc-lister.manifest").exists() {
            res.set_manifest_file("assets/marc-lister.manifest");
        }

        if let Err(e) = res.compile() {
            eprintln!("cargo:warning=Failed to compile Windows resource: {}", e);
        }
    }
}
