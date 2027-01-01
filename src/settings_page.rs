//! The settings panel (#50): what MARC Lister sends the page to show, and
//! checking and saving what the page sends back.
//!
//! This file is derived from MDView's `src/settings_page.rs`
//! (https://github.com/rweijnen/MDView, MPL-2.0). The Markdown-era settings
//! (remote images, network files, code fonts, registration offer) were
//! removed; the panel protocol in `html::templates::SETTINGS_SCRIPT` was
//! trimmed to match.
// Modified for MARC Lister (https://github.com/Rol3333/marc-lister), 2026.

use std::collections::HashMap;

use crate::fonts::Font;
use crate::html::templates::{
    FontSettings, MAX_FONT_SIZE, MIN_FONT_SIZE, is_font_size, script_string,
};
use crate::settings::{self, Theme};

/// Everything the panel shows and saves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageSettings {
    pub fonts: FontSettings,
    pub ask_downloads: bool,
    /// Colours (#68).
    pub theme: Theme,
}

/// The settings now saved for this program, and notes on saved values that
/// are not valid.
pub fn current(is_plugin: bool) -> (PageSettings, Vec<String>) {
    let (fonts, mut notes) = settings::font_settings();
    let (theme, theme_note) = settings::theme();
    notes.extend(theme_note);
    let page = PageSettings {
        fonts,
        ask_downloads: !settings::open_downloaded_without_asking(),
        theme,
    };
    let _ = is_plugin; // the plugin is the only program; kept for the panel's label
    (page, notes)
}

/// JSON for `PostWebMessageAsJson`: the page opens the panel with these.
/// `dark`: the colours shown now; `automatic_dark`: what Automatic means now
/// (the host's dark mode), for the panel's live preview (#68).
pub fn show_message(
    page: &PageSettings,
    notes: &[String],
    fonts: &[Font],
    is_plugin: bool,
    dark: bool,
    automatic_dark: bool,
) -> String {
    let font_list: Vec<String> = fonts
        .iter()
        .map(|f| {
            format!(
                r#"{{"name":{},"mono":{}}}"#,
                script_string(&f.name),
                f.monospace
            )
        })
        .collect();
    let note_list: Vec<String> = notes.iter().map(|n| script_string(n)).collect();
    format!(
        concat!(
            r#"{{"type":"showSettings","program":{},"dark":{},"#,
            r#""settings":{{"textFont":{},"textSize":{},"headingFont":{},"#,
            r#""askDownloads":{},"theme":"{}"}},"#,
            r#""themeAutomatic":{},"automaticDark":{},"colours":{},"fonts":[{}],"notes":[{}]}}"#
        ),
        script_string(if is_plugin {
            "Double Commander / Total Commander plugin"
        } else {
            "MARC Lister"
        }),
        dark,
        script_string(&page.fonts.text_font),
        page.fonts.text_size,
        script_string(&page.fonts.heading_font),
        page.ask_downloads,
        page.theme.name(),
        script_string("Automatic follows the file manager."),
        automatic_dark,
        crate::html::templates::colours_json(),
        font_list.join(","),
        note_list.join(","),
    )
}

pub fn saved_message() -> String {
    r#"{"type":"settingsSaved"}"#.to_string()
}

pub fn error_message(text: &str) -> String {
    format!(
        r#"{{"type":"settingsError","message":{}}}"#,
        script_string(text)
    )
}

/// Check the page's `saveSettings` message. A font must be installed (or be
/// the one saved now, which may have been uninstalled since), sizes in range,
/// every field present and nothing else.
pub fn parse_save(
    msg: &HashMap<String, String>,
    _is_plugin: bool,
    installed: &[Font],
    saved: &FontSettings,
) -> Result<PageSettings, String> {
    let expected = [
        "type",
        "textFont",
        "textSize",
        "headingFont",
        "askDownloads",
        "theme",
    ];
    let mut problems = Vec::new();
    for key in msg.keys() {
        if !expected.contains(&key.as_str()) {
            problems.push(format!("unknown setting {key}"));
        }
    }
    let field = |key: &str| msg.get(key).map(String::as_str);
    let font = |key: &str, saved_now: &str, problems: &mut Vec<String>| -> String {
        match field(key) {
            Some("") => String::new(),
            Some(name) if name == saved_now || installed.iter().any(|f| f.name == name) => {
                name.to_string()
            }
            Some(name) => {
                problems.push(format!("{name} is not an installed font"));
                String::new()
            }
            None => {
                problems.push(format!("{key} is missing"));
                String::new()
            }
        }
    };
    let size = |key: &str, problems: &mut Vec<String>| -> u32 {
        match field(key).and_then(|v| v.parse::<u32>().ok()) {
            Some(n) if is_font_size(n) => n,
            _ => {
                problems.push(format!("{key} must be {MIN_FONT_SIZE}-{MAX_FONT_SIZE} px"));
                0
            }
        }
    };
    let flag = |key: &str, problems: &mut Vec<String>| match field(key) {
        Some("true") => true,
        Some("false") => false,
        _ => {
            problems.push(format!("{key} must be true or false"));
            true
        }
    };
    let fonts = FontSettings {
        text_font: font("textFont", &saved.text_font, &mut problems),
        text_size: size("textSize", &mut problems),
        heading_font: font("headingFont", &saved.heading_font, &mut problems),
    };
    let page = PageSettings {
        fonts,
        ask_downloads: flag("askDownloads", &mut problems),
        theme: match field("theme").and_then(Theme::parse) {
            Some(t) => t,
            None => {
                problems.push("theme must be auto, light or dark".to_string());
                Theme::Automatic
            }
        },
    };
    if problems.is_empty() {
        Ok(page)
    } else {
        problems.sort();
        Err(format!(
            "Nothing was saved. These settings are not valid: {}.",
            problems.join("; ")
        ))
    }
}

/// Save every setting. Each is written on its own; if any fails, the message
/// names what was not saved and why, and says the others were saved.
pub fn save(page: &PageSettings) -> Result<(), String> {
    let mut failed: Vec<(&'static str, String)> = settings::set_font_settings(&page.fonts);
    let mut attempted = settings::FONT_VALUES;
    let mut check = |label: &'static str, result: Result<(), String>| {
        attempted += 1;
        if let Err(e) = result {
            failed.push((label, e));
        }
    };
    check(
        "Downloaded documents",
        settings::set_ask_before_downloaded(page.ask_downloads),
    );
    check("Colours", settings::set_theme(page.theme));
    failure_text(&failed, attempted)
}

fn failure_text(failed: &[(&'static str, String)], total: usize) -> Result<(), String> {
    if failed.is_empty() {
        return Ok(());
    }
    let labels: Vec<&str> = failed.iter().map(|(l, _)| *l).collect();
    let mut reasons: Vec<&str> = failed.iter().map(|(_, e)| e.as_str()).collect();
    reasons.dedup();
    let others = if failed.len() < total {
        "\nThe other settings were saved."
    } else {
        ""
    };
    Err(format!(
        "Not saved: {}.\n{}{others}",
        labels.join(", "),
        reasons.join("\n")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed() -> Vec<Font> {
        ["Georgia", "Segoe UI", "Consolas"]
            .iter()
            .map(|n| Font {
                name: n.to_string(),
                monospace: *n == "Consolas",
            })
            .collect()
    }

    fn message(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn valid(extra: &[(&str, &str)]) -> HashMap<String, String> {
        let mut m = message(&[
            ("type", "saveSettings"),
            ("textFont", "Georgia"),
            ("textSize", "17"),
            ("headingFont", ""),
            ("askDownloads", "false"),
            ("theme", "dark"),
        ]);
        m.extend(message(extra));
        m
    }

    #[test]
    fn test_a_valid_save_is_accepted() {
        let page = parse_save(&valid(&[]), true, &installed(), &FontSettings::default()).unwrap();
        assert_eq!(page.fonts.text_font, "Georgia");
        assert_eq!(page.fonts.text_size, 17);
        assert_eq!(page.fonts.heading_font, "");
        assert!(!page.ask_downloads);
        assert_eq!(page.theme, Theme::Dark);
        for (name, theme) in [("auto", Theme::Automatic), ("light", Theme::Light)] {
            let page = parse_save(
                &valid(&[("theme", name)]),
                true,
                &installed(),
                &FontSettings::default(),
            )
            .unwrap();
            assert_eq!(page.theme, theme);
        }
    }

    // Anything the panel would never send is refused as a whole. The removed
    // Markdown-era settings are unknown now.
    #[test]
    fn test_invalid_saves_are_refused_and_nothing_is_saved() {
        let saved = FontSettings::default();
        for (key, value) in [
            ("textFont", "Not Installed"),
            ("textFont", "x\"; }"),
            ("textSize", "7"),
            ("textSize", "big"),
            ("askDownloads", "yes"),
            ("color", "red"),
            ("codeFont", "Consolas"),
            ("remoteImages", "always"),
            ("theme", "Dark"),
            ("theme", ""),
            ("theme", "system"),
        ] {
            let err = parse_save(&valid(&[(key, value)]), true, &installed(), &saved).unwrap_err();
            assert!(
                err.starts_with("Nothing was saved."),
                "{key}={value}: {err}"
            );
        }
        let mut missing = valid(&[]);
        missing.remove("headingFont");
        assert!(
            parse_save(&missing, true, &installed(), &saved)
                .unwrap_err()
                .contains("headingFont is missing")
        );
        let mut no_theme = valid(&[]);
        no_theme.remove("theme");
        assert!(
            parse_save(&no_theme, true, &installed(), &saved)
                .unwrap_err()
                .contains("theme must be auto, light or dark")
        );
    }

    // A font saved earlier and uninstalled since can stay chosen.
    #[test]
    fn test_the_saved_font_may_stay_even_if_uninstalled() {
        let saved = FontSettings {
            text_font: "Old Font".into(),
            ..FontSettings::default()
        };
        let page = parse_save(
            &valid(&[("textFont", "Old Font")]),
            true,
            &installed(),
            &saved,
        )
        .unwrap();
        assert_eq!(page.fonts.text_font, "Old Font");
    }

    #[test]
    fn test_show_message_is_json_with_text_as_strings() {
        let page = PageSettings {
            fonts: FontSettings {
                text_font: "Georgia".into(),
                ..FontSettings::default()
            },
            ask_downloads: true,
            theme: Theme::Light,
        };
        let json = show_message(
            &page,
            &["a <note>".to_string()],
            &installed(),
            true,
            true,
            false,
        );
        // The live preview (#68): what Automatic means now, and both palettes.
        assert!(
            json.contains(
                r##""automaticDark":false,"colours":{"light":{"--marc-lister-bg":"#ffffff","##
            ),
            "{json}"
        );
        assert!(
            json.contains(r##""dark":{"--marc-lister-bg":"#1e1e1e","##),
            "{json}"
        );
        assert!(json.starts_with(r#"{"type":"showSettings","program":"Double Commander / Total Commander plugin","dark":true,"#), "{json}");
        assert!(
            json.contains(r#""themeAutomatic":"Automatic follows the file manager.""#),
            "{json}"
        );
        assert!(json.contains(r#""theme":"light""#), "{json}");
        assert!(json.contains(r#""textFont":"Georgia","textSize":14,"headingFont":"","#));
        assert!(json.contains(r#""askDownloads":true,"theme":"light""#));
        assert!(json.contains(r#"{"name":"Consolas","mono":true}"#));
        assert!(json.contains(r#""notes":["a \u003cnote\u003e"]"#), "{json}");
        assert_eq!(
            error_message("a \"b\"\nc"),
            r#"{"type":"settingsError","message":"a \"b\"\nc"}"#
        );
    }

    // The message names what was not saved and why, as in the design.
    #[test]
    fn test_failure_text_names_what_failed() {
        assert_eq!(failure_text(&[], 5), Ok(()));
        let failed = [(
            "Text size",
            "cannot write TextSize to C:\\x\\marc-lister.ini: Access is denied.".to_string(),
        )];
        let text = failure_text(&failed, 5).unwrap_err();
        assert_eq!(
            text,
            "Not saved: Text size.\ncannot write TextSize to C:\\x\\marc-lister.ini: Access is denied.\nThe other settings were saved."
        );
        // Everything failed (the plugin saves 5 values): nothing else was saved.
        let all: Vec<(&'static str, String)> = (0..5)
            .map(|_| ("x", "no settings folder".to_string()))
            .collect();
        assert!(
            !failure_text(&all, 5)
                .unwrap_err()
                .contains("other settings were saved")
        );
        assert!(
            failure_text(&all[..4], 5)
                .unwrap_err()
                .contains("other settings were saved")
        );
    }
}
