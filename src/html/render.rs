//! Record → HTML body fragment — planned API (implemented in Phase 3).
//!
//! Output is a body fragment consumed by
//! [`crate::html::templates::wrap_page`], not a full document.
//!
//! Planned presentation features (docs/development-roadmap.md, Phase 3):
//!
//! * clearly visible tag numbers;
//! * field descriptions where known (static tag table; unknown tags render
//!   without a description rather than being hidden);
//! * indicators displayed separately from subfield values;
//! * subfield codes visually distinguished from values;
//! * readable control-field layout (e.g. 008 broken into labelled positions);
//! * a raw view showing the original field/subfield structure — served from
//!   `MarcRecord::raw`, never reconstructed;
//! * a "MARC-8 record — characters may be wrong" notice when
//!   [`crate::marc::Encoding::Marc8`] is reported (full support is Phase 5).

use crate::html::templates::Theme;
use crate::marc::MarcRecord;

/// Options for rendering one record.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub theme: Theme,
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
            theme: Theme::Auto,
            show_raw_view: true,
            field_descriptions: true,
            highlight_subfield_codes: true,
        }
    }
}

/// Render one parsed record as an HTML body fragment.
pub fn render_record(record: &MarcRecord, options: &RenderOptions) -> String {
    todo!("Phase 3")
}
