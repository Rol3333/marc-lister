//! MARC record → HTML rendering (Phase 3).
//!
//! [`render_record`] turns one parsed record into the formatted view: a
//! field table with clearly visible tags, field descriptions where known,
//! indicators displayed separately, subfield codes distinguished from
//! values (each subfield on its own row: code, contextual description,
//! value), a labelled breakdown of 008, two collapsible raw sections —
//! the readable form built from the record's original bytes (never
//! reconstructed from parsed values; decoded for display) and a
//! byte-accurate hexadecimal dump of them — and notices for MARC-8
//! records and for repairs the parser made.
//!
//! The output is a body fragment consumed by
//! [`crate::html::templates::wrap_html`]. Everything from the record is
//! HTML-escaped ([`html_text`]); the only markup is this module's own.
//! Theme colours come from the shell's `--marc-lister-*` CSS variables, so
//! Light/Dark/Automatic work without renderer knowledge.
//!
//! Error pages: [`not_marc_page`] for files that are not ISO2709 at all
//! (the `.mrc` extension is also used by other software), and
//! [`parse_error_page`] for records that could not be parsed, with a raw
//! text fallback so the user is never left with a blank or silent window
//! (docs/architecture.md §9).

use crate::html::templates::{MONOSPACE_STACK, html_text};
use crate::marc::{Encoding, Field, LEADER_LEN, MarcRecord, ParseError, ParseWarning};

/// Options for rendering one record.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Show the collapsible raw-structure view under the formatted view.
    pub show_raw_view: bool,
    /// Show human-readable field descriptions where the tag is known.
    pub field_descriptions: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            show_raw_view: true,
            field_descriptions: true,
        }
    }
}

/// The record view's CSS. Colours come from the shell's variables, so the
/// page follows the theme; the monospace stack is the shell's.
fn record_css() -> String {
    format!(
        "<style>
.marc-head {{ margin: 0 0 4px; }}
.marc-title {{ font-size: 1.35em; margin: 0 0 4px; line-height: 1.3; }}
.marc-sub {{ font-size: 0.9em; opacity: 0.75; margin: 0 0 16px; }}
.marc-notice {{ border: 1px solid var(--marc-lister-banner-border); background: var(--marc-lister-banner-bg); border-radius: 6px; padding: 8px 12px; margin: 0 0 12px; font-size: 0.9em; }}
.marc-notice ul {{ margin: 4px 0 0; padding-left: 18px; }}
table.marc-fields {{ border-collapse: collapse; width: 100%; }}
.marc-fields td {{ border-top: 1px solid var(--marc-lister-border); padding: 6px 8px 6px 0; vertical-align: top; text-align: left; }}
.marc-fields tr:first-child td {{ border-top: none; }}
td.marc-tag {{ font-family: {mono}; font-weight: 600; white-space: nowrap; width: 3.5em; color: var(--marc-lister-link); }}
td.marc-desc {{ font-size: 0.85em; opacity: 0.75; white-space: normal; width: 10em; padding-top: 8px; }}
td.marc-data {{ word-break: break-word; }}
.marc-inds {{ font-family: {mono}; font-size: 0.85em; border: 1px solid var(--marc-lister-border); border-radius: 4px; padding: 0 4px; margin-right: 6px; opacity: 0.8; }}
.marc-subfields {{ display: grid; row-gap: 6px; margin-top: 3px; }}
.marc-subfield-row {{ display: grid; grid-template-columns: 2.4em minmax(0, 1fr); column-gap: 8px; align-items: start; }}
.marc-subfield-content {{ display: flex; flex-direction: column; gap: 1px; min-width: 0; }}
.marc-code {{ font-family: {mono}; font-size: 0.85em; font-weight: 600; color: var(--marc-lister-link); }}
.marc-sf-desc {{ font-size: 0.8em; opacity: 0.55; }}
.marc-sf-value {{ white-space: pre-wrap; overflow-wrap: anywhere; }}
.marc-control-data {{ font-family: {mono}; font-size: 0.9em; }}
ul.marc-008 {{ margin: 6px 0 0; padding: 0; font-size: 0.85em; list-style: none; }}
.marc-008 li {{ display: inline-block; margin: 2px 10px 2px 0; }}
.marc-008-label {{ opacity: 0.75; }}
details.marc-raw {{ margin: 16px 0 0; }}
details.marc-raw summary {{ cursor: pointer; font-size: 0.9em; opacity: 0.85; }}
details.marc-raw pre {{ font-size: 0.85em; line-height: 1.5; }}
#marc-lister-recnav {{ display: inline-flex; align-items: center; gap: 2px; }}
#marc-lister-recnav button {{ font: inherit; font-size: 0.95em; cursor: pointer; border: 1px solid var(--marc-lister-border); background: transparent; border-radius: 4px; padding: 0 8px; color: inherit; }}
#marc-lister-recnav button:hover:not([disabled]) {{ border-color: var(--marc-lister-link); }}
#marc-lister-recnav button[disabled] {{ opacity: 0.45; cursor: default; }}
.marc-position {{ font-variant-numeric: tabular-nums; padding: 0 4px; }}
</style>",
        mono = MONOSPACE_STACK
    )
}

/// A human-readable description for a known MARC21 tag; `None` for unknown
/// tags (rendered with an honest label rather than hidden).
pub fn tag_description(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "001" => "Control number",
        "003" => "Control number identifier",
        "005" => "Latest transaction",
        "006" => "Additional material characteristics",
        "007" => "Physical description fixed field",
        "008" => "Fixed-length data elements",
        "010" => "Library of Congress control number",
        "020" => "ISBN",
        "022" => "ISSN",
        "024" => "Other standard identifier",
        "035" => "System control number",
        "040" => "Cataloging source",
        "041" => "Language code",
        "050" => "LC call number",
        "060" => "NLM call number",
        "082" => "Dewey Decimal number",
        "090" => "Local call number",
        "100" => "Main entry — personal name",
        "110" => "Main entry — corporate name",
        "111" => "Main entry — meeting name",
        "130" => "Main entry — uniform title",
        "245" => "Title statement",
        "246" => "Varying form of title",
        "250" => "Edition statement",
        "260" => "Publication (imprint)",
        "264" => "Production / publication / distribution",
        "300" => "Physical description",
        "336" => "Content type (RDA)",
        "337" => "Media type (RDA)",
        "338" => "Carrier type (RDA)",
        "490" => "Series statement",
        "500" => "General note",
        "501" => "With note",
        "504" => "Bibliography note",
        "505" => "Formatted contents note",
        "506" => "Restrictions on access",
        "510" => "Citation note",
        "511" => "Participant or performer note",
        "518" => "Date/place of event note",
        "520" => "Summary",
        "521" => "Target audience note",
        "524" => "Preferred citation",
        "533" => "Reproduction note",
        "538" => "System details note",
        "540" => "Terms governing use",
        "546" => "Language note",
        "555" => "Cumulative index / finding aid note",
        "561" => "Ownership and custodial history",
        "583" => "Action note",
        "588" => "Source of description note",
        "600" => "Subject — personal name",
        "610" => "Subject — corporate name",
        "611" => "Subject — meeting name",
        "630" => "Subject — uniform title",
        "648" => "Subject — chronological term",
        "650" => "Subject — topical term",
        "651" => "Subject — geographic name",
        "655" => "Index term — genre/form",
        "700" => "Added entry — personal name",
        "710" => "Added entry — corporate name",
        "711" => "Added entry — meeting name",
        "730" => "Added entry — uniform title",
        "760" => "Main series entry",
        "762" => "Subseries entry",
        "765" => "Original language entry",
        "767" => "Translation entry",
        "770" => "Supplement/special issue entry",
        "772" => "Supplement parent entry",
        "773" => "Host item entry",
        "775" => "Other edition entry",
        "780" => "Preceding entry",
        "785" => "Succeeding entry",
        "787" => "Other relationship entry",
        "800" => "Series added entry — personal name",
        "810" => "Series added entry — corporate name",
        "830" => "Series added entry — uniform title",
        "852" => "Location (holdings)",
        "856" => "Electronic location and access",
        "863" => "Enumeration and chronology (item)",
        "866" => "Textual holdings statement",
        "876" => "Item information (holdings)",
        "906" => "Local data",
        "949" => "Local data",
        "955" => "Local data",
        "987" => "Local data",
        "988" => "Local data",
        "995" => "Local data",
        _ => return None,
    })
}

/// A short, field-specific label for a subfield code, from the MARC 21
/// field definitions. Subfield codes are contextual — `$a` is a personal
/// name in 100, a title in 245 and a topical term in 650 — so the tag is
/// part of the key, and a code alone is never given a meaning. None for
/// combinations that are not carried here: those render the bare code
/// (never a guessed label). Curated, not exhaustive.
pub fn subfield_description(tag: &str, code: char) -> Option<&'static str> {
    Some(match (tag, code) {
        ("010", 'a') => "LC control number",
        ("010", 'z') => "Canceled/invalid LC control number",
        ("020", 'a') => "International Standard Book Number",
        ("020", 'q') => "Qualifying information",
        ("020", 'z') => "Canceled/invalid ISBN",
        ("022", 'a') => "International Standard Serial Number",
        ("022", 'z') => "Canceled/invalid ISSN",
        ("024", 'a') => "Standard number",
        ("024", '2') => "Source of number",
        ("035", 'a') => "System control number",
        ("040", 'a') => "Original cataloging agency",
        ("040", 'b') => "Language of cataloging",
        ("040", 'd') => "Modifying agency",
        ("040", 'e') => "Description conventions",
        ("041", 'a') => "Language code",
        ("050", 'a') => "Classification number",
        ("050", 'b') => "Item number",
        ("082", 'a') => "Dewey Decimal Classification number",
        ("082", '2') => "Edition number",
        ("100", 'a') => "Personal name",
        ("100", 'b') => "Numeration",
        ("100", 'c') => "Titles and words associated with a name",
        ("100", 'd') => "Dates associated with a name",
        ("100", 'e') => "Relator term",
        ("100", 'q') => "Fuller form of name",
        ("100", '0') => "Authority record control number or standard number",
        ("110", 'a') => "Corporate name",
        ("110", 'b') => "Subordinate unit",
        ("110", 'e') => "Relator term",
        ("111", 'a') => "Meeting name",
        ("130", 'a') => "Uniform title",
        ("240", 'a') => "Uniform title",
        ("245", 'a') => "Title proper",
        ("245", 'b') => "Remainder of title",
        ("245", 'c') => "Statement of responsibility",
        ("245", 'f') => "Inclusive dates",
        ("245", 'g') => "Bulk dates",
        ("245", 'h') => "Medium",
        ("245", 'k') => "Form",
        ("245", 'n') => "Number of part/section",
        ("245", 'p') => "Name of part/section",
        ("245", 's') => "Version",
        ("246", 'a') => "Title proper/short title",
        ("246", 'b') => "Remainder of title",
        ("246", 'i') => "Display text",
        ("246", 'n') => "Number of part/section",
        ("246", 'p') => "Name of part/section",
        ("250", 'a') => "Edition statement",
        ("250", 'b') => "Remainder of edition statement",
        ("260", 'a') => "Place of publication, distribution, etc.",
        ("260", 'b') => "Name of publisher, distributor, etc.",
        ("260", 'c') => "Date of publication, distribution, etc.",
        ("260", 'e') => "Place of manufacture",
        ("260", 'f') => "Manufacturer",
        ("260", 'g') => "Date of manufacture",
        ("264", 'a') => "Place of production, publication, distribution, manufacture",
        ("264", 'b') => "Name of producer, publisher, distributor, manufacturer",
        ("264", 'c') => "Date of production, publication, distribution, manufacture",
        ("264", '3') => "Materials specified",
        ("300", 'a') => "Extent",
        ("300", 'b') => "Other physical details",
        ("300", 'c') => "Dimensions",
        ("300", 'e') => "Accompanying material",
        ("336", 'a') => "Type of content",
        ("336", 'b') => "Content type code",
        ("336", '2') => "Source of content type",
        ("337", 'a') => "Type of medium",
        ("337", 'b') => "Media type code",
        ("337", '2') => "Source of media type",
        ("338", 'a') => "Type of carrier",
        ("338", 'b') => "Carrier type code",
        ("338", '2') => "Source of carrier type",
        ("490", 'a') => "Series statement",
        ("490", 'v') => "Volume/sequential designation",
        ("490", 'x') => "ISSN of series",
        ("500", 'a') => "General note",
        ("504", 'a') => "Bibliography note",
        ("504", 'b') => "Number of references",
        ("505", 'a') => "Formatted contents note",
        ("505", 'g') => "Miscellaneous information",
        ("505", 'r') => "Statement of responsibility",
        ("505", 't') => "Title",
        ("520", 'a') => "Summary",
        ("520", 'c') => "Assigning source",
        ("546", 'a') => "Language note",
        ("586", 'a') => "Awards note",
        ("600", 'a') => "Personal name",
        ("600", 'd') => "Dates associated with a name",
        ("600", 'q') => "Fuller form of name",
        ("600", 't') => "Title of a work",
        ("600", 'v') => "Form subdivision",
        ("600", 'x') => "General subdivision",
        ("600", 'y') => "Chronological subdivision",
        ("600", 'z') => "Geographic subdivision",
        ("610", 'a') => "Corporate name",
        ("610", 'v') => "Form subdivision",
        ("610", 'x') => "General subdivision",
        ("610", 'y') => "Chronological subdivision",
        ("610", 'z') => "Geographic subdivision",
        ("611", 'a') => "Meeting name",
        ("611", 'v') => "Form subdivision",
        ("611", 'x') => "General subdivision",
        ("611", 'y') => "Chronological subdivision",
        ("611", 'z') => "Geographic subdivision",
        ("630", 'a') => "Uniform title",
        ("630", 'v') => "Form subdivision",
        ("630", 'x') => "General subdivision",
        ("630", 'y') => "Chronological subdivision",
        ("630", 'z') => "Geographic subdivision",
        ("650", 'a') => "Topical term or geographic name entry element",
        ("650", 'v') => "Form subdivision",
        ("650", 'x') => "General subdivision",
        ("650", 'y') => "Chronological subdivision",
        ("650", 'z') => "Geographic subdivision",
        ("650", '2') => "Source of heading or term",
        ("651", 'a') => "Geographic name",
        ("651", 'v') => "Form subdivision",
        ("651", 'x') => "General subdivision",
        ("651", 'y') => "Chronological subdivision",
        ("651", 'z') => "Geographic subdivision",
        ("655", 'a') => "Genre/form term",
        ("655", 'v') => "Form subdivision",
        ("655", 'x') => "General subdivision",
        ("655", 'y') => "Chronological subdivision",
        ("655", 'z') => "Geographic subdivision",
        ("655", '2') => "Source of term",
        ("700", 'a') => "Personal name",
        ("700", 'b') => "Numeration",
        ("700", 'c') => "Titles and words associated with a name",
        ("700", 'd') => "Dates associated with a name",
        ("700", 'e') => "Relator term",
        ("700", 'q') => "Fuller form of name",
        ("700", 't') => "Title of a work",
        ("710", 'a') => "Corporate name",
        ("710", 'b') => "Subordinate unit",
        ("710", 'e') => "Relator term",
        ("720", 'a') => "Name",
        ("720", 'e') => "Relator term",
        ("730", 'a') => "Uniform title",
        ("776", 'a') => "Title",
        ("776", 'i') => "Display text",
        ("776", 'w') => "Record control number",
        ("776", 'x') => "ISSN",
        ("776", 'z') => "ISBN",
        ("800", 'a') => "Personal name",
        ("800", 't') => "Title of a series",
        ("800", 'v') => "Volume/sequential designation",
        ("810", 'a') => "Corporate name",
        ("810", 't') => "Title of a series",
        ("810", 'v') => "Volume/sequential designation",
        ("830", 'a') => "Uniform title",
        ("830", 'v') => "Volume/sequential designation",
        ("856", 'u') => "Uniform Resource Identifier",
        ("856", 'y') => "Link text",
        ("856", 'z') => "Public note",
        ("856", '3') => "Materials specified",
        _ => return None,
    })
}

/// A few labelled slices of the 008, enough to make it readable. The whole
/// raw 008 is always shown next to them.
fn marc008_labels(data: &str) -> Vec<(&'static str, String)> {
    let chars: Vec<char> = data.chars().collect();
    let slice = |from: usize, to: usize| -> String {
        chars
            .get(from..to)
            .map(|s| s.iter().collect())
            .unwrap_or_default()
    };
    let mut labels = Vec::new();
    if !slice(0, 6).is_empty() {
        labels.push(("Entered", slice(0, 6)));
    }
    if let Some(&kind) = chars.get(6) {
        labels.push(("Date type", kind.to_string()));
    }
    let date1 = slice(7, 11);
    if !date1.is_empty() {
        labels.push(("Date 1", date1));
    }
    let date2 = slice(11, 15);
    if !date2.trim().is_empty() {
        labels.push(("Date 2", date2));
    }
    let place = slice(15, 18);
    if !place.trim().is_empty() {
        labels.push(("Place", place));
    }
    if let Some(&index) = chars.get(31) {
        labels.push(("Index", index.to_string()));
    }
    if let Some(&form) = chars.get(33) {
        labels.push(("Literary form", form.to_string()));
    }
    let language = slice(35, 38);
    if !language.trim().is_empty() {
        labels.push(("Language", language));
    }
    labels
}

/// The record's title line: 245$a (+ $b when present), or a fallback.
fn title_line(record: &MarcRecord) -> String {
    let title = record
        .subfield_values("245", 'a')
        .first()
        .map(|s| s.to_string());
    match title {
        Some(title) => match record.subfield_values("245", 'b').first() {
            Some(subtitle) => format!("{} {}", title, subtitle),
            None => title,
        },
        None => "MARC21 record".to_string(),
    }
}

/// Render one parsed record as the formatted view (a body fragment without
/// the page header; [`record_page`] adds that).
pub fn render_record(record: &MarcRecord, options: &RenderOptions) -> String {
    let mut body = String::new();

    // MARC-8 notice (D4): the values were converted from MARC-8; converted
    // diacritics are decomposed (base + combining mark). Characters that
    // could not be converted arrive as a Marc8Unmapped warning below.
    if record.leader.encoding() != Encoding::Utf8 {
        body.push_str(
            "<div class=\"marc-notice\"><strong>MARC-8 record.</strong> \
             Converted to Unicode; diacritics are shown in decomposed form. \
             East Asian (EACC) content is not converted yet.</div>",
        );
    }

    // Repairs the parser made (D3): always visible, never silent.
    if !record.warnings.is_empty() {
        body.push_str("<div class=\"marc-notice\"><strong>Repaired while parsing:</strong><ul>");
        for warning in &record.warnings {
            body.push_str(&format!("<li>{}</li>", html_text(&warning.to_string())));
        }
        body.push_str("</ul></div>");
    }

    // The fields.
    body.push_str("<table class=\"marc-fields\">");
    for field in &record.fields {
        let tag = field.tag();
        body.push_str("<tr>");
        body.push_str(&format!(
            "<td class=\"marc-tag\" title=\"field {}\">{}</td>",
            html_text(tag),
            html_text(tag)
        ));
        let description = if options.field_descriptions {
            tag_description(tag).unwrap_or(if tag == "###" {
                "tag unreadable (repaired)"
            } else {
                "unknown tag"
            })
        } else {
            ""
        };
        body.push_str(&format!(
            "<td class=\"marc-desc\" title=\"{}\">{}</td>",
            html_text(description),
            html_text(description)
        ));
        match field {
            Field::Control(control) => {
                body.push_str("<td class=\"marc-data\">");
                body.push_str(&format!(
                    "<span class=\"marc-control-data\">{}</span>",
                    html_text(&control.data)
                ));
                if control.tag == "008" && control.data.len() >= 38 {
                    body.push_str("<ul class=\"marc-008\">");
                    for (label, value) in marc008_labels(&control.data) {
                        body.push_str(&format!(
                            "<li><span class=\"marc-008-label\">{}:</span> {}</li>",
                            html_text(label),
                            html_text(&value)
                        ));
                    }
                    body.push_str("</ul>");
                }
                body.push_str("</td>");
            }
            Field::Data(data) => {
                body.push_str("<td class=\"marc-data\">");
                // Blank indicators stay visible as spaces: a librarian
                // reads indicators positionally.
                body.push_str(&format!(
                    "<span class=\"marc-inds\" title=\"indicators\">{}{}</span>",
                    html_text(&data.indicator1.to_string()),
                    html_text(&data.indicator2.to_string())
                ));
                // Each subfield on its own row of two columns: a narrow
                // code column, and the description stacked ABOVE the value
                // in the remaining space — the value gets the width the
                // description column used to take. The code column is the
                // same fixed width in every row, so codes align across the
                // whole record.
                body.push_str("<div class=\"marc-subfields\">");
                for subfield in &data.subfields {
                    // A known (tag, code) pair gets its MARC 21 label as a
                    // muted note above the value (and as the code's
                    // tooltip). An unknown combination has no description
                    // element at all — never a guessed label — and its
                    // value still aligns with the other rows.
                    let description = subfield_description(&data.tag, subfield.code);
                    let label = match description {
                        Some(d) => {
                            format!("<span class=\"marc-sf-desc\">{}</span>", html_text(d))
                        }
                        None => String::new(),
                    };
                    let title = description
                        .map(|d| format!(" title=\"{}\"", html_text(d)))
                        .unwrap_or_default();
                    body.push_str(&format!(
                        "<div class=\"marc-subfield-row\"\
                         ><span class=\"marc-code\"{}>${}</span>\
                         <div class=\"marc-subfield-content\">{}\
                         <span class=\"marc-sf-value\">{}</span></div></div>",
                        title,
                        html_text(&subfield.code.to_string()),
                        label,
                        html_text(&subfield.value)
                    ));
                }
                body.push_str("</div>");
                body.push_str("</td>");
            }
        }
        body.push_str("</tr>");
    }
    body.push_str("</table>");

    if options.show_raw_view {
        body.push_str(&raw_view(record));
    }
    body
}

/// The record navigation bar: previous/next buttons and the position
/// indicator, for multi-record files. The page script (in the shell) turns
/// clicks and Shift+N / Shift+P into `recordNav` messages; the host answers
/// by navigating to `?record=N`. Buttons at the ends are disabled. Pure
/// HTML — no script of its own (the page's CSP only runs the shell's).
pub fn record_nav_html(record_number: usize, record_count: usize) -> String {
    if record_count <= 1 {
        return String::new();
    }
    let prev = if record_number == 0 { " disabled" } else { "" };
    let next = if record_number + 1 >= record_count {
        " disabled"
    } else {
        ""
    };
    format!(
        "<span id=\"marc-lister-recnav\" data-count=\"{record_count}\" \
         title=\"Record navigation: Shift+N / Shift+P\">\
         <button type=\"button\" data-direction=\"prev\"{prev}>&#8249; Previous</button> \
         <span class=\"marc-position\">Record {} of {}</span> \
         <button type=\"button\" data-direction=\"next\"{next}>Next &#8250;</button>\
         </span> &middot; ",
        record_number + 1,
        record_count,
    )
}

/// The page for one record: header (title, record navigation, encoding,
/// field count) plus [`render_record`]. `walk_warnings` are the index-level
/// repairs that concern this record (broken record length, skipped
/// separators); `file_errors` are the walk errors that stopped the index
/// (records after them are unreachable) — both are shown alongside the
/// record's own warnings.
pub fn record_page(
    record: &MarcRecord,
    record_number: usize,
    record_count: usize,
    walk_warnings: &[ParseWarning],
    file_errors: &[(usize, ParseError)],
    options: &RenderOptions,
) -> String {
    let mut body = record_css();
    body.push_str("<div class=\"marc-head\">");
    body.push_str(&format!(
        "<h1 class=\"marc-title\">{}</h1>",
        html_text(&title_line(record))
    ));
    let encoding = match record.leader.encoding() {
        Encoding::Utf8 => "UTF-8",
        Encoding::Marc8 => "MARC-8",
        Encoding::Unknown(_) => "unknown",
    };
    body.push_str(&format!(
        "<p class=\"marc-sub\">{}{} fields &middot; {} encoding</p>",
        record_nav_html(record_number, record_count),
        record.fields.len(),
        encoding
    ));
    body.push_str("</div>");

    // Walk-level warnings first (they concern the file structure), then the
    // record view with its own warnings.
    if !walk_warnings.is_empty() {
        body.push_str(
            "<div class=\"marc-notice\"><strong>Repaired while reading the file:</strong><ul>",
        );
        for warning in walk_warnings {
            body.push_str(&format!("<li>{}</li>", html_text(&warning.to_string())));
        }
        body.push_str("</ul></div>");
    }
    // Records the walk could not reach: the file ends early for the reader.
    if !file_errors.is_empty() {
        body.push_str("<div class=\"marc-notice\"><strong>Reading stopped early:</strong><ul>");
        for (record, error) in file_errors {
            body.push_str(&format!(
                "<li>record {}: {}</li>",
                record + 1,
                html_text(&error.to_string())
            ));
        }
        body.push_str("</ul></div>");
    }
    body.push_str(&render_record(record, options));
    body
}

/// Bytes → display text for raw views: subfield delimiters become ` $`
/// (immediately followed by the code), field and record terminators become
/// newlines. Lossy, like the parser's value decoding.
fn raw_bytes_to_text(bytes: &[u8]) -> String {
    let display: Vec<u8> = bytes
        .iter()
        .flat_map(|&b| match b {
            crate::marc::SUBFIELD_DELIMITER => vec![b' ', b'$'],
            crate::marc::FIELD_TERMINATOR | crate::marc::RECORD_TERMINATOR => vec![b'\n'],
            _ => vec![b],
        })
        .collect();
    String::from_utf8_lossy(&display).into_owned()
}

/// How many bytes of the hex view are rendered before the rest is
/// summarised instead: a pathological record can be huge, and the page must
/// not become megabytes of markup. Never a silent cut — the summary says
/// how much of the record is shown.
const MAX_HEX_BYTES: usize = 64 * 1024;

/// The byte-accurate view: every byte of `raw`, in order, as hexadecimal —
/// 16 per row, zero-based hexadecimal offsets — with a supplementary ASCII
/// column (printable bytes as-is, `.` otherwise; a preview, never a
/// decoding; HTML-escaped, since source bytes can be markup characters).
/// Generated directly from the record's bytes: no `to_bytes()`, no
/// re-serialisation, no UTF-8 or MARC-8 decoding. The readable raw view
/// ([`raw_view`]) is the decoded counterpart; this one is exact.
fn hex_view(raw: &[u8]) -> String {
    let shown = raw.len().min(MAX_HEX_BYTES);
    let mut out = String::with_capacity(shown * 5 + 160);
    for row in 0..shown.div_ceil(16) {
        let from = row * 16;
        let to = (from + 16).min(shown);
        out.push_str(&format!("{from:08X}  "));
        for i in from..from + 16 {
            // Past the row's last byte: pad, so the ASCII column stays
            // aligned.
            match raw.get(i).filter(|_| i < to) {
                Some(byte) => out.push_str(&format!("{byte:02X} ")),
                None => out.push_str("   "),
            }
        }
        out.push(' ');
        let preview: String = raw[from..to]
            .iter()
            .map(|b| {
                if (0x20..=0x7E).contains(b) {
                    *b as char
                } else {
                    '.'
                }
            })
            .collect();
        out.push_str(&html_text(&preview));
        out.push('\n');
    }
    if raw.len() > shown {
        out.push_str(&format!(
            "... {shown} of {} bytes shown; the readable raw view and the \
             file itself have the whole record.\n",
            raw.len()
        ));
    }
    out
}

/// The readable raw section, built from the record's **original bytes**:
/// the leader, then one line per field taken from the directory and the
/// data area, with subfield delimiters shown as `$`. Never reconstructed
/// from parsed values (docs/development-roadmap.md, Phase 3) — if the
/// directory cannot be walked, the whole raw record is dumped as text
/// instead. This form is decoded for display (lossy for non-UTF-8 data);
/// the byte-exact counterpart is the hex section ([`hex_view`]) appended
/// after it.
fn raw_view(record: &MarcRecord) -> String {
    let raw = &record.raw;
    let mut lines = vec![format!(
        "LDR  {}",
        String::from_utf8_lossy(&raw[..LEADER_LEN.min(raw.len())])
    )];

    let base = record.leader.base_address;
    let data_end = raw.len().saturating_sub(1); // exclude the record terminator
    let mut walked = false;
    if (LEADER_LEN + 1..=data_end).contains(&base)
        && raw.get(base - 1) == Some(&crate::marc::FIELD_TERMINATOR)
    {
        let dir = &raw[LEADER_LEN..base - 1];
        let data = &raw[base..data_end];
        let entry_length = record.leader.entry_length();
        let (len_digits, start_digits) = (
            (record.leader.entry_map[0] - b'0') as usize,
            (record.leader.entry_map[1] - b'0') as usize,
        );
        if entry_length >= 5 && dir.len() % entry_length == 0 {
            walked = true;
            for chunk in dir.chunks(entry_length) {
                let tag = String::from_utf8_lossy(&chunk[..3]).into_owned();
                let readable = |digits: &[u8]| {
                    std::str::from_utf8(digits)
                        .ok()
                        .and_then(|s| s.parse::<usize>().ok())
                };
                let (length, start) = (
                    readable(&chunk[3..3 + len_digits]),
                    readable(&chunk[3 + len_digits..3 + len_digits + start_digits]),
                );
                match (length, start) {
                    (Some(l), Some(s))
                        if l > 0
                            && s + l <= data.len()
                            && data[s + l - 1] == crate::marc::FIELD_TERMINATOR =>
                    {
                        lines.push(format!(
                            "{}  {}",
                            tag,
                            raw_bytes_to_text(&data[s..s + l - 1])
                        ));
                    }
                    _ => {
                        walked = false;
                        break;
                    }
                }
            }
        }
    }
    if !walked {
        // The directory cannot be walked: dump the whole raw record.
        lines = vec![raw_bytes_to_text(raw)];
    }

    format!(
        "<details class=\"marc-raw\"><summary>Raw MARC (readable form — decoded for display)</summary><pre>{}</pre></details>\
         <details class=\"marc-raw\"><summary>Original bytes (hex) — byte-accurate</summary><pre>{}</pre></details>",
        html_text(&lines.join("\n")),
        hex_view(raw)
    )
}

/// The page for a file that is not ISO2709 at all. `bytes` is only used for
/// its length.
pub fn not_marc_page(path: &str, bytes: &[u8]) -> String {
    let mut body = record_css();
    body.push_str(&format!(
        "<div class=\"marc-head\"><h1 class=\"marc-title\">Not a MARC21 record</h1>\
         <p class=\"marc-sub\">{} bytes</p></div>\
         <div class=\"marc-notice\"><strong>This file does not look like a MARC record.</strong><br>\
         <code>{}</code><br>\
         The first bytes are not an ISO2709 leader: five digits followed by a \
         known character coding scheme were expected. The .mrc extension is \
         also used by other software, such as mIRC scripts.</div>",
        bytes.len(),
        html_text(path)
    ));
    body
}

/// The page for a record that could not be parsed, with the raw bytes as a
/// text fallback — never a blank or silent window (docs/architecture.md §9).
/// In a multi-record file the navigation bar is shown too, so a broken
/// record does not trap the reader (per-record isolation).
pub fn parse_error_page(
    path: &str,
    error: &ParseError,
    bytes: &[u8],
    record_number: usize,
    record_count: usize,
) -> String {
    let mut body = record_css();
    body.push_str(&format!(
        "<div class=\"marc-head\"><h1 class=\"marc-title\">Could not parse this record</h1>\
         <p class=\"marc-sub\">{}{} bytes</p></div>\
         <div class=\"marc-notice\"><strong>{}</strong><br><code>{}</code></div>\
         <details class=\"marc-raw\" open><summary>Raw content (text fallback)</summary>\
         <pre>{}</pre></details>",
        record_nav_html(record_number, record_count),
        bytes.len(),
        html_text(&error.to_string()),
        html_text(path),
        html_text(&raw_bytes_to_text(bytes))
    ));
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marc::{DataField, Leader, Subfield};

    /// Build one clean record (same layout as the parser tests) and parse
    /// it, so the rendered output comes from a real parse.
    fn record(fields: &[(&str, &str)]) -> MarcRecord {
        let mut directory = Vec::new();
        let mut data = Vec::new();
        for (tag, value) in fields {
            let mut field = Vec::new();
            if tag.starts_with("00") {
                field.extend_from_slice(value.as_bytes());
            } else {
                // "10" indicators, then $a value.
                field.extend_from_slice(b"10");
                field.push(crate::marc::SUBFIELD_DELIMITER);
                field.push(b'a');
                field.extend_from_slice(value.as_bytes());
            }
            field.push(crate::marc::FIELD_TERMINATOR);
            directory.extend_from_slice(
                format!("{}{:04}{:05}", tag, field.len(), data.len()).as_bytes(),
            );
            data.extend_from_slice(&field);
        }
        let base = LEADER_LEN + directory.len() + 1;
        let total = base + data.len() + 1;
        let leader = format!("{total:05}nam a22{base:05}   4500");
        let mut bytes = leader.into_bytes();
        bytes.extend(directory);
        bytes.push(crate::marc::FIELD_TERMINATOR);
        bytes.extend(data);
        bytes.push(crate::marc::RECORD_TERMINATOR);
        MarcRecord::parse(&bytes).unwrap()
    }

    #[test]
    fn test_tags_and_descriptions_are_shown() {
        let page = render_record(
            &record(&[("001", "12345"), ("245", "A Title :"), ("999", "Mystery")]),
            &RenderOptions::default(),
        );
        assert!(page.contains(">245</td>"), "{page}");
        assert!(page.contains("Title statement"), "{page}");
        assert!(page.contains(">001</td>"), "{page}");
        assert!(page.contains("Control number"), "{page}");
        // Unknown tags render with an honest label, not hidden.
        assert!(page.contains("unknown tag"), "{page}");
        // Descriptions can be turned off.
        let page = render_record(
            &record(&[("245", "A Title")]),
            &RenderOptions {
                show_raw_view: true,
                field_descriptions: false,
            },
        );
        assert!(!page.contains("Title statement"), "{page}");
    }

    #[test]
    fn test_indicators_and_subfield_codes() {
        let rec = record(&[("245", "A Title")]);
        let page = render_record(&rec, &RenderOptions::default());
        assert!(
            page.contains("<span class=\"marc-inds\" title=\"indicators\">10</span>"),
            "{page}"
        );
        assert!(
            page.contains(
                "<div class=\"marc-subfields\">\
                 <div class=\"marc-subfield-row\">\
                 <span class=\"marc-code\" title=\"Title proper\">$a</span>\
                 <div class=\"marc-subfield-content\">\
                 <span class=\"marc-sf-desc\">Title proper</span>\
                 <span class=\"marc-sf-value\">A Title</span></div></div></div>"
            ),
            "{page}"
        );
    }

    /// Like `record`, but each data field is given its subfields
    /// explicitly: (tag, &[(code, value), ...]).
    fn record_subfields(fields: &[(&str, &[(&str, &str)])]) -> MarcRecord {
        let mut directory = Vec::new();
        let mut data = Vec::new();
        for &(tag, subfields) in fields {
            let mut field = Vec::new();
            if tag.starts_with("00") {
                field.extend_from_slice(subfields[0].1.as_bytes());
            } else {
                field.extend_from_slice(b"10");
                for (code, value) in subfields {
                    field.push(crate::marc::SUBFIELD_DELIMITER);
                    field.push(code.as_bytes()[0]);
                    field.extend_from_slice(value.as_bytes());
                }
            }
            field.push(crate::marc::FIELD_TERMINATOR);
            directory.extend_from_slice(
                format!("{}{:04}{:05}", tag, field.len(), data.len()).as_bytes(),
            );
            data.extend_from_slice(&field);
        }
        let base = LEADER_LEN + directory.len() + 1;
        let total = base + data.len() + 1;
        let leader = format!("{total:05}nam a22{base:05}   4500");
        let mut bytes = leader.into_bytes();
        bytes.extend(directory);
        bytes.push(crate::marc::FIELD_TERMINATOR);
        bytes.extend(data);
        bytes.push(crate::marc::RECORD_TERMINATOR);
        MarcRecord::parse(&bytes).unwrap()
    }

    #[test]
    fn test_subfield_descriptions_are_field_specific() {
        // The same code means different things in different fields: the
        // tag is part of the lookup key.
        assert_eq!(subfield_description("100", 'a'), Some("Personal name"));
        assert_eq!(subfield_description("245", 'a'), Some("Title proper"));
        assert_eq!(
            subfield_description("650", 'a'),
            Some("Topical term or geographic name entry element")
        );
        assert_eq!(
            subfield_description("020", 'a'),
            Some("International Standard Book Number")
        );
        // And the same field reads its codes differently.
        assert_eq!(subfield_description("245", 'b'), Some("Remainder of title"));
        assert_eq!(
            subfield_description("245", 'c'),
            Some("Statement of responsibility")
        );
    }

    #[test]
    fn test_unknown_subfields_have_no_description() {
        // Not carried: no label, rather than a guess.
        assert_eq!(subfield_description("245", '9'), None);
        assert_eq!(subfield_description("999", 'a'), None);
        assert_eq!(subfield_description("650", 'q'), None);
    }

    #[test]
    fn test_subfield_descriptions_are_rendered_with_code_and_value() {
        let rec = record_subfields(&[("245", &[("a", "A Title :"), ("c", "by Someone.")])]);
        let page = render_record(&rec, &RenderOptions::default());
        // The label and its value sit in one content group, the label
        // first (it stacks above the value); the code is beside them.
        assert!(
            page.contains(
                "<div class=\"marc-subfield-content\">\
                 <span class=\"marc-sf-desc\">Title proper</span>\
                 <span class=\"marc-sf-value\">A Title :</span></div>"
            ),
            "{page}"
        );
        let a = page
            .find("<span class=\"marc-code\" title=\"Title proper\">$a</span>")
            .expect("$a with tooltip");
        let group = page
            .find("marc-subfield-content")
            .expect("the content group");
        let c = page.find("$c").expect("$c");
        assert!(a < group && group < c, "{page}");
        assert!(page.contains("Statement of responsibility"), "{page}");
    }

    #[test]
    fn test_a_multiline_value_stays_one_wrappable_value() {
        // Newlines in a value are preserved (white-space: pre-wrap shows
        // them); the value stays a single span in its content group.
        let rec = record_subfields(&[("500", &[("a", "line one\nline two")])]);
        let page = render_record(&rec, &RenderOptions::default());
        assert!(
            page.contains("<span class=\"marc-sf-value\">line one\nline two</span>"),
            "{page}"
        );
    }

    #[test]
    fn test_each_subfield_is_one_row_and_the_field_is_one_entry() {
        let rec = record_subfields(&[("245", &[("a", "A Title :"), ("c", "by Someone.")])]);
        let page = render_record(&rec, &RenderOptions::default());
        // One row per subfield, inside one container for the field.
        assert_eq!(
            page.matches("<div class=\"marc-subfields\">").count(),
            1,
            "{page}"
        );
        assert_eq!(
            page.matches("<div class=\"marc-subfield-row\">").count(),
            2,
            "one row per subfield"
        );
        assert_eq!(
            page.matches("<div class=\"marc-subfield-content\">")
                .count(),
            2,
            "one content group per subfield"
        );
        // The tag and the field description appear once for the whole
        // field, not once per subfield (the cell text, not the tooltip).
        assert_eq!(
            page.matches("<td class=\"marc-tag\" title=\"field 245\">245</td>")
                .count(),
            1,
            "{page}"
        );
        assert_eq!(page.matches(">Title statement</td>").count(), 1, "{page}");
    }

    #[test]
    fn test_260_renders_its_subfields_in_order() {
        let rec = record_subfields(&[(
            "260",
            &[
                ("a", "Cambridge :"),
                ("b", "University Press,"),
                ("c", "2005."),
            ],
        )]);
        let page = render_record(&rec, &RenderOptions::default());
        assert_eq!(
            page.matches("<div class=\"marc-subfield-row\">").count(),
            3,
            "{page}"
        );
        // Source order: place, publisher, date.
        let place = page.find("Cambridge :").expect("place");
        let publisher = page.find("University Press,").expect("publisher");
        let date = page.find("2005.").expect("date");
        assert!(place < publisher && publisher < date, "{page}");
    }

    #[test]
    fn test_empty_subfield_value_keeps_its_row() {
        let rec = record_subfields(&[("245", &[("a", ""), ("c", "by Someone.")])]);
        let page = render_record(&rec, &RenderOptions::default());
        // The empty $a is still a row with its code and an empty value.
        assert_eq!(
            page.matches("<div class=\"marc-subfield-row\">").count(),
            2,
            "{page}"
        );
        assert!(
            page.contains("<span class=\"marc-sf-value\"></span>"),
            "the empty value span is rendered, not dropped: {page}"
        );
    }

    #[test]
    fn test_unknown_subfields_render_the_bare_code() {
        let rec = record_subfields(&[("999", &[("a", "Local data")])]);
        let page = render_record(&rec, &RenderOptions::default());
        // Unknown (tag, code): no description element at all (never a
        // fabricated label), and the value still in its content group,
        // aligned with the other rows.
        assert!(
            page.contains(
                "<span class=\"marc-code\">$a</span>\
                 <div class=\"marc-subfield-content\">\
                 <span class=\"marc-sf-value\">Local data</span></div>"
            ),
            "{page}"
        );
        let table = &page[..page.find("<details").unwrap_or(page.len())];
        assert!(
            !table.contains("marc-sf-desc"),
            "no description without a known meaning: {page}"
        );
    }

    #[test]
    fn test_repeated_subfields_each_get_their_label_in_order() {
        let rec = record_subfields(&[(
            "650",
            &[("a", "Insects"), ("x", "Evolution"), ("a", "Fossils")],
        )]);
        let page = render_record(&rec, &RenderOptions::default());
        // Each repetition is labelled, and the values keep source order.
        let first = page.find("Insects").expect("first $a");
        let general = page.find("General subdivision").expect("$x label");
        let evolution = page.find("Evolution").expect("$x value");
        let second = page.find("Fossils").expect("second $a");
        assert!(
            first < general && general < evolution && evolution < second,
            "{page}"
        );
        // Two visible $a labels: one per repetition (the tooltip is not
        // counted).
        assert_eq!(
            page.matches(
                "<span class=\"marc-sf-desc\">Topical term or geographic name entry element</span>"
            )
            .count(),
            2,
            "{page}"
        );
        // And each repetition is its own row.
        assert_eq!(
            page.matches("<div class=\"marc-subfield-row\">").count(),
            3,
            "{page}"
        );
    }

    #[test]
    fn test_descriptions_do_not_change_the_raw_view() {
        // The raw section shows the record as stored: no labels there.
        let rec = record_subfields(&[("245", &[("a", "A Title")])]);
        let page = render_record(&rec, &RenderOptions::default());
        let raw_at = page.find("marc-raw").expect("raw section");
        let label_at = page.find("marc-sf-desc").expect("labelled subfield");
        assert!(raw_at > label_at, "the raw section comes after the fields");
        let raw = &page[raw_at..];
        assert!(!raw.contains("marc-sf-desc"), "{page}");
        assert!(!raw.contains("Title proper"), "{page}");
    }

    #[test]
    fn test_values_are_escaped() {
        let rec = record(&[("245", "<script>alert(1)</script>")]);
        let page = render_record(&rec, &RenderOptions::default());
        assert!(!page.contains("<script>"), "{page}");
        assert!(page.contains("&lt;script&gt;"), "{page}");
    }

    #[test]
    fn test_control_fields_and_008_labels() {
        let rec = record(&[
            ("001", "12345"),
            ("008", "040726s2005    enka     b    001 0 eng  "),
        ]);
        let page = render_record(&rec, &RenderOptions::default());
        assert!(page.contains("marc-control-data\">12345"), "{page}");
        // The labelled 008 breakdown.
        assert!(page.contains("Language:</span> eng"), "{page}");
        assert!(page.contains("Date 1:</span> 2005"), "{page}");
        assert!(page.contains("Place:</span> enk"), "{page}");
        assert!(page.contains("Index:</span> 1"), "{page}");
        assert!(page.contains("Literary form:</span> 0"), "{page}");
        // A short 008 gets no breakdown, only the raw text.
        let rec = record(&[("008", "short")]);
        let page = render_record(&rec, &RenderOptions::default());
        assert!(!page.contains("marc-008\">"), "{page}");
    }

    #[test]
    fn test_marc8_notice() {
        // A UTF-8 record has no notice.
        let page = render_record(&record(&[("245", "Title")]), &RenderOptions::default());
        assert!(!page.contains("MARC-8 record"), "{page}");

        // A MARC-8 record (leader/09 blank) with a non-UTF-8 value: notice,
        // no parser warning.
        let mut directory = Vec::new();
        let mut data = Vec::new();
        let mut field = vec![b'1', b'0', crate::marc::SUBFIELD_DELIMITER, b'a', 0xE9];
        field.push(crate::marc::FIELD_TERMINATOR);
        // tag 245, length 6, start 0.
        directory.extend_from_slice(b"245000600000");
        data.extend_from_slice(&field);
        let base = LEADER_LEN + directory.len() + 1;
        let total = base + data.len() + 1;
        let leader = format!("{total:05}nam  22{base:05}   4500");
        let mut bytes = leader.into_bytes();
        bytes.extend(directory);
        bytes.push(crate::marc::FIELD_TERMINATOR);
        bytes.extend(data);
        bytes.push(crate::marc::RECORD_TERMINATOR);
        let rec = MarcRecord::parse(&bytes).unwrap();
        assert_eq!(rec.leader.encoding(), Encoding::Marc8);
        assert!(
            rec.warnings.is_empty(),
            "MARC-8 does not warn: {:?}",
            rec.warnings
        );
        let page = render_record(&rec, &RenderOptions::default());
        assert!(page.contains("MARC-8 record"), "{page}");
        assert!(page.contains("Converted to Unicode"), "{page}");
        assert!(page.contains("decomposed form"), "{page}");
    }

    #[test]
    fn test_warnings_are_listed() {
        let mut rec = record(&[("245", "Title")]);
        rec.warnings.push(ParseWarning {
            kind: crate::marc::ParseWarningKind::CrlfStripped { values: 2 },
        });
        let page = render_record(&rec, &RenderOptions::default());
        assert!(page.contains("Repaired while parsing"), "{page}");
        assert!(page.contains("CR/LF stripped from 2 values"), "{page}");
    }

    #[test]
    fn test_raw_view_shows_the_original_structure() {
        let rec = record(&[("245", "A Title"), ("650", "Subject")]);
        let page = render_record(&rec, &RenderOptions::default());
        assert!(page.contains("Raw MARC (readable form"), "{page}");
        assert!(page.contains("Original bytes (hex)"), "{page}");
        assert!(page.contains("LDR  "), "{page}");
        assert!(page.contains("245  10 $aA Title"), "{page}");
        assert!(page.contains("650  10 $aSubject"), "{page}");
        // Raw view can be turned off.
        let page = render_record(
            &rec,
            &RenderOptions {
                show_raw_view: false,
                field_descriptions: true,
            },
        );
        assert!(!page.contains("marc-raw"), "{page}");
    }

    /// The hex pairs of a rendered hex view, parsed from the fixed-width
    /// columns (offset, then 16 two-digit groups).
    fn hex_pairs(view: &str) -> Vec<u8> {
        let mut out = Vec::new();
        for line in view.lines() {
            if line.len() < 10 || !line[..8].chars().all(|c| c.is_ascii_hexdigit()) {
                continue; // the truncation notice, not a row
            }
            for i in 0..16 {
                let at = 10 + i * 3;
                if let Some(pair) = line.get(at..at + 2) {
                    if let Ok(byte) = u8::from_str_radix(pair, 16) {
                        out.push(byte);
                    }
                }
            }
        }
        out
    }

    #[test]
    fn test_hex_view_shows_every_byte_in_order() {
        // A byte soup: all byte values, MARC-8-ish high bytes, invalid
        // UTF-8, control bytes and the MARC separators.
        let mut bytes: Vec<u8> = (0..=255u8).collect();
        bytes.extend_from_slice(b"caf\xE2 \x1F a\x1E\x1D");
        let view = hex_view(&bytes);
        assert_eq!(hex_pairs(&view), bytes, "every byte, in order");
    }

    #[test]
    fn test_hex_view_offsets_are_zero_based_hex_and_increment() {
        let view = hex_view(&[0u8; 40]); // 2.5 rows
        let offsets: Vec<&str> = view.lines().map(|l| &l[..8]).collect();
        assert_eq!(offsets, vec!["00000000", "00000010", "00000020"]);
        // The last row holds the remaining 8 bytes; the rest is padding.
        assert_eq!(hex_pairs(&view).len(), 40);
    }

    #[test]
    fn test_hex_view_ascii_column_is_an_escaped_printable_preview() {
        // Non-printable bytes (the MARC separators, NUL) and non-ASCII
        // bytes (UTF-8 é, invalid 0xFF) become '.', never a decoding.
        let view = hex_view(b"AB\x00\x1F\x1E\xC3\xA9\xFF CD");
        assert!(view.contains("AB...... CD"), "{view}");
        // Markup characters are escaped: the preview cannot break out of
        // the page.
        let view = hex_view(b"<b>&");
        assert!(view.contains("&lt;b&gt;&amp;"), "{view}");
        assert!(!view.contains("<b>"), "{view}");
    }

    #[test]
    fn test_hex_view_of_a_record_keeps_the_separators() {
        // The record's own bytes: leader, directory, field and record
        // terminators and the subfield delimiter are all in the dump.
        let rec = record(&[("245", "A Title")]);
        let view = hex_view(&rec.raw);
        assert_eq!(hex_pairs(&view), rec.raw);
        assert!(rec.raw.contains(&0x1E), "fixture has a field terminator");
        assert!(
            rec.raw.ends_with(&[0x1D]),
            "fixture ends with the record terminator"
        );
    }

    #[test]
    fn test_hex_view_cuts_at_a_stated_limit() {
        let mut bytes = vec![b'A'; MAX_HEX_BYTES + 32];
        // A recognizable tail that must NOT be in the hex view.
        bytes.extend_from_slice(b"__TAIL__");
        let view = hex_view(&bytes);
        assert_eq!(
            hex_pairs(&view).len(),
            MAX_HEX_BYTES,
            "exactly the cap is shown"
        );
        let notice = format!("{} of {} bytes shown", MAX_HEX_BYTES, bytes.len());
        assert!(view.contains(&notice), "the cut is stated: {view}");
        assert!(!view.contains("__TAIL__"), "{view}");
    }

    #[test]
    fn test_both_raw_sections_are_rendered_and_distinct() {
        let rec = record(&[("245", "A Title")]);
        let page = render_record(&rec, &RenderOptions::default());
        let readable = page
            .find("Raw MARC (readable form")
            .expect("readable section");
        let hex = page.find("Original bytes (hex)").expect("hex section");
        assert!(readable < hex, "the hex section follows the readable one");
        // The readable form shows decoded structure; the hex section shows
        // the byte-accurate dump (offsets).
        assert!(page.contains("245  10 $aA Title"), "{page}");
        assert!(page.contains("00000000  "), "{page}");
        // Both ride the show_raw_view option (checked by the existing
        // off-test: no marc-raw section at all).
    }

    #[test]
    fn test_record_page_header() {
        let rec = record(&[("001", "1"), ("245", "A Title :")]);
        let page = record_page(&rec, 0, 1, &[], &[], &RenderOptions::default());
        assert!(
            page.contains("<h1 class=\"marc-title\">A Title :</h1>"),
            "{page}"
        );
        assert!(page.contains("2 fields"), "{page}");
        assert!(page.contains("UTF-8 encoding"), "{page}");
        assert!(!page.contains("Record 1 of"), "{page}");

        // A multi-record file shows the navigation bar.
        let page = record_page(&rec, 2, 120, &[], &[], &RenderOptions::default());
        assert!(page.contains("Record 3 of 120"), "{page}");
        assert!(
            page.contains("id=\"marc-lister-recnav\" data-count=\"120\""),
            "{page}"
        );
        assert!(page.contains("data-direction=\"prev\""), "{page}");
        assert!(page.contains("data-direction=\"next\""), "{page}");
        assert!(page.contains("Shift+N / Shift+P"), "{page}");

        // Walk-level warnings are shown too.
        let page = record_page(
            &rec,
            0,
            1,
            &[ParseWarning {
                kind: crate::marc::ParseWarningKind::RecordLengthRepaired {
                    declared: 100,
                    actual: 99,
                },
            }],
            &[],
            &RenderOptions::default(),
        );
        assert!(page.contains("Repaired while reading the file"), "{page}");
        assert!(page.contains("record length 100 repaired to 99"), "{page}");

        // No 245: the header falls back.
        let rec = record(&[("001", "1")]);
        let page = record_page(&rec, 0, 1, &[], &[], &RenderOptions::default());
        assert!(page.contains("MARC21 record</h1>"), "{page}");
    }

    #[test]
    fn test_not_marc_page() {
        let page = not_marc_page("script.mrc", b"; mIRC script");
        assert!(page.contains("Not a MARC21 record"), "{page}");
        assert!(page.contains("mIRC"), "{page}");
        assert!(page.contains("13 bytes"), "{page}");
        assert!(page.contains("<code>script.mrc</code>"), "{page}");
    }

    #[test]
    fn test_parse_error_page_has_a_raw_fallback() {
        let error = ParseError {
            kind: crate::marc::ParseErrorKind::Truncated,
            offset: 42,
            detail: "no record terminator (0x1D) found".to_string(),
        };
        let mut bytes = b"00968nam a2200265 i 4500".to_vec();
        bytes.extend_from_slice(b"garbage without terminators");
        let page = parse_error_page("broken.mrc", &error, &bytes, 0, 1);
        assert!(page.contains("Could not parse this record"), "{page}");
        assert!(page.contains("truncated record at byte 42"), "{page}");
        assert!(page.contains("Raw content (text fallback)"), "{page}");
        assert!(page.contains("garbage without terminators"), "{page}");
        assert!(
            page.contains(" open>"),
            "the fallback starts expanded: {page}"
        );
    }

    /// A real record renders with its title, descriptions and raw view.
    #[test]
    fn test_real_world_loc_record_renders() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/evolution-of-insects-loc-185739055.mrc");
        let bytes = std::fs::read(&path).unwrap();
        let rec = MarcRecord::parse(&bytes).unwrap();
        let page = record_page(&rec, 0, 1, &[], &[], &RenderOptions::default());
        assert!(page.contains("Evolution of the insects /"), "{page}");
        assert!(page.contains("Grimaldi, David A."), "{page}");
        assert!(page.contains("Title statement"), "{page}");
        assert!(page.contains("Language:</span> eng"), "{page}");
        assert!(page.contains("18 fields"), "{page}");
        assert!(
            page.contains("245  10 $aEvolution of the insects /"),
            "{page}"
        );
        assert!(!page.contains("Repaired"), "{page}");
    }

    #[test]
    fn test_an_empty_data_field_renders() {
        // A data field whose payload is only indicators (repaired input):
        // rendered without subfields, not a panic. Built directly, because
        // the byte builder always writes a subfield. With no 245 value, the
        // header falls back to a generic title.
        let rec = MarcRecord {
            raw: Vec::new(),
            leader: Leader {
                record_length: 0,
                record_status: b'n',
                record_type: b'a',
                bibliographic_level: b'm',
                character_coding: b'a',
                base_address: 0,
                entry_map: *b"4500",
                raw: [b'0'; LEADER_LEN],
            },
            fields: vec![Field::Data(DataField {
                tag: "245".into(),
                indicator1: '1',
                indicator2: '0',
                subfields: vec![Subfield {
                    code: 'a',
                    value: String::new(),
                }],
            })],
            warnings: Vec::new(),
        };
        let page = render_record(&rec, &RenderOptions::default());
        assert!(page.contains(">245</td>"), "{page}");
        assert!(page.contains("title=\"indicators\">10</span>"), "{page}");
        // An empty value is a row like any other, not a dropped one.
        assert!(
            page.contains(
                "<div class=\"marc-subfield-content\">\
                 <span class=\"marc-sf-desc\">Title proper</span>\
                 <span class=\"marc-sf-value\"></span></div>"
            ),
            "{page}"
        );
        // And with no 245 at all, the page header falls back.
        let no_245 = MarcRecord {
            fields: Vec::new(),
            ..rec
        };
        let page = record_page(&no_245, 0, 1, &[], &[], &RenderOptions::default());
        assert!(page.contains("MARC21 record</h1>"), "{page}");
    }

    #[test]
    fn test_record_navigation_bar() {
        let rec = record(&[("245", "A Title")]);
        // Single record: no bar at all. (The stylesheet always mentions
        // the id; the bar itself is the id attribute.)
        let page = record_page(&rec, 0, 1, &[], &[], &RenderOptions::default());
        assert!(!page.contains("id=\"marc-lister-recnav\""), "{page}");

        // First of three: previous disabled, next enabled.
        let page = record_page(&rec, 0, 3, &[], &[], &RenderOptions::default());
        assert!(page.contains("Record 1 of 3"), "{page}");
        assert!(page.contains("data-direction=\"prev\" disabled"), "{page}");
        assert!(page.contains("data-direction=\"next\">Next"), "{page}");

        // Middle: both enabled.
        let page = record_page(&rec, 1, 3, &[], &[], &RenderOptions::default());
        assert!(
            page.contains("data-direction=\"prev\">&#8249; Previous"),
            "{page}"
        );
        assert!(page.contains("data-direction=\"next\">Next"), "{page}");

        // Last: next disabled.
        let page = record_page(&rec, 2, 3, &[], &[], &RenderOptions::default());
        assert!(page.contains("data-direction=\"next\" disabled"), "{page}");
    }

    #[test]
    fn test_file_errors_are_listed() {
        let rec = record(&[("245", "A Title")]);
        let errors = [(
            5usize,
            ParseError {
                kind: crate::marc::ParseErrorKind::MalformedLeader,
                offset: 900,
                detail: "leader bytes 0..5 (record length) are not numeric".to_string(),
            },
        )];
        let page = record_page(&rec, 0, 5, &[], &errors, &RenderOptions::default());
        assert!(page.contains("Reading stopped early"), "{page}");
        assert!(page.contains("record 6: malformed leader"), "{page}");
        assert!(page.contains("are not numeric"), "{page}");
    }

    #[test]
    fn test_parse_error_page_keeps_navigation() {
        let error = ParseError {
            kind: crate::marc::ParseErrorKind::Truncated,
            offset: 42,
            detail: "no record terminator (0x1D) found".to_string(),
        };
        // In a multi-record file the broken record does not trap the
        // reader: the bar is there to move on.
        let page = parse_error_page("broken.mrc", &error, b"junk", 1, 3);
        assert!(page.contains("id=\"marc-lister-recnav\""), "{page}");
        assert!(page.contains("Record 2 of 3"), "{page}");
        // Single record: no bar.
        let page = parse_error_page("broken.mrc", &error, b"junk", 0, 1);
        assert!(!page.contains("id=\"marc-lister-recnav\""), "{page}");
    }
}
