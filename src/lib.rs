//! # MARC Lister — WLX Lister plugin for MARC21 records
//!
//! Displays MARC21 bibliographic records stored in binary ISO2709 `.mrc`
//! files inside the Double Commander / Total Commander Lister (F3) window.
//!
//! This file is derived from MDView's `src/lib.rs`
//! (https://github.com/rweijnen/MDView, MPL-2.0).
//! Architecture: docs/architecture.md.
// Modified for MARC Lister (https://github.com/Rol3333/marc-lister), 2026.
//!
//! ## Module map
//!
//! | Layer | Modules | May depend on |
//! |---|---|---|
//! | WLX plugin interface | this file | viewer, files, settings, shortcuts |
//! | WebView2 host (Windows) | `viewer`, `vpath`, `clipboard`, `contextmenu`, `fonts`, `history`, `linkstatus`, `messages`, `watch`, `zone` | Win32, WebView2 |
//! | File and link handling (Windows) | `links`, `files` | host layer |
//! | Configuration (Windows) | `settings`, `settings_page`, `shortcuts` | std, Win32 |
//! | MARC parser (any OS) | `marc` | **std only** |
//! | HTML renderer (any OS) | `html` | **`marc` + std only** |
//!
//! The host modules are `cfg(windows)`, so `cargo test` on Linux builds and
//! runs the `marc` and `html` tests (parser and renderer) without Windows;
//! CI (`.github/workflows/ci.yml`) enforces this split.
//!
//! Phase 3 renders formatted MARC records (see `html::render`): field table
//! with tags, descriptions, indicators, subfields, a labelled 008, a raw
//! view, and notices for MARC-8 records and parser repairs. Phase 4 adds
//! record navigation in multi-record files: Shift+N / Shift+P and the record
//! bar, via the `?record=N` parameter of the page's virtual URL.

#![allow(non_snake_case)]

// -- WebView2 host layer (Windows only) --------------------------------
#[cfg(windows)]
mod clipboard;
#[cfg(windows)]
mod contextmenu;
#[cfg(windows)]
mod fonts;
#[cfg(windows)]
mod history;
#[cfg(windows)]
mod linkstatus;
#[cfg(windows)]
mod messages;
#[cfg(windows)]
mod settings_page;
#[cfg(windows)]
mod viewer;
#[cfg(windows)]
mod vpath;
#[cfg(windows)]
mod zone;

// -- File, link and configuration handling (Windows only) --------------
#[cfg(windows)]
mod files;
#[cfg(windows)]
mod links;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod shortcuts;

// -- Platform-independent MARC parser (Phase 2) and renderer -----------
pub mod html;
pub mod marc;

// -- Host-side, platform-independent (unit-tested on Linux) ------------
// The serve cache (D10) and the file watcher are pure std logic; keeping
// them ungated means their rules run in the Linux CI, not only in the
// Windows release job.
#[allow(dead_code)] // the cache is used by the Windows host only
mod cache;
#[allow(dead_code)] // the watcher is used by the Windows host only
mod watch;

#[cfg(windows)]
use std::ffi::{CStr, c_char, c_int};
#[cfg(windows)]
use std::ptr;
#[cfg(windows)]
use widestring::U16CStr;
#[cfg(windows)]
use windows::Win32::Foundation::HWND;

// WLX Plugin Constants
#[cfg(windows)]
const LCP_DARKMODE: c_int = 128;

/// WLX SDK ListDefaultParamStruct. `default_ini_name` is ANSI (MAX_PATH).
#[cfg(windows)]
#[repr(C)]
pub struct ListDefaultParamStruct {
    size: c_int,
    plugin_interface_version_low: u32,
    plugin_interface_version_hi: u32,
    default_ini_name: [c_char; 260],
}

/// Called by the host right after loading the plugin, before ListLoad
/// (TC 5.51+). `DefaultIniName` is in the folder of wincmd.ini; MARC Lister
/// keeps its own marc-lister.ini there (#34).
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListSetDefaultParams(dps: *const ListDefaultParamStruct) {
    let store = match unsafe { dps.as_ref() } {
        None => settings::Store::Unavailable("The host passed no settings".to_string()),
        Some(dps) => match ini_folder_from_default_ini_name(&dps.default_ini_name) {
            Ok(folder) => settings::ini_store_for(&folder),
            Err(reason) => settings::Store::Unavailable(reason),
        },
    };
    let in_use = settings::use_store(store);
    viewer::log_debug(&format!("settings: {in_use:?}"));
}

/// The folder of the host's `DefaultIniName` (ANSI, NUL-terminated,
/// MAX_PATH).
#[cfg(windows)]
fn ini_folder_from_default_ini_name(name: &[c_char; 260]) -> Result<std::path::PathBuf, String> {
    use windows::Win32::Globalization::{
        CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar,
    };
    let bytes: Vec<u8> = name.iter().map(|&c| c as u8).collect();
    let len = bytes
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| "The host's settings path is not terminated".to_string())?;
    if len == 0 {
        return Err("The host reported an empty settings path".to_string());
    }
    let mut wide = vec![0u16; len * 2 + 1];
    let n = unsafe {
        MultiByteToWideChar(
            CP_ACP,
            MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
            &bytes[..len],
            Some(&mut wide),
        )
    };
    if n <= 0 {
        return Err("The host's settings path could not be read".to_string());
    }
    let path = std::path::PathBuf::from(String::from_utf16_lossy(&wide[..n as usize]));
    path.parent()
        .map(|p| p.to_path_buf())
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("The host's settings path {} has no folder", path.display()))
}

/// Detection string - handles .mrc files (MARC21, binary ISO2709).
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListGetDetectString(detect_string: *mut c_char, maxlen: c_int) {
    let detect = b"EXT=\"MRC\"\0";
    let len = detect.len().min(maxlen as usize);
    unsafe {
        ptr::copy_nonoverlapping(detect.as_ptr(), detect_string as *mut u8, len);
    }
}

/// Load a file (ANSI version)
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListLoad(
    parent_win: HWND,
    file_to_load: *const c_char,
    show_flags: c_int,
) -> HWND {
    // The host passes the ANSI version's path in the Windows code page.
    let Some(file_path) = (unsafe { ansi_to_string(file_to_load) }) else {
        return HWND::default();
    };

    let dark_mode = (show_flags & LCP_DARKMODE) != 0;
    load_marc_file(parent_win, &file_path, dark_mode)
}

/// Load a file (Unicode version)
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListLoadW(
    parent_win: HWND,
    file_to_load: *const u16,
    show_flags: c_int,
) -> HWND {
    let file_path = unsafe {
        match U16CStr::from_ptr_str(file_to_load).to_string() {
            Ok(s) => s,
            Err(_) => return HWND::default(),
        }
    };

    let dark_mode = (show_flags & LCP_DARKMODE) != 0;
    load_marc_file(parent_win, &file_path, dark_mode)
}

/// Close the viewer window
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListCloseWindow(list_win: HWND) {
    viewer::close_window(list_win);
}

#[cfg(windows)]
fn load_marc_file(parent: HWND, file_path: &str, dark_mode: bool) -> HWND {
    // #55: only MARC records; declining lets the host use another viewer for
    // the file.
    if !links::is_marc(std::path::Path::new(file_path)) {
        return HWND::default();
    }
    // Only check that the file can be opened; the host shows its own message
    // if not. The content is read later, after its Mark of the Web was
    // checked (#24).
    if files::open_read_only(std::path::Path::new(file_path)).is_err() {
        return HWND::default();
    }

    // Create viewer window with WebView2
    match viewer::create_viewer(parent, "", Some(file_path), dark_mode) {
        Ok(hwnd) => hwnd,
        Err(_) => HWND::default(),
    }
}

// Additional optional exports for enhanced functionality

// WLX SDK return values and flags (listplug.h).
#[cfg(windows)]
const LISTPLUGIN_OK: c_int = 0;
#[cfg(windows)]
const LISTPLUGIN_ERROR: c_int = 1;
#[cfg(windows)]
const LCS_FINDFIRST: c_int = 1;
#[cfg(windows)]
const LCS_MATCHCASE: c_int = 2;
#[cfg(windows)]
const LCS_WHOLEWORDS: c_int = 4;
#[cfg(windows)]
const LCS_BACKWARDS: c_int = 8;
#[cfg(windows)]
const LC_COPY: c_int = 1;
#[cfg(windows)]
const LC_SELECTALL: c_int = 3;

/// The host's search options for `ListSearchText` (#59).
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SearchFlags {
    /// Start at the top (at the bottom when searching backwards), not after
    /// the current match.
    find_first: bool,
    match_case: bool,
    whole_words: bool,
    backwards: bool,
}

#[cfg(windows)]
fn search_flags(parameter: c_int) -> SearchFlags {
    SearchFlags {
        find_first: parameter & LCS_FINDFIRST != 0,
        match_case: parameter & LCS_MATCHCASE != 0,
        whole_words: parameter & LCS_WHOLEWORDS != 0,
        backwards: parameter & LCS_BACKWARDS != 0,
    }
}

/// The page script for one search step; it returns whether a match was found
/// and selected. The text is a JSON string, so it can't end the script.
#[cfg(windows)]
fn search_script(text: &str, flags: SearchFlags) -> String {
    let start = if flags.find_first {
        format!(
            "var s = window.getSelection(); s.removeAllRanges(); var r = document.createRange(); \
             r.selectNodeContents(document.body); r.collapse({}); s.addRange(r);",
            !flags.backwards
        )
    } else {
        String::new()
    };
    // window.find(text, caseSensitive, backwards, wrapAround, wholeWord, searchInFrames, showDialog)
    format!(
        "(function() {{ {start} return window.find({}, {}, {}, false, {}, false, false); }})()",
        crate::html::templates::script_string(text),
        flags.match_case,
        flags.backwards,
        flags.whole_words,
    )
}

/// Search for text in the document (the host's F7, then F3 / Shift+F3).
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListSearchText(
    list_win: HWND,
    search_string: *const c_char,
    search_parameter: c_int,
) -> c_int {
    // The host passes the ANSI version text in the Windows code page.
    match unsafe { ansi_to_string(search_string) } {
        Some(text) => do_search(list_win, &text, search_parameter),
        None => LISTPLUGIN_ERROR,
    }
}

/// Search for text (Unicode version)
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListSearchTextW(
    list_win: HWND,
    search_string: *const u16,
    search_parameter: c_int,
) -> c_int {
    if search_string.is_null() {
        return LISTPLUGIN_ERROR;
    }
    match unsafe { U16CStr::from_ptr_str(search_string) }.to_string() {
        Ok(text) => do_search(list_win, &text, search_parameter),
        Err(_) => LISTPLUGIN_ERROR,
    }
}

/// A NUL-terminated string in the Windows code page.
#[cfg(windows)]
unsafe fn ansi_to_string(text: *const c_char) -> Option<String> {
    use windows::Win32::Globalization::{
        CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar,
    };
    if text.is_null() {
        return None;
    }
    let bytes = unsafe { CStr::from_ptr(text) }.to_bytes();
    if bytes.is_empty() {
        return Some(String::new());
    }
    let len = unsafe { MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, None) };
    if len <= 0 {
        return None;
    }
    let mut wide = vec![0u16; len as usize];
    let written = unsafe {
        MultiByteToWideChar(
            CP_ACP,
            MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
            bytes,
            Some(&mut wide),
        )
    };
    (written == len).then(|| String::from_utf16_lossy(&wide))
}

/// One search step. Returns OK when a match was found and selected, else an
/// error, so the host says it was not found.
#[cfg(windows)]
fn do_search(list_win: HWND, text: &str, search_parameter: c_int) -> c_int {
    if text.is_empty() {
        return LISTPLUGIN_ERROR;
    }
    let script = search_script(text, search_flags(search_parameter));
    match viewer::execute_script_sync(list_win, &script, std::time::Duration::from_secs(2)) {
        Some(result) if result == "true" => LISTPLUGIN_OK,
        _ => LISTPLUGIN_ERROR,
    }
}

/// Copy and select all from the host's menu.
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListSendCommand(list_win: HWND, command: c_int, _parameter: c_int) -> c_int {
    match command {
        LC_COPY => {
            viewer::execute_script(list_win, "document.execCommand('copy')");
            LISTPLUGIN_OK
        }
        LC_SELECTALL => {
            viewer::execute_script(list_win, "document.execCommand('selectAll')");
            LISTPLUGIN_OK
        }
        _ => LISTPLUGIN_ERROR,
    }
}

/// The host's print command: WebView2's print dialog (printer choice,
/// preview).
#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListPrint(
    list_win: HWND,
    _file_to_print: *const c_char,
    _def_printer: *const c_char,
    _print_flags: c_int,
    _margins: *const windows::Win32::Foundation::RECT,
) -> c_int {
    print(list_win)
}

#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn ListPrintW(
    list_win: HWND,
    _file_to_print: *const u16,
    _def_printer: *const u16,
    _print_flags: c_int,
    _margins: *const windows::Win32::Foundation::RECT,
) -> c_int {
    print(list_win)
}

#[cfg(windows)]
fn print(list_win: HWND) -> c_int {
    match viewer::show_print_ui(list_win) {
        Ok(()) => LISTPLUGIN_OK,
        Err(e) => {
            viewer::show_error(
                list_win,
                &format!("Could not open the print dialog:\n\n{e}"),
            );
            LISTPLUGIN_ERROR
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn ini_name(s: &[u8]) -> [c_char; 260] {
        let mut buf = [0 as c_char; 260];
        for (i, &b) in s.iter().enumerate() {
            buf[i] = b as c_char;
        }
        buf
    }

    // #34: MARC Lister's settings go next to the host's DefaultIniName
    // (wincmd.ini's folder).
    #[test]
    fn test_ini_folder_is_the_folder_of_default_ini_name() {
        let folder = ini_folder_from_default_ini_name(&ini_name(
            b"C:\\Users\\x\\AppData\\Roaming\\GHISLER\\lsplugin.ini",
        ))
        .unwrap();
        assert_eq!(
            folder,
            std::path::PathBuf::from("C:\\Users\\x\\AppData\\Roaming\\GHISLER")
        );
    }

    #[test]
    fn test_unusable_default_ini_names_are_rejected() {
        assert!(
            ini_folder_from_default_ini_name(&ini_name(b""))
                .unwrap_err()
                .contains("empty")
        );
        assert!(
            ini_folder_from_default_ini_name(&[b'a' as c_char; 260])
                .unwrap_err()
                .contains("not terminated")
        );
        assert!(
            ini_folder_from_default_ini_name(&ini_name(b"lsplugin.ini"))
                .unwrap_err()
                .contains("no folder")
        );
    }

    // #59: the host's search flags (listplug.h).
    #[test]
    fn test_search_flags_follow_the_wlx_sdk() {
        let none = SearchFlags {
            find_first: false,
            match_case: false,
            whole_words: false,
            backwards: false,
        };
        assert_eq!(search_flags(0), none);
        assert_eq!(
            search_flags(1),
            SearchFlags {
                find_first: true,
                ..none
            }
        );
        assert_eq!(
            search_flags(2),
            SearchFlags {
                match_case: true,
                ..none
            }
        );
        assert_eq!(
            search_flags(4),
            SearchFlags {
                whole_words: true,
                ..none
            }
        );
        assert_eq!(
            search_flags(8),
            SearchFlags {
                backwards: true,
                ..none
            }
        );
        assert_eq!(
            search_flags(15),
            SearchFlags {
                find_first: true,
                match_case: true,
                whole_words: true,
                backwards: true
            }
        );
    }

    #[test]
    fn test_search_script_passes_the_options_and_the_text_safely() {
        let flags = search_flags(LCS_MATCHCASE | LCS_BACKWARDS);
        let script = search_script("a\"b</x>\\", flags);
        let expected = concat!(
            "window.find(\"a\\\"b\\u",
            "003c/x\\u",
            "003e\\\\\", true, true, false, false, false, false)"
        );
        assert!(script.contains(expected), "{script}");
        assert!(
            !script.contains("removeAllRanges"),
            "find next continues after the current match"
        );
        let first = search_script("x", search_flags(LCS_FINDFIRST));
        assert!(
            first.contains("removeAllRanges") && first.contains("r.collapse(true)"),
            "starts at the top"
        );
        let first_back = search_script("x", search_flags(LCS_FINDFIRST | LCS_BACKWARDS));
        assert!(
            first_back.contains("r.collapse(false)"),
            "backwards starts at the bottom"
        );
    }

    #[test]
    fn test_ansi_search_text_uses_the_windows_code_page() {
        let text = std::ffi::CString::new("plain text").unwrap();
        assert_eq!(
            unsafe { ansi_to_string(text.as_ptr()) }.as_deref(),
            Some("plain text")
        );
        assert_eq!(unsafe { ansi_to_string(std::ptr::null()) }, None);
    }
}
