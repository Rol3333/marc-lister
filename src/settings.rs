//! Settings of the MARC Lister plugin.
//!
//! The plugin keeps its own settings in `marc-lister.ini` in the host's ini
//! folder (next to wincmd.ini), as reported through `ListSetDefaultParams`
//! (WLX SDK), section `[MARC Lister]` (#34).
//!
//! This file is derived from MDView's `src/settings.rs`
//! (https://github.com/rweijnen/MDView, MPL-2.0). The standalone viewer's
//! registry store and the Markdown-era settings (RemoteImages, NetworkFiles,
//! CodeFont/CodeSize, DontAskRegister) were removed: MARC Lister is a plugin
//! only, and its pages load no remote content.
// Modified for MARC Lister (https://github.com/Rol3333/marc-lister), 2026.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::Win32::System::WindowsProgramming::{
    GetPrivateProfileStringW, WritePrivateProfileStringW,
};
use windows::core::PCWSTR;

use crate::html::templates::{
    DEFAULT_ZOOM, FontSettings, is_font_name, is_font_size, is_zoom_step,
};

/// The product name, defined once. A macro so that compile-time constants and
/// message texts can be built from it with `concat!`.
macro_rules! app_name {
    () => {
        "MARC Lister"
    };
}
pub(crate) use app_name;

pub const APP_NAME: &str = app_name!();

/// The folder under %LOCALAPPDATA% for the WebView2 user-data folder. A
/// separate name from APP_NAME so the path has no space in it.
pub const APP_FOLDER_NAME: &str = "MarcLister";

/// The plugin's own settings file, in the host's ini folder. Not the shared
/// lsplugin.ini: that file is shared with other plugins (WLX SDK).
pub const PLUGIN_INI_NAME: &str = "marc-lister.ini";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Where the plugin keeps its settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Store {
    /// `marc-lister.ini` in the host's ini folder.
    Ini(PathBuf),
    /// Without a usable ini folder from the host: nothing can be stored.
    Unavailable(String),
}

static STORE: OnceLock<Store> = OnceLock::new();

/// The plugin's settings store: what `ListSetDefaultParams` set, and nothing
/// if the host never reported its ini folder.
fn store() -> &'static Store {
    STORE.get_or_init(|| {
        Store::Unavailable("The host did not report its settings folder".to_string())
    })
}

/// The plugin's store for the host's ini folder (the folder of
/// `DefaultIniName`).
pub fn ini_store_for(ini_folder: &Path) -> Store {
    if ini_folder.as_os_str().is_empty() {
        Store::Unavailable("The host reported an empty settings folder".to_string())
    } else if !ini_folder.is_dir() {
        Store::Unavailable(format!(
            "The host's settings folder {} was not found",
            ini_folder.display()
        ))
    } else {
        Store::Ini(ini_folder.join(PLUGIN_INI_NAME))
    }
}

/// Set the plugin's settings store; called once, from ListSetDefaultParams.
/// Returns the store now in use (the host loads the plugin once per process).
pub fn use_store(store: Store) -> &'static Store {
    let _ = STORE.set(store);
    self::store()
}

/// Read a numeric setting; `None` if it was never saved or cannot be read.
pub fn read_dword(name: &str) -> Option<u32> {
    read_dword_in(store(), name)
}

/// Save a numeric setting.
pub fn write_dword(name: &str, value: u32) -> Result<(), String> {
    write_dword_in(store(), name, value)
}

fn read_dword_in(store: &Store, name: &str) -> Option<u32> {
    match store {
        Store::Ini(path) => ini_read_dword(path, name),
        Store::Unavailable(_) => None,
    }
}

fn write_dword_in(store: &Store, name: &str, value: u32) -> Result<(), String> {
    match store {
        Store::Ini(path) => ini_write_dword(path, name, value),
        Store::Unavailable(reason) => Err(reason.clone()),
    }
}

/// `[MARC Lister] name=value` in the plugin's ini file.
fn ini_read_dword(path: &Path, name: &str) -> Option<u32> {
    let section = wide(APP_NAME);
    let key = wide(name);
    let file = wide(&path.to_string_lossy());
    let empty = wide("");
    let mut buffer = [0u16; 32];
    let len = unsafe {
        GetPrivateProfileStringW(
            PCWSTR(section.as_ptr()),
            PCWSTR(key.as_ptr()),
            PCWSTR(empty.as_ptr()),
            Some(&mut buffer),
            PCWSTR(file.as_ptr()),
        )
    } as usize;
    String::from_utf16_lossy(&buffer[..len]).trim().parse().ok()
}

fn ini_write_dword(path: &Path, name: &str, value: u32) -> Result<(), String> {
    let section = wide(APP_NAME);
    let key = wide(name);
    let text = wide(&value.to_string());
    let file = wide(&path.to_string_lossy());
    unsafe {
        WritePrivateProfileStringW(
            PCWSTR(section.as_ptr()),
            PCWSTR(key.as_ptr()),
            PCWSTR(text.as_ptr()),
            PCWSTR(file.as_ptr()),
        )
    }
    .map_err(|e| format!("cannot write {name} to {}: {}", path.display(), e.message()))
}

/// "Don't ask again" on the page shown instead of a downloaded document (#24).
const OPEN_DOWNLOADED_WITHOUT_ASKING: &str = "OpenDownloadedWithoutAsking";

pub fn open_downloaded_without_asking() -> bool {
    read_dword(OPEN_DOWNLOADED_WITHOUT_ASKING) == Some(1)
}

pub fn set_open_downloaded_without_asking() -> Result<(), String> {
    write_dword(OPEN_DOWNLOADED_WITHOUT_ASKING, 1)
}

/// From the settings page (#50): `true` asks again before showing a
/// downloaded document.
pub fn set_ask_before_downloaded(ask: bool) -> Result<(), String> {
    write_dword(OPEN_DOWNLOADED_WITHOUT_ASKING, if ask { 0 } else { 1 })
}

/// Read a text setting; `None` if it was never saved or cannot be read.
fn read_string_in(store: &Store, name: &str) -> Option<String> {
    match store {
        Store::Ini(path) => ini_read_string(path, name),
        Store::Unavailable(_) => None,
    }
}

fn write_string_in(store: &Store, name: &str, value: &str) -> Result<(), String> {
    match store {
        Store::Ini(path) => ini_write_string(path, name, value),
        Store::Unavailable(reason) => Err(reason.clone()),
    }
}

fn ini_read_string(path: &Path, name: &str) -> Option<String> {
    let section = wide(APP_NAME);
    let key = wide(name);
    let file = wide(&path.to_string_lossy());
    // A value that was never written reads as this marker, not as "".
    let missing = wide("\u{1}");
    let mut buffer = [0u16; 512];
    let len = unsafe {
        GetPrivateProfileStringW(
            PCWSTR(section.as_ptr()),
            PCWSTR(key.as_ptr()),
            PCWSTR(missing.as_ptr()),
            Some(&mut buffer),
            PCWSTR(file.as_ptr()),
        )
    } as usize;
    let value = String::from_utf16_lossy(&buffer[..len]);
    (value != "\u{1}").then_some(value)
}

fn ini_write_string(path: &Path, name: &str, value: &str) -> Result<(), String> {
    let section = wide(APP_NAME);
    let key = wide(name);
    let text = wide(value);
    let file = wide(&path.to_string_lossy());
    unsafe {
        WritePrivateProfileStringW(
            PCWSTR(section.as_ptr()),
            PCWSTR(key.as_ptr()),
            PCWSTR(text.as_ptr()),
            PCWSTR(file.as_ptr()),
        )
    }
    .map_err(|e| format!("cannot write {name} to {}: {}", path.display(), e.message()))
}

const TEXT_FONT: &str = "TextFont";
const TEXT_SIZE: &str = "TextSize";
const HEADING_FONT: &str = "HeadingFont";

/// The saved fonts, and a note for each saved value that is not valid (it is
/// not used; the settings page shows the notes).
pub fn font_settings() -> (FontSettings, Vec<String>) {
    font_settings_in(store())
}

fn font_settings_in(store: &Store) -> (FontSettings, Vec<String>) {
    let mut fonts = FontSettings::default();
    let mut notes = Vec::new();
    let mut font = |key: &str, label: &str, target: &mut String| {
        if let Some(name) = read_string_in(store, key) {
            if name.is_empty() || is_font_name(&name) {
                *target = name;
            } else {
                notes.push(format!(
                    "The saved {label} font is not a valid font name and is not used."
                ));
            }
        }
    };
    font(TEXT_FONT, "text", &mut fonts.text_font);
    font(HEADING_FONT, "heading", &mut fonts.heading_font);
    if let Some(size) = read_dword_in(store, TEXT_SIZE) {
        if is_font_size(size) {
            fonts.text_size = size;
        } else {
            notes.push(format!(
                "The saved text size {size} is outside {}-{} px and is not used.",
                crate::html::templates::MIN_FONT_SIZE,
                crate::html::templates::MAX_FONT_SIZE
            ));
        }
    }
    (fonts, notes)
}

/// Save the fonts. Each value is written on its own; the result names every
/// one that could not be saved, with the reason.
pub fn set_font_settings(fonts: &FontSettings) -> Vec<(&'static str, String)> {
    set_font_settings_in(store(), fonts)
}

/// How many values `set_font_settings` writes.
pub const FONT_VALUES: usize = 3;

fn set_font_settings_in(store: &Store, fonts: &FontSettings) -> Vec<(&'static str, String)> {
    let results = [
        (
            "Text font",
            write_string_in(store, TEXT_FONT, &fonts.text_font),
        ),
        (
            "Text size",
            write_dword_in(store, TEXT_SIZE, fonts.text_size),
        ),
        (
            "Heading font",
            write_string_in(store, HEADING_FONT, &fonts.heading_font),
        ),
    ];
    results
        .into_iter()
        .filter_map(|(label, r)| r.err().map(|e| (label, e)))
        .collect()
}

/// Zoom of MARC Lister's pages in percent, one of `ZOOM_STEPS` (#16).
const ZOOM: &str = "Zoom";

/// The zoom chosen in this run (0: none yet). Used for the next pages even if
/// saving it failed.
static SESSION_ZOOM: AtomicU32 = AtomicU32::new(0);
/// Saving the zoom failed before in this run; the user was told once.
static ZOOM_SAVE_FAILED: AtomicBool = AtomicBool::new(false);

fn zoom_in(store: &Store) -> u32 {
    read_dword_in(store, ZOOM)
        .filter(|&p| is_zoom_step(p))
        .unwrap_or(DEFAULT_ZOOM)
}

/// The zoom for the next page.
pub fn zoom() -> u32 {
    match SESSION_ZOOM.load(Ordering::Relaxed) {
        0 => zoom_in(store()),
        p => p,
    }
}

/// Use `percent` from now on and save it. Returns why saving failed, but only
/// the first time in this run, so zooming doesn't bring up a message per step.
pub fn set_zoom(percent: u32) -> Option<String> {
    SESSION_ZOOM.store(percent, Ordering::Relaxed);
    save_zoom_in(store(), percent, &ZOOM_SAVE_FAILED)
}

fn save_zoom_in(store: &Store, percent: u32, failed_before: &AtomicBool) -> Option<String> {
    match write_dword_in(store, ZOOM, percent) {
        Ok(()) => None,
        Err(e) => (!failed_before.swap(true, Ordering::Relaxed)).then_some(e),
    }
}

/// Colours of MARC Lister's pages and window (#68).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Follow the host (what the host's dark-mode flag says).
    Automatic,
    Light,
    Dark,
}

impl Theme {
    /// The name saved and used between host and page.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Automatic => "auto",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Option<Theme> {
        [Theme::Automatic, Theme::Light, Theme::Dark]
            .into_iter()
            .find(|t| t.name() == value)
    }

    /// Dark or not, given what Automatic means now.
    pub fn is_dark(self, automatic: bool) -> bool {
        match self {
            Theme::Automatic => automatic,
            Theme::Light => false,
            Theme::Dark => true,
        }
    }
}

const THEME: &str = "Theme";

/// The saved colours, and a note when the saved value is not one MARC Lister
/// knows (it is not used; the settings page shows the note).
pub fn theme() -> (Theme, Option<String>) {
    theme_in(store())
}

fn theme_in(store: &Store) -> (Theme, Option<String>) {
    match read_string_in(store, THEME) {
        None => (Theme::Automatic, None),
        Some(value) => match Theme::parse(&value) {
            Some(theme) => (theme, None),
            None => (
                Theme::Automatic,
                Some(format!(
                    "The saved colours \"{value}\" are not auto, light or dark and are not used."
                )),
            ),
        },
    }
}

pub fn set_theme(theme: Theme) -> Result<(), String> {
    set_theme_in(store(), theme)
}

fn set_theme_in(store: &Store, theme: Theme) -> Result<(), String> {
    write_string_in(store, THEME, theme.name())
}

/// WebView2 data folder (cache, cookies; not settings) for this process.
///
/// A WebView2 data folder can only be used by one host program at a time
/// (#33), so each host program gets its own folder, and elevated and normal
/// processes are kept apart, so files created elevated never have to be
/// written by a normal process. Lives in %LOCALAPPDATA%: local, per user, not
/// roaming. MARC Lister's folder is separate from MDView's, so both plugins
/// can run at the same time.
pub fn webview2_data_folder() -> Result<std::path::PathBuf, String> {
    let local_app_data = local_app_data_folder()?;
    Ok(local_app_data
        .join(APP_FOLDER_NAME)
        .join("WebView2")
        .join(data_folder_name(&host_program_name()?, is_elevated()?)))
}

/// `<host program>-<elevated|normal>`, using only characters that are safe
/// in a folder name.
fn data_folder_name(host_program: &str, elevated: bool) -> String {
    let host: String = host_program
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{}-{}", host, if elevated { "elevated" } else { "normal" })
}

/// The program MARC Lister runs in: the file manager (e.g. `doublecmd`,
/// `totalcmd64`) for the plugin.
fn host_program_name() -> Result<String, String> {
    use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
    let mut buffer = vec![0u16; 32768];
    let len = unsafe { GetModuleFileNameW(None, &mut buffer) } as usize;
    if len == 0 || len >= buffer.len() {
        return Err("cannot determine the host program".to_string());
    }
    let path = std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..len]));
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("cannot determine the host program from {}", path.display()))
}

fn is_elevated() -> Result<bool, String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)
            .map_err(|e| format!("cannot open the process token: {}", e.message()))?;
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut core::ffi::c_void),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        let _ = CloseHandle(token);
        result.map_err(|e| format!("cannot read the process elevation: {}", e.message()))?;
        Ok(elevation.TokenIsElevated != 0)
    }
}

fn local_app_data_folder() -> Result<std::path::PathBuf, String> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    unsafe {
        let path =
            SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None).map_err(|e| {
                format!(
                    "cannot find the local application data folder: {}",
                    e.message()
                )
            })?;
        let result = path.to_string();
        CoTaskMemFree(Some(path.0 as *const _));
        result
            .map(std::path::PathBuf::from)
            .map_err(|_| "the local application data folder path is not valid".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_folder_name_per_host_and_elevation() {
        assert_eq!(data_folder_name("doublecmd", false), "doublecmd-normal");
        assert_eq!(data_folder_name("TOTALCMD64", true), "totalcmd64-elevated");
        // Different programs and elevation never share a folder.
        assert_ne!(
            data_folder_name("doublecmd", false),
            data_folder_name("TOTALCMD64", false)
        );
        assert_ne!(
            data_folder_name("doublecmd", false),
            data_folder_name("doublecmd", true)
        );
        // Only safe characters end up in the folder name.
        assert_eq!(
            data_folder_name("Double Commander", false),
            "double_commander-normal"
        );
        assert_eq!(data_folder_name("a.b\\c:d", true), "a_b_c_d-elevated");
    }

    #[test]
    fn test_data_folder_is_in_local_app_data_for_this_program() {
        let folder = webview2_data_folder().expect("data folder");
        let local = local_app_data_folder().expect("local app data");
        assert!(
            folder.starts_with(local.join(APP_FOLDER_NAME).join("WebView2")),
            "{}",
            folder.display()
        );
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        assert!(
            name.ends_with("-normal") || name.ends_with("-elevated"),
            "{name}"
        );
    }

    /// A fresh folder for one test, removed afterwards.
    struct TempFolder(PathBuf);
    impl TempFolder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "marc-lister-settings-test-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            TempFolder(dir)
        }
    }
    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    // #34: the plugin keeps its settings in its own marc-lister.ini in the
    // host's ini folder.
    #[test]
    fn test_ini_store_round_trips_settings() {
        let dir = TempFolder::new("roundtrip");
        let store = ini_store_for(&dir.0);
        assert_eq!(store, Store::Ini(dir.0.join("marc-lister.ini")));
        assert_eq!(read_dword_in(&store, ZOOM), None, "nothing saved yet");
        write_dword_in(&store, ZOOM, 125).unwrap();
        assert_eq!(read_dword_in(&store, ZOOM), Some(125));
        let text = std::fs::read_to_string(dir.0.join("marc-lister.ini")).unwrap();
        assert!(
            text.contains("[MARC Lister]") && text.contains("Zoom=125"),
            "{text:?}"
        );
    }

    #[test]
    fn test_ini_store_ignores_other_sections_and_bad_values() {
        let dir = TempFolder::new("sections");
        let path = dir.0.join("marc-lister.ini");
        std::fs::write(
            &path,
            "[Other]\r\nZoom=200\r\n[MARC Lister]\r\nZoom=abc\r\n",
        )
        .unwrap();
        let store = Store::Ini(path);
        assert_eq!(read_dword_in(&store, ZOOM), None);
    }

    #[test]
    fn test_unusable_ini_folder_cannot_store() {
        let missing = std::env::temp_dir().join("marc-lister-settings-test-does-not-exist");
        let store = ini_store_for(&missing);
        assert!(
            matches!(&store, Store::Unavailable(reason) if reason.contains("was not found")),
            "{store:?}"
        );
        assert_eq!(read_dword_in(&store, ZOOM), None);
        let err = write_dword_in(&store, ZOOM, 1).unwrap_err();
        assert!(err.contains("was not found"), "{err}");
        assert!(matches!(
            ini_store_for(Path::new("")),
            Store::Unavailable(_)
        ));
    }

    // #16: the zoom is saved in the plugin's store; a value that isn't one of
    // the steps (edited by hand) gives the default.
    #[test]
    fn test_zoom_is_stored_and_unknown_values_give_100() {
        let dir = TempFolder::new("zoom");
        let store = ini_store_for(&dir.0);
        assert_eq!(zoom_in(&store), 100, "nothing saved yet");
        let failed = AtomicBool::new(false);
        assert_eq!(save_zoom_in(&store, 125, &failed), None);
        assert_eq!(zoom_in(&store), 125);
        let text = std::fs::read_to_string(dir.0.join("marc-lister.ini")).unwrap();
        assert!(text.contains("Zoom=125"), "{text:?}");
        for bad in [0, 105, 1000] {
            write_dword_in(&store, ZOOM, bad).unwrap();
            assert_eq!(zoom_in(&store), 100, "{bad}");
        }
    }

    // #50: fonts are stored per program; text values round-trip, an empty
    // name means MARC Lister's default.
    #[test]
    fn test_font_settings_round_trip() {
        let dir = TempFolder::new("fonts");
        let store = ini_store_for(&dir.0);
        assert_eq!(
            font_settings_in(&store),
            (FontSettings::default(), vec![]),
            "nothing saved yet"
        );
        let fonts = FontSettings {
            text_font: "Georgia".into(),
            text_size: 17,
            heading_font: String::new(),
        };
        assert!(set_font_settings_in(&store, &fonts).is_empty());
        assert_eq!(font_settings_in(&store), (fonts, vec![]));
        let text = std::fs::read_to_string(dir.0.join("marc-lister.ini")).unwrap();
        assert!(
            text.contains("TextFont=Georgia")
                && text.contains("TextSize=17")
                && text.contains("HeadingFont="),
            "{text:?}"
        );
    }

    // A value edited by hand that could break out of the page's CSS, or a
    // size out of range, is not used, and the user is told.
    #[test]
    fn test_invalid_saved_fonts_are_not_used_and_noted() {
        let dir = TempFolder::new("badfonts");
        let path = dir.0.join("marc-lister.ini");
        std::fs::write(
            &path,
            "[MARC Lister]\r\nTextFont=x\"; } body { display:none\r\nTextSize=400\r\n",
        )
        .unwrap();
        let (fonts, notes) = font_settings_in(&Store::Ini(path));
        assert_eq!(fonts.text_font, "");
        assert_eq!(fonts.text_size, crate::html::templates::DEFAULT_TEXT_SIZE);
        assert_eq!(notes.len(), 2, "{notes:?}");
    }

    #[test]
    fn test_font_names_and_sizes() {
        for ok in [
            "Segoe UI",
            "Cascadia Code",
            "Times New Roman",
            "MS Gothic",
            "Bahnschrift SemiBold",
            "Noto Sans CJK JP",
            "メイリオ",
            "Courier 10 Pitch",
            "A&B (x)",
        ] {
            assert!(is_font_name(ok), "{ok}");
        }
        for bad in [
            "",
            " Arial",
            "Arial ",
            "a\"b",
            "a;b",
            "a{b",
            "a<b",
            "a\\b",
            "a/b",
            "a\nb",
            &"x".repeat(65),
        ] {
            assert!(!is_font_name(bad), "{bad:?}");
        }
        assert!(is_font_size(8) && is_font_size(48) && !is_font_size(7) && !is_font_size(49));
    }

    // Saving names each value that could not be saved.
    #[test]
    fn test_font_save_names_what_failed() {
        let store = Store::Unavailable("no settings folder".to_string());
        let failed = set_font_settings_in(&store, &FontSettings::default());
        let labels: Vec<&str> = failed.iter().map(|(l, _)| *l).collect();
        assert_eq!(labels, ["Text font", "Text size", "Heading font"]);
        assert_eq!(labels.len(), FONT_VALUES);
        assert!(failed.iter().all(|(_, e)| e == "no settings folder"));
    }

    // #68: Automatic follows the host's dark mode; Light and Dark override it.
    #[test]
    fn test_theme_overrides_or_follows_automatic() {
        for automatic in [false, true] {
            assert_eq!(Theme::Automatic.is_dark(automatic), automatic);
            assert!(!Theme::Light.is_dark(automatic));
            assert!(Theme::Dark.is_dark(automatic));
        }
        for t in [Theme::Automatic, Theme::Light, Theme::Dark] {
            assert_eq!(Theme::parse(t.name()), Some(t));
        }
        assert_eq!(Theme::parse("Dark"), None, "exact names only");
        assert_eq!(Theme::parse(""), None);
    }

    // The theme is saved; nothing saved is Automatic, and a value edited by
    // hand that isn't known is not used and the user is told.
    #[test]
    fn test_theme_is_stored_and_unknown_values_are_noted() {
        let dir = TempFolder::new("theme");
        let store = ini_store_for(&dir.0);
        assert_eq!(
            theme_in(&store),
            (Theme::Automatic, None),
            "nothing saved yet"
        );
        set_theme_in(&store, Theme::Dark).unwrap();
        assert_eq!(theme_in(&store), (Theme::Dark, None));
        let text = std::fs::read_to_string(dir.0.join("marc-lister.ini")).unwrap();
        assert!(text.contains("Theme=dark"), "{text:?}");
        write_string_in(&store, THEME, "purple").unwrap();
        let (theme, note) = theme_in(&store);
        assert_eq!(theme, Theme::Automatic);
        assert!(note.unwrap().contains("purple"));
        let unavailable = Store::Unavailable("no settings folder".to_string());
        assert_eq!(theme_in(&unavailable), (Theme::Automatic, None));
        assert_eq!(
            set_theme_in(&unavailable, Theme::Light).unwrap_err(),
            "no settings folder"
        );
    }

    // A failed save is reported once per run, not for every zoom step.
    #[test]
    fn test_zoom_save_error_is_reported_once() {
        let store = Store::Unavailable("no settings folder".to_string());
        let failed = AtomicBool::new(false);
        assert_eq!(
            save_zoom_in(&store, 110, &failed).as_deref(),
            Some("no settings folder")
        );
        assert_eq!(save_zoom_in(&store, 125, &failed), None);
        assert_eq!(zoom_in(&store), 100);
    }
}
