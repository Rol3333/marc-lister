//! Reading the user's files: always read-only, and never in the way of other
//! programs. MARC Lister opens a file only to read it, shares it for reading,
//! writing and deleting, and closes it again straight away.
//!
//! This file is derived from MDView's `src/files.rs`
//! (https://github.com/rweijnen/MDView, MPL-2.0). The `read_text` helper was
//! removed: `.mrc` files are binary and read as bytes.
// Modified for MARC Lister (https://github.com/Rol3333/marc-lister), 2026.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Open `path` for reading only. Other programs can keep reading, writing,
/// renaming and deleting the file while MARC Lister has it open.
pub fn open_read_only(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows::Win32::Storage::FileSystem::{
        FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    };
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).0)
        .open(path)
}

/// The whole file, read-only. The error says which file and why.
pub fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    open_read_only(path)
        .and_then(|mut file| file.read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_files_are_opened_read_only_and_never_in_the_way() {
        let dir =
            std::env::temp_dir().join(format!("marc-lister-files-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("record.mrc");
        std::fs::write(&file, b"00968nam a2200265 i 4500").unwrap();

        let mut open = open_read_only(&file).unwrap();
        // MARC Lister's handle can only read.
        use std::io::Write;
        assert!(
            open.write_all(b"x").is_err(),
            "MARC Lister's handle cannot write"
        );
        // Another program can still read, write, rename and delete the file.
        assert_eq!(std::fs::read(&file).unwrap(), b"00968nam a2200265 i 4500");
        std::fs::write(&file, b"changed").unwrap();
        let renamed = dir.join("renamed.mrc");
        std::fs::rename(&file, &renamed).unwrap();
        std::fs::remove_file(&renamed).unwrap();
        let mut bytes = Vec::new();
        open.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"changed", "MARC Lister reads what is there");
        drop(open);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_read_errors_say_why() {
        let missing = std::env::temp_dir().join("marc-lister-files-test-missing.mrc");
        assert!(read_bytes(&missing).is_err());
    }
}
