//! MARC Lister standalone viewer (optional deliverable).
//!
//! MDView ships a standalone exe with terminal and GUI modes. For MARC
//! Lister the standalone exe is **deferred and may be dropped entirely** —
//! see docs/architecture.md §12 (open questions). The bin target exists so
//! the packaging pipeline has a stable name to hold on to.

fn main() {
    eprintln!(
        "MARC Lister standalone viewer is not implemented yet. \
         The Double Commander / Total Commander plugin is the primary \
         deliverable; see docs/architecture.md §12."
    );
}
