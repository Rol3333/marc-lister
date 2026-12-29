//! MARC record → HTML rendering.
//!
//! Phase 1 ships [`placeholder_page_html`]: an informative placeholder shown
//! until the ISO2709 parser (Phase 2) and the formatted record view
//! (Phase 3) land. The placeholder deliberately does **not** parse the file;
//! it only reads the leader's first bytes for a quick sanity check, so no
//! parsing logic leaks into Phase 1.
//!
//! Phase 3 will implement [`RenderOptions`]/[`render_record`] as specified
//! in docs/development-roadmap.md.

use crate::html::templates::html_text;
use crate::marc::MarcRecord;

/// Options for rendering one record (Phase 3).
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub theme: crate::html::templates::PageLook,
    /// Show the raw-structure view alongside the formatted view.
    pub show_raw_view: bool,
    /// Show human-readable field descriptions where known.
    pub field_descriptions: bool,
    /// Highlight subfield codes.
    pub highlight_subfield_codes: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            theme: crate::html::templates::PageLook::default(),
            show_raw_view: true,
            field_descriptions: true,
            highlight_subfield_codes: true,
        }
    }
}

/// Render one parsed record as an HTML body fragment (Phase 3).
pub fn render_record(_record: &MarcRecord, _options: &RenderOptions) -> String {
    todo!("Phase 3: formatted MARC record view (see docs/development-roadmap.md)")
}

/// What a quick look at the file's first bytes says about it. This is not
/// parsing: it only checks that the leader could be an ISO2709 leader.
enum LeaderPeek {
    /// Bytes 0-4 are digits and byte 9 is a known coding scheme: `a` (UTF-8)
    /// or blank/MARC-8.
    LooksLikeMarc { utf8: bool },
    /// Anything else (including files shorter than a leader).
    NotMarc,
}

fn peek_leader(bytes: &[u8]) -> LeaderPeek {
    if bytes.len() < 24 {
        return LeaderPeek::NotMarc;
    }
    let digits = bytes[0..5].iter().all(|b| b.is_ascii_digit());
    if !digits {
        return LeaderPeek::NotMarc;
    }
    match bytes[9] {
        b'a' => LeaderPeek::LooksLikeMarc { utf8: true },
        b' ' | b'b' => LeaderPeek::LooksLikeMarc { utf8: false },
        _ => LeaderPeek::NotMarc,
    }
}

/// The Phase 1 placeholder page: file name, size and what the leader says,
/// with an honest note about what arrives in the next phases. All content
/// from the file name is escaped.
pub fn placeholder_page_html(path: &str, bytes: &[u8]) -> String {
    let name = html_text(path);
    let size = bytes.len();
    match peek_leader(bytes) {
        LeaderPeek::LooksLikeMarc { utf8 } => format!(
            "<div class=\"marc-lister-gate\">\
             <p><strong>MARC21 file (ISO2709)</strong></p>\
             <p><code>{name}</code></p>\
             <p>{size} bytes &middot; leader declares {} encoding</p>\
             <p>Formatted record display arrives with the ISO2709 parser and \
             renderer (Phases 2&ndash;3, see docs/development-roadmap.md).</p>\
             </div>",
            if utf8 { "UTF-8" } else { "MARC-8" },
        ),
        LeaderPeek::NotMarc => format!(
            "<div class=\"marc-lister-gate\">\
             <p><strong>This file does not look like a MARC21 record</strong></p>\
             <p><code>{name}</code></p>\
             <p>{size} bytes. The first bytes are not an ISO2709 leader: five \
             digits followed by a known character coding scheme were expected. \
             (The .mrc extension is also used by other software, such as mIRC \
             scripts.)</p>\
             <p>Formatted record display arrives with the ISO2709 parser and \
             renderer (Phases 2&ndash;3, see docs/development-roadmap.md).</p>\
             </div>",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leader(utf8: bool) -> Vec<u8> {
        let mut b = vec![b'0'; 24];
        b[..5].copy_from_slice(b"00968");
        b[9] = if utf8 { b'a' } else { b' ' };
        b
    }

    #[test]
    fn test_placeholder_of_a_marc_file() {
        let page = placeholder_page_html(r"C:\lib\catalog.mrc", &leader(true));
        assert!(page.contains("MARC21 file (ISO2709)"), "{page}");
        assert!(page.contains("UTF-8"), "{page}");
        assert!(page.contains("24 bytes"), "{page}");
        // The path is shown as text inside <code>, never as markup.
        assert!(page.contains("<code>C:\\lib\\catalog.mrc</code>"), "{page}");
    }

    #[test]
    fn test_placeholder_of_a_non_marc_file() {
        let page = placeholder_page_html("script.mrc", b"; mIRC script, not a MARC record");
        assert!(page.contains("does not look like a MARC21 record"), "{page}");
        assert!(page.contains("mIRC"), "{page}");
    }

    #[test]
    fn test_file_names_are_escaped() {
        let page = placeholder_page_html("a<b>&\"c\".mrc", &leader(false));
        assert!(page.contains("a&lt;b&gt;&amp;"), "{page}");
        assert!(!page.contains("<b>"), "{page}");
        assert!(page.contains("MARC-8"), "{page}");
    }

    #[test]
    fn test_short_files_and_odd_coding_are_not_marc() {
        assert!(matches!(peek_leader(b"123"), LeaderPeek::NotMarc));
        let mut bytes = leader(true);
        bytes[9] = b'z';
        assert!(matches!(peek_leader(&bytes), LeaderPeek::NotMarc));
        let mut bytes = leader(true);
        bytes[0] = b'x';
        assert!(matches!(peek_leader(&bytes), LeaderPeek::NotMarc));
    }
}
