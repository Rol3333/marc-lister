//! The bytes and record index of the file one viewer is showing, kept
//! between serves (decision D10; measured in `examples/perf.rs`).
//!
//! In 1.0 every serve — each record navigation, each reload, each watch
//! refresh — re-read the whole file from disk and re-indexed it. On the
//! 100 MB benchmark corpus that is ~26 ms warm per navigation, ~800× the
//! ~32 µs a serve costs when the bytes and index are already in memory
//! (metadata check + parse + render). This module is that memory.
//!
//! It is owned per viewer instance, never a process-wide singleton: the
//! host keeps one `CachedFile` per open viewer and replaces it whenever
//! the file's stamp — last write time and size, the same pair the watcher
//! uses — says the file changed. Rules (D10):
//!
//! * one cache per viewer; closing the viewer drops it, showing another
//!   file replaces it (the host keys by window handle and checks the
//!   path, so two viewers never share content);
//! * a serve checks the stamp before using the cache: a change on disk
//!   (watcher, reload, external edit) is re-read before anything is
//!   shown — never stale content, and a file that cannot be read shows
//!   the host's error page instead of the cached copy;
//! * network files are not cached: the metadata check could stall the
//!   host (the same reason the watcher skips them), so every serve
//!   reads, exactly as in 1.0;
//! * files above [`CACHE_MAX_BYTES`] are not cached either: memory stays
//!   bounded, and such serves simply pay the 1.0 read cost.
//!
//! Platform-independent (std and `crate::marc` only) so its rules are
//! unit-tested on Linux; the Windows host only owns the instances.

use crate::marc::RecordIndex;
use crate::watch::{self, Stamp};
use std::path::{Path, PathBuf};

/// Files above this size are not cached. A viewer then re-reads per serve
/// (as 1.0 always did) instead of holding a copy of an extreme file in
/// memory: 512 MiB covers real library exports with a wide margin.
pub const CACHE_MAX_BYTES: usize = 512 * 1024 * 1024;

/// Whether a file should be cached at all: never for network locations
/// (a metadata check there could stall the host) and never above the size
/// cap. The host decides the network part from the path (`vpath`).
pub fn cacheable(network: bool, len: usize) -> bool {
    !network && len <= CACHE_MAX_BYTES
}

/// One open file's bytes and record index, kept between serves.
pub struct CachedFile {
    path: PathBuf,
    /// The file's stamp when the bytes were read: what a later serve
    /// compares against the file on disk.
    stamp: Option<Stamp>,
    bytes: Vec<u8>,
    index: RecordIndex,
}

impl CachedFile {
    /// From bytes the host has read (its read-only open): indexed here.
    pub fn from_bytes(path: &Path, bytes: Vec<u8>, stamp: Option<Stamp>) -> CachedFile {
        let index = RecordIndex::build(&bytes);
        CachedFile {
            path: path.to_path_buf(),
            stamp,
            bytes,
            index,
        }
    }

    /// Read and index `path`. Used by tests and examples; the Windows
    /// host reads through its own read-only open and then calls
    /// [`CachedFile::from_bytes`].
    pub fn read(path: &Path) -> std::io::Result<CachedFile> {
        let bytes = std::fs::read(path)?;
        let stamp = watch::stamp(path);
        Ok(CachedFile::from_bytes(path, bytes, stamp))
    }

    /// Whether the file on disk still is the version this cache holds
    /// (a cheap metadata check: write time and size).
    pub fn is_current(&self) -> bool {
        watch::stamp(&self.path) == self.stamp
    }

    /// The file this cache is for (a serve only uses it for that path).
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The stamp the bytes were read at.
    pub fn stamp(&self) -> Option<Stamp> {
        self.stamp
    }

    /// The file's bytes as read (never reconstructed).
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The record index of those bytes.
    pub fn index(&self) -> &RecordIndex {
        &self.index
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A valid minimal MARC file with `records` records, each a 245 with
    /// a distinct title, so the index length and content are checkable.
    fn marc_file(records: usize) -> Vec<u8> {
        let mut out = Vec::new();
        for n in 0..records {
            let title = format!("Record number {n:03}");
            let field = format!("10\x1fa{title}").into_bytes();
            let field_len = field.len() + 1; // + field terminator
            let directory = format!("245{field_len:04}00000");
            let base = 24 + directory.len() + 1;
            let total = base + field_len + 1;
            let leader = format!("{total:05}nam a22{base:05}   4500");
            out.extend_from_slice(leader.as_bytes());
            out.extend_from_slice(directory.as_bytes());
            out.push(0x1E);
            out.extend_from_slice(&field);
            out.push(0x1E);
            out.push(0x1D);
        }
        out
    }

    /// A unique temp file path for this test process.
    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("marc-lister-cache-{}-{name}", std::process::id()))
    }

    fn write(path: &Path, bytes: &[u8]) {
        std::fs::write(path, bytes).expect("write temp file");
    }

    #[test]
    fn test_a_fresh_cache_is_current_and_indexed() {
        let path = temp("fresh.mrc");
        write(&path, &marc_file(2));
        let cached = CachedFile::read(&path).expect("read");
        assert!(cached.is_current(), "just-read file must be current");
        assert_eq!(cached.index().len(), 2);
        assert_eq!(cached.path(), path);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_a_changed_file_is_not_current_and_refresh_sees_it() {
        let path = temp("changed.mrc");
        write(&path, &marc_file(3));
        let cached = CachedFile::read(&path).expect("read");
        assert_eq!(cached.index().len(), 3);

        // The file changes (a different size, so no timestamp granularity
        // can hide it) and shrinks to a single record.
        write(&path, &marc_file(1));
        assert!(!cached.is_current(), "the changed file must not be current");

        // What a serve does then: read fresh. The new count is used, so a
        // record number is clamped to what the file now holds.
        let fresh = CachedFile::read(&path).expect("re-read");
        assert_eq!(fresh.index().len(), 1);
        assert!(fresh.is_current());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_a_removed_file_is_not_current_and_cannot_be_read() {
        let path = temp("removed.mrc");
        write(&path, &marc_file(1));
        let cached = CachedFile::read(&path).expect("read");
        let _ = std::fs::remove_file(&path);
        assert!(!cached.is_current(), "a removed file must not be current");
        // The serve path then re-reads — and shows the host's error page
        // rather than the cached copy of the deleted file.
        assert!(CachedFile::read(&path).is_err());
    }

    #[test]
    fn test_two_files_do_not_share_state() {
        let a = temp("a.mrc");
        let b = temp("b.mrc");
        write(&a, &marc_file(1));
        write(&b, &marc_file(4));
        let cache_a = CachedFile::read(&a).expect("read a");
        let cache_b = CachedFile::read(&b).expect("read b");
        // Each cache answers for its own file only.
        assert_eq!(cache_a.index().len(), 1);
        assert_eq!(cache_b.index().len(), 4);
        assert!(cache_a.is_current() && cache_b.is_current());
        // Changing b does not make a's cache stale, and vice versa.
        write(&b, &marc_file(2));
        assert!(cache_a.is_current(), "a is untouched");
        assert!(!cache_b.is_current(), "b changed");
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
    }

    #[test]
    fn test_the_cache_policy() {
        // Local files up to the cap are cached; network files and files
        // above the cap are not (they are re-read per serve, as in 1.0).
        assert!(cacheable(false, 1024));
        assert!(cacheable(false, CACHE_MAX_BYTES));
        assert!(!cacheable(false, CACHE_MAX_BYTES + 1));
        assert!(!cacheable(true, 1024), "network files are never cached");
    }
}
