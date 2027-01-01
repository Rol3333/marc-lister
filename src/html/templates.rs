//! The shell of every page MARC Lister shows: colours, fonts, zoom, bars,
//! the settings and help panels, and the page script that talks to the host.
//!
//! This file is derived from MDView's `src/markdown.rs`
//! (https://github.com/rweijnen/MDView, MPL-2.0): the Markdown rendering half
//! was removed; the format-agnostic page shell was kept and renamed.
//! Markdown-specific settings (code fonts, remote images, network files,
//! registration) were removed with it.
// Modified for MARC Lister (https://github.com/Rol3333/marc-lister), 2026.

/// A bar at the top of a document (Outlook-style), offered by MARC Lister,
/// never by the document. The user's choice is posted as
/// `{type:'bar', bar, choice}`; the host acts on it only if it offered that
/// bar on the page (#40).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    pub id: &'static str,
    pub text: String,
    pub buttons: Vec<BarButton>,
    pub show: BarShow,
    /// Has a close button ([x], choice `close`).
    pub closable: bool,
}

/// The answer posted by a bar's close button.
pub const CLOSE_CHOICE: &str = "close";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarButton {
    pub choice: &'static str,
    pub label: &'static str,
    /// Remove the bar right away (the host does not reload the page).
    pub closes_bar: bool,
}

/// When a bar appears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarShow {
    /// As soon as the page is shown.
    Now,
}

/// Mark of the Web (#24): shown instead of a downloaded document until the
/// user chooses to open it.
pub const DOWNLOAD_GATE: &str = "download-gate";

/// Zoom levels in percent for Ctrl+mouse wheel, Ctrl+Plus and Ctrl+Minus
/// (#16): the same steps as Edge.
pub const ZOOM_STEPS: [u32; 17] = [
    25, 33, 50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400, 500,
];
pub const DEFAULT_ZOOM: u32 = 100;

pub fn is_zoom_step(percent: u32) -> bool {
    ZOOM_STEPS.contains(&percent)
}

/// The zoom after the user's zoom key or wheel: `"in"`, `"out"` or `"reset"`.
/// `None` for anything else. At the ends it stays where it is.
pub fn next_zoom(current: u32, direction: &str) -> Option<u32> {
    match direction {
        "in" => Some(
            ZOOM_STEPS
                .iter()
                .copied()
                .find(|&s| s > current)
                .unwrap_or(ZOOM_STEPS[ZOOM_STEPS.len() - 1]),
        ),
        "out" => Some(
            ZOOM_STEPS
                .iter()
                .rev()
                .copied()
                .find(|&s| s < current)
                .unwrap_or(ZOOM_STEPS[0]),
        ),
        "reset" => Some(DEFAULT_ZOOM),
        _ => None,
    }
}

/// JSON for `PostWebMessageAsJson`: the page applies this zoom.
pub fn zoom_message(percent: u32) -> String {
    format!(r#"{{"type":"zoom","percent":{percent}}}"#)
}

/// Fonts for the page (#50). An empty font name means MARC Lister's own
/// default. (MDView also had a code font and size; MARC pages use a fixed
/// monospace stack for raw views instead.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontSettings {
    pub text_font: String,
    pub text_size: u32,
    /// Empty: the same font as the text.
    pub heading_font: String,
}

pub const DEFAULT_TEXT_SIZE: u32 = 14;
pub const MIN_FONT_SIZE: u32 = 8;
pub const MAX_FONT_SIZE: u32 = 48;

impl Default for FontSettings {
    fn default() -> Self {
        FontSettings {
            text_font: String::new(),
            text_size: DEFAULT_TEXT_SIZE,
            heading_font: String::new(),
        }
    }
}

/// A font family name as Windows reports it: letters, digits, spaces and
/// `-_.&'()`, at most 64 characters. Nothing else can reach the page's CSS.
pub fn is_font_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= 64
        && name.trim() == name
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " -_.&'()".contains(c))
}

pub fn is_font_size(size: u32) -> bool {
    (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&size)
}

/// How MARC Lister's pages look, from the user's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLook {
    /// Zoom of the whole page, one of `ZOOM_STEPS` (#16).
    pub zoom: u32,
    /// Fonts for the document (#50).
    pub fonts: FontSettings,
}

impl Default for PageLook {
    fn default() -> Self {
        PageLook {
            zoom: DEFAULT_ZOOM,
            fonts: FontSettings::default(),
        }
    }
}

/// The settings panel (#50), part of the page script (it runs inside the
/// page's IIFE, where `webview` is set). MARC Lister sends `showSettings`
/// with the saved settings and the installed fonts; the panel previews font
/// changes live through the page's CSS variables, and Save sends
/// `saveSettings`. MARC Lister answers `settingsSaved` or `settingsError`
/// (shown in the panel). Built in a closed shadow root, so the document's
/// CSS can't restyle or relabel it; every text from MARC Lister is set with
/// `textContent`.
const SETTINGS_SCRIPT: &str = r##"
if (webview) (function() {
    var DEFAULT_TEXT = '-apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif';
    var VARS = ['--marc-lister-text-font', '--marc-lister-text-size', '--marc-lister-heading-font'];
    var PRESETS = [
        {px: 12, glyph: 'a', name: 'Small text', css: 'font-size:13px'},
        {px: 14, glyph: 'A', name: 'Normal text', css: 'font-size:16px'},
        {px: 17, glyph: 'A', name: 'Large text', css: 'font-size:20px;font-weight:700'}
    ];
    var TEXT_SIZES = [8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 28, 32, 40, 48];
    var root = document.documentElement.style;
    var open = null;

    var CSS = [
        ':host{all:initial}',
        '.scrim{position:fixed;inset:0;z-index:2147483647;display:flex;align-items:flex-start;justify-content:center;padding:32px 16px;box-sizing:border-box;background:rgba(27,31,36,.35);overflow:auto;font-family:"Segoe UI",-apple-system,Helvetica,Arial,sans-serif;font-size:14px;line-height:1.45;color:#24292e}',
        '.dark.scrim{background:rgba(0,0,0,.55);color:#d4d4d4}',
        '.box{width:560px;max-width:100%;background:#fff;border:1px solid #d0d7de;border-radius:8px;box-shadow:0 8px 32px rgba(0,0,0,.28)}',
        '.dark .box{background:#252526;border-color:#454545}',
        '.head{display:flex;align-items:center;gap:12px;padding:16px 20px;border-bottom:1px solid #d0d7de}',
        '.dark .head,.dark .foot{border-color:#454545}',
        '.head h2{margin:0;font-size:18px;font-weight:600}',
        '.muted{font-size:12px;color:#57606a}.dark .muted{color:#a3abb4}',
        '.body{display:flex;flex-direction:column;gap:22px;padding:20px}',
        'section{display:flex;flex-direction:column;gap:8px}',
        'h3{margin:0;font-size:14px;font-weight:600}',
        '.row{display:flex;align-items:center;gap:8px;flex-wrap:wrap}',
        'button,select,input{font:inherit;color:inherit}',
        'button{cursor:pointer}',
        '.seg{min-height:36px;min-width:44px;padding:4px 14px;border-radius:4px;border:1px solid #d0d7de;background:#fff}',
        '.dark .seg{border-color:#454545;background:#252526}',
        '.seg[aria-pressed="true"]{border:2px solid #0969da;background:#ddf4ff;color:#0550ae;font-weight:600}',
        '.dark .seg[aria-pressed="true"]{border-color:#4493f8;background:#13294a;color:#cfe3ff}',
        '.btn{min-height:32px;min-width:88px;padding:4px 14px;border-radius:4px;border:1px solid #d0d7de;background:#fff}',
        '.dark .btn{border-color:#454545;background:#252526}',
        '.primary{background:#0969da;border-color:#0969da;color:#fff;font-weight:600}',
        '.dark .primary{background:#1f6feb;border-color:#1f6feb;color:#fff}',
        '.primary:disabled{opacity:.6;cursor:default}',
        '.close{width:32px;height:32px;border:none;border-radius:4px;background:transparent;display:flex;align-items:center;justify-content:center}',
        '.adv{align-self:flex-start;display:flex;align-items:center;gap:6px;min-height:32px;padding:4px 0;border:none;background:transparent;font-weight:600}',
        '.adv svg{transition:transform .15s}.adv[aria-expanded="true"] svg{transform:rotate(90deg)}',
        '.grid{display:grid;grid-template-columns:96px minmax(0,1fr) 150px;gap:10px 12px;align-items:center;padding:12px;border:1px solid #d0d7de;border-radius:6px;background:#f6f8fa}',
        '.dark .grid{border-color:#454545;background:#1e1e1e}',
        'select{min-height:32px;width:100%;box-sizing:border-box;padding:4px 8px;border:1px solid #d0d7de;border-radius:4px;background:#fff;font-size:14px}',
        '.dark select{border-color:#454545;background:#252526}',
        '.sep{height:1px;background:#d0d7de}.dark .sep{background:#454545}',
        '.check{display:flex;align-items:flex-start;gap:10px;cursor:pointer;min-height:32px}',
        '.check input{width:18px;height:18px;margin:1px 0 0;accent-color:#0969da}',
        '.dark .check input{accent-color:#4493f8}',
        '.stack{display:flex;flex-direction:column;gap:2px}',
        '.strong{font-weight:600}',
        '.notes{padding:10px 12px;border:1px solid #d4a72c;border-radius:6px;background:#fff8c5;font-size:13px}',
        '.dark .notes{border-color:#6b5b2a;background:#3b3420}',
        '.error{margin:0 20px 4px;padding:10px 12px;border:1px solid #ff8182;border-radius:6px;background:#ffebe9;color:#82071e;font-size:13px;white-space:pre-line;overflow-wrap:anywhere}',
        '.dark .error{border-color:#a4282f;background:#3a1d1f;color:#ffc1bd}',
        '.foot{display:flex;justify-content:flex-end;gap:8px;padding:14px 20px;border-top:1px solid #d0d7de}',
        ':focus-visible{outline:2px solid #0969da;outline-offset:2px}.dark :focus-visible{outline-color:#4493f8}',
        '[hidden]{display:none!important}'
    ].join('\n');

    function el(tag, props, children) {
        var e = document.createElement(tag);
        Object.keys(props || {}).forEach(function(k) {
            var v = props[k];
            if (k === 'text') e.textContent = v;
            else if (k === 'className') e.className = v;
            else if (k === 'style') e.style.cssText = v;
            else if (k.indexOf('on') === 0) e.addEventListener(k.slice(2), v);
            else if (v !== null && v !== undefined && v !== false) e.setAttribute(k, v === true ? '' : String(v));
        });
        (children || []).forEach(function(c) { if (c) e.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); });
        return e;
    }
    function svg(path, size) {
        var ns = 'http://www.w3.org/2000/svg';
        var s = document.createElementNS(ns, 'svg');
        s.setAttribute('width', size); s.setAttribute('height', size);
        s.setAttribute('viewBox', '0 0 14 14'); s.setAttribute('fill', 'none');
        s.setAttribute('stroke', 'currentColor'); s.setAttribute('stroke-width', '1.6');
        s.setAttribute('stroke-linecap', 'round'); s.setAttribute('stroke-linejoin', 'round');
        s.setAttribute('aria-hidden', 'true');
        var p = document.createElementNS(ns, 'path'); p.setAttribute('d', path); s.appendChild(p);
        return s;
    }
    function fontCss(name, stack) { return name ? '"' + name + '", ' + stack : stack; }

    function preview(s) {
        root.setProperty('--marc-lister-text-font', fontCss(s.textFont, DEFAULT_TEXT));
        root.setProperty('--marc-lister-text-size', s.textSize + 'px');
        root.setProperty('--marc-lister-heading-font', s.headingFont ? fontCss(s.headingFont, DEFAULT_TEXT) : 'var(--marc-lister-text-font)');
    }
    // Colour variables set by the preview (#68), removed with the fonts'.
    var colourVars = [];
    function previewColours(palette) {
        Object.keys(palette).forEach(function(k) {
            root.setProperty(k, palette[k]);
            if (colourVars.indexOf(k) < 0) colourVars.push(k);
        });
    }
    function unpreview() {
        VARS.concat(colourVars).forEach(function(v) { root.removeProperty(v); });
        colourVars = [];
    }

    function close(keepPreview) {
        if (!open) return;
        if (!keepPreview) unpreview();
        open.host.remove();
        panelClosed();
        var back = open.back;
        open = null;
        if (back && back.focus) back.focus();
    }

    function show(m) {
        if (open || panels) return;
        var s = {};
        Object.keys(m.settings).forEach(function(k) { s[k] = m.settings[k]; });
        var fonts = (m.fonts || []).map(function(f) { return f.name; });
        var host = el('div', {'data-marc-lister-settings': ''});
        var shadow = host.attachShadow({mode: 'closed'});
        shadow.appendChild(el('style', {text: CSS}));

        function seg(label, pressed, onclick, extra) {
            return el('button', {type: 'button', className: 'seg', 'aria-pressed': pressed ? 'true' : 'false', 'aria-label': extra && extra.name, style: extra && extra.css, onclick: onclick}, [label]);
        }
        function select(label, value, options, onchange, font) {
            var sel = el('select', {'aria-label': label, onchange: function() { onchange(sel.value); }, style: font ? 'font-family:' + font : null});
            var found = false;
            options.forEach(function(o) {
                var opt = el('option', {value: o.value, style: o.font ? 'font-family:' + o.font : null}, [o.label]);
                if (o.value === String(value)) { opt.selected = true; found = true; }
                sel.appendChild(opt);
            });
            if (!found) {
                var keep = el('option', {value: String(value)}, [String(value) + ' (not installed)']);
                keep.selected = true;
                sel.appendChild(keep);
            }
            return sel;
        }
        function fontOptions(list, defaultLabel) {
            return [{value: '', label: defaultLabel}].concat(list.map(function(n) {
                return {value: n, label: n, font: fontCss(n, 'sans-serif')};
            }));
        }

        var sizeRow = el('div', {className: 'row', role: 'group', 'aria-label': 'Font size'});
        var custom = el('span', {className: 'muted', text: 'Custom (set under Advanced)'});
        var advBody = el('div', {});
        var advButton = el('button', {type: 'button', className: 'adv', 'aria-expanded': 'false'}, [svg('M5 3l4 4-4 4', 12), 'Advanced: fonts per kind of text']);
        var themeRow = el('div', {className: 'row', role: 'group', 'aria-label': 'Colours'});
        var error = el('div', {className: 'error', role: 'alert', hidden: true});
        var save = el('button', {type: 'button', className: 'btn primary', text: 'Save'});
        var cancel = el('button', {type: 'button', className: 'btn', text: 'Cancel'});

        function renderSizes() {
            sizeRow.textContent = '';
            PRESETS.forEach(function(p) {
                sizeRow.appendChild(seg(p.glyph, s.textSize === p.px, function() { s.textSize = p.px; changed(); }, p));
            });
            custom.hidden = PRESETS.some(function(p) { return p.px === s.textSize; });
            sizeRow.appendChild(custom);
        }
        function renderAdvanced() {
            advBody.textContent = '';
            if (advButton.getAttribute('aria-expanded') !== 'true') return;
            var grid = el('div', {className: 'grid'}, [
                el('span', {}), el('span', {className: 'muted', text: 'Font'}), el('span', {className: 'muted', text: 'Size'}),
                el('span', {className: 'strong', text: 'Text'}),
                select('Text font', s.textFont, fontOptions(fonts, 'Segoe UI (default)'), function(v) { s.textFont = v; changed(); }, fontCss(s.textFont, DEFAULT_TEXT)),
                select('Text size', s.textSize, TEXT_SIZES.map(function(n) { return {value: String(n), label: n + ' px' + (n === 14 ? ' (default)' : '')}; }), function(v) { s.textSize = Number(v); changed(); }),
                el('span', {className: 'strong', text: 'Headings'}),
                select('Heading font', s.headingFont, fontOptions(fonts, 'Same as Text'), function(v) { s.headingFont = v; changed(); }, s.headingFont ? fontCss(s.headingFont, DEFAULT_TEXT) : null),
                el('span', {className: 'muted', text: 'in step with Text'}),
                el('span', {}),
                el('span', {className: 'muted', style: 'grid-column:span 2', text: 'Fonts installed on this PC. Changes show in the document behind this panel.'})
            ]);
            advBody.appendChild(el('div', {style: 'display:flex;flex-direction:column;gap:10px'}, [
                grid,
                el('button', {type: 'button', className: 'btn', style: 'align-self:flex-start', text: 'Reset fonts to default', onclick: function() {
                    s.textFont = ''; s.textSize = 14; s.headingFont = ''; changed();
                }})
            ]));
        }
        // Colours (#68): the document behind the panel, and the panel itself,
        // show the choice at once; Automatic means what the host says.
        function renderTheme() {
            themeRow.textContent = '';
            [['auto', 'Automatic'], ['light', 'Light'], ['dark', 'Dark']].forEach(function(o) {
                themeRow.appendChild(seg(o[1], s.theme === o[0], function() { s.theme = o[0]; renderTheme(); showTheme(); }));
            });
        }
        function showTheme() {
            var dark = s.theme === 'dark' || (s.theme === 'auto' && m.automaticDark === true);
            if (m.colours) previewColours(m.colours[dark ? 'dark' : 'light']);
            scrim.className = 'scrim' + (dark ? ' dark' : '');
        }
        function check(key, title, help) {
            var input = el('input', {type: 'checkbox', onchange: function() { s[key] = input.checked; }});
            input.checked = !!s[key];
            return el('label', {className: 'check'}, [input, el('span', {className: 'stack'}, [el('span', {className: 'strong', text: title}), el('span', {className: 'muted', text: help})])]);
        }
        function changed() {
            preview(s);
            renderSizes();
            var focused = shadow.activeElement && shadow.activeElement.getAttribute('aria-label');
            renderAdvanced();
            if (focused) {
                var again = advBody.querySelector('[aria-label="' + focused + '"]');
                if (again) again.focus();
            }
        }
        advButton.addEventListener('click', function() {
            advButton.setAttribute('aria-expanded', advButton.getAttribute('aria-expanded') === 'true' ? 'false' : 'true');
            renderAdvanced();
        });

        var notes = (m.notes || []).length ? el('div', {className: 'notes'}, (m.notes || []).map(function(n) { return el('div', {text: n}); })) : null;
        var box = el('div', {className: 'box', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'marc-lister-settings-title'}, [
            el('div', {className: 'head'}, [
                el('div', {className: 'stack', style: 'flex:1'}, [
                    el('h2', {id: 'marc-lister-settings-title', text: 'Settings'}),
                    el('span', {className: 'muted', text: m.program})
                ]),
                el('button', {type: 'button', className: 'close', 'aria-label': 'Close', title: 'Close (Esc)', onclick: function() { close(false); }}, [svg('M3 3l8 8M11 3l-8 8', 14)])
            ]),
            el('div', {className: 'body'}, [
                notes,
                el('section', {}, [
                    el('div', {className: 'row', style: 'align-items:baseline'}, [el('h3', {text: 'Font size'}), el('span', {className: 'muted', text: 'all text in the document'})]),
                    sizeRow
                ]),
                el('section', {}, [advButton, advBody]),
                el('section', {}, [
                    el('div', {className: 'stack'}, [el('h3', {text: 'Colours'}), el('span', {className: 'muted', text: m.themeAutomatic + ' Changes show in the document behind this panel.'})]),
                    themeRow
                ]),
                el('div', {className: 'sep'}),
                check('askDownloads', 'Ask before showing a downloaded document', 'Documents with the "Mark of the Web" from a browser or mail program.')
            ]),
            error,
            el('div', {className: 'foot'}, [cancel, save])
        ]);
        var scrim = el('div', {className: 'scrim' + (m.dark ? ' dark' : '')}, [box]);
        shadow.appendChild(scrim);

        cancel.addEventListener('click', function() { close(false); });
        save.addEventListener('click', function() {
            error.hidden = true;
            save.disabled = true;
            save.textContent = 'Saving…';
            webview.postMessage({
                type: 'saveSettings',
                textFont: s.textFont, textSize: String(s.textSize), headingFont: s.headingFont,
                askDownloads: s.askDownloads ? 'true' : 'false',
                theme: s.theme
            });
        });

        // Keyboard: Esc cancels, Tab stays inside the panel.
        scrim.addEventListener('keydown', function(e) {
            if (e.key !== 'Tab') return;
            var items = Array.prototype.filter.call(box.querySelectorAll('button,select,input'), function(x) { return !x.disabled && x.offsetParent !== null; });
            if (!items.length) return;
            var first = items[0], last = items[items.length - 1], at = shadow.activeElement;
            if (e.shiftKey && at === first) { e.preventDefault(); last.focus(); }
            else if (!e.shiftKey && at === last) { e.preventDefault(); first.focus(); }
        });

        renderSizes();
        renderAdvanced();
        renderTheme();
        open = {
            host: host, back: document.activeElement,
            saved: function() { close(true); },
            failed: function(text) {
                error.textContent = text;
                error.hidden = false;
                save.disabled = false;
                save.textContent = 'Save';
            },
            values: s
        };
        document.body.appendChild(host);
        panelOpened();
        var start = sizeRow.querySelector('[aria-pressed="true"]') || sizeRow.querySelector('button');
        if (start) start.focus();
    }

    window.addEventListener('keydown', function(e) {
        if (open && !messageOpen && e.key === 'Escape') {
            e.preventDefault();
            e.stopImmediatePropagation();
            close(false);
        } else if (!panels && e.ctrlKey && !e.altKey && e.key === ',') {
            e.preventDefault();
            webview.postMessage({type: 'openSettings'});
        }
    }, true);
    webview.addEventListener('message', function(e) {
        var m = e.data;
        if (!m || typeof m.type !== 'string') return;
        if (m.type === 'showSettings' && m.settings) show(m);
        else if (m.type === 'settingsSaved' && open) open.saved();
        else if (m.type === 'settingsError' && open && typeof m.message === 'string') open.failed(m.message);
    });
})();
"##;

/// Shared by the panels (settings, help; #50, #59): only one is open at a
/// time, and MARC Lister is told whether one is open (no right-click menu
/// then). Also passes N / P / 1-9 to the host's Lister when the focus is in
/// the document itself (not in a panel or a field).
const PANEL_SCRIPT: &str = r##"
    var panels = 0;
    // A message (MESSAGE_SCRIPT) is on top: Esc is its own.
    var messageOpen = false;
    function panelOpened() {
        panels++;
        if (webview) webview.postMessage({type: 'panel', open: 'true'});
    }
    function panelClosed() {
        panels = Math.max(0, panels - 1);
        if (webview) webview.postMessage({type: 'panel', open: panels ? 'true' : 'false'});
    }
    if (webview) document.addEventListener('keydown', function(e) {
        if (panels || e.ctrlKey || e.altKey || e.metaKey || e.key.length !== 1) return;
        if (!/^[NnPp1-9]$/.test(e.key)) return;
        var t = e.target;
        if (t && (t.isContentEditable || /^(INPUT|SELECT|TEXTAREA)$/.test(t.tagName))) return;
        // Record navigation (Phase 4): Shift+N / Shift+P, only when the
        // record bar is on the page (multi-record files). Without the bar
        // the key falls through to the host's file navigation below.
        if (e.shiftKey && /^[NnPp]$/.test(e.key) && document.getElementById('marc-lister-recnav')) {
            e.preventDefault();
            webview.postMessage({type: 'recordNav', direction: e.key === 'N' || e.key === 'n' ? 'next' : 'prev'});
            return;
        }
        e.preventDefault();
        webview.postMessage({type: 'listerKey', key: e.key.toUpperCase()});
    });
"##;

/// Messages and questions from MARC Lister (1.0.0, `messages.rs`) in a panel
/// instead of message boxes: closed shadow root, text with `textContent`.
/// The page confirms with `messageShown`; a button answers with
/// `messageChoice`; Esc gives the safe answer. Messages arriving while one is
/// open wait their turn.
const MESSAGE_SCRIPT: &str = r##"
if (webview) (function() {
    var current = null, queue = [];
    var CSS = [
        ':host{all:initial}',
        '.scrim{position:fixed;inset:0;z-index:2147483647;display:flex;align-items:flex-start;justify-content:center;padding:48px 16px;box-sizing:border-box;background:rgba(27,31,36,.35);font-family:"Segoe UI",-apple-system,Helvetica,Arial,sans-serif;font-size:14px;line-height:1.45;color:#24292e}',
        '.dark.scrim{background:rgba(0,0,0,.55);color:#d4d4d4}',
        '.box{width:520px;max-width:100%;background:#fff;border:1px solid #d0d7de;border-top:4px solid #57606a;border-radius:8px;box-shadow:0 8px 32px rgba(0,0,0,.28)}',
        '.dark .box{background:#252526;border-color:#454545}',
        '.warning .box{border-top-color:#bf8700}.error .box{border-top-color:#cf222e}',
        '.text{padding:18px 20px;white-space:pre-line;overflow-wrap:anywhere}',
        '.foot{display:flex;justify-content:flex-end;gap:8px;padding:12px 20px;border-top:1px solid #d0d7de}',
        '.dark .foot{border-color:#454545}',
        'button{font:inherit;color:inherit;cursor:pointer;min-height:32px;min-width:88px;padding:4px 14px;border-radius:4px;border:1px solid #d0d7de;background:#fff}',
        '.dark button{border-color:#454545;background:#252526}',
        'button.safe{background:#0969da;border-color:#0969da;color:#fff;font-weight:600}',
        '.dark button.safe{background:#1f6feb;border-color:#1f6feb}',
        ':focus-visible{outline:2px solid #0969da;outline-offset:2px}.dark :focus-visible{outline-color:#4493f8}'
    ].join('\n');

    function answer(choice) {
        if (!current) return;
        webview.postMessage({type: 'messageChoice', id: current.id, choice: choice});
        current.host.remove();
        current = null;
        messageOpen = false;
        panelClosed();
        next();
    }

    function next() {
        if (current || !queue.length) return;
        var m = queue.shift();
        var host = document.createElement('div');
        host.setAttribute('data-marc-lister-message', '');
        var shadow = host.attachShadow({mode: 'closed'});
        var style = document.createElement('style');
        style.textContent = CSS;
        shadow.appendChild(style);
        var text = document.createElement('div');
        text.className = 'text';
        text.id = 'marc-lister-message-text';
        text.textContent = String(m.text);
        var foot = document.createElement('div');
        foot.className = 'foot';
        var safeButton = null;
        (m.buttons || []).forEach(function(b) {
            var button = document.createElement('button');
            button.type = 'button';
            button.textContent = String(b.label);
            if (b.choice === m.safe) { button.className = 'safe'; safeButton = button; }
            button.addEventListener('click', function() { answer(String(b.choice)); });
            foot.appendChild(button);
        });
        var box = document.createElement('div');
        box.className = 'box';
        box.setAttribute('role', m.buttons && m.buttons.length > 1 ? 'alertdialog' : 'dialog');
        box.setAttribute('aria-modal', 'true');
        box.setAttribute('aria-label', 'MARC Lister');
        box.setAttribute('aria-describedby', 'marc-lister-message-text');
        box.appendChild(text);
        box.appendChild(foot);
        var scrim = document.createElement('div');
        scrim.className = 'scrim ' + (m.tone || 'info') + (m.dark ? ' dark' : '');
        scrim.appendChild(box);
        shadow.appendChild(scrim);
        current = {id: String(m.id), safe: String(m.safe), host: host};
        document.body.appendChild(host);
        messageOpen = true;
        panelOpened();
        webview.postMessage({type: 'messageShown', id: current.id});
        if (safeButton) safeButton.focus();
    }

    window.addEventListener('keydown', function(e) {
        if (!current || e.key !== 'Escape') return;
        e.preventDefault();
        e.stopImmediatePropagation();
        answer(current.safe);
    }, true);
    webview.addEventListener('message', function(e) {
        var m = e.data;
        if (m && m.type === 'showMessage' && typeof m.id === 'string' && Array.isArray(m.buttons)) {
            queue.push(m);
            next();
        }
    });
})();
"##;

/// "Back" at the top of the page (#46), when there is something to go back
/// to: "Back to a.mrc" after following a link (MARC Lister sends `history`
/// with the previous document's name), "Back" after a jump within the page.
/// A click is the browser's own Back; MARC Lister keeps the documents' real
/// paths.
const BACK_SCRIPT: &str = r##"
if (webview) (function() {
    var info = {back: false, previous: ''};
    var host = null, button = null;
    var ARROW = String.fromCharCode(0x2190);
    function linkColor() {
        var a = document.createElement('a');
        a.href = '#';
        document.body.appendChild(a);
        var color = getComputedStyle(a).color;
        a.remove();
        return color;
    }
    function render() {
        var inDocument = !!(history.state && history.state.marcListerAnchor);
        if (!info.back && !inDocument) {
            if (host) { host.remove(); host = null; }
            return;
        }
        if (!host) {
            host = document.createElement('div');
            host.setAttribute('data-marc-lister-back', '');
            var shadow = host.attachShadow({mode: 'closed'});
            var style = document.createElement('style');
            style.textContent = ':host{all:initial;display:block;margin:0 0 8px}' +
                'button{font:13px "Segoe UI",-apple-system,Helvetica,Arial,sans-serif;border:none;background:transparent;cursor:pointer;padding:4px 0;min-height:28px}' +
                'button:hover{text-decoration:underline}:focus-visible{outline:2px solid currentColor;outline-offset:2px}';
            shadow.appendChild(style);
            button = document.createElement('button');
            button.type = 'button';
            button.style.color = linkColor();
            button.addEventListener('click', function() { history.back(); });
            shadow.appendChild(button);
            document.body.insertBefore(host, document.body.firstChild);
        }
        var label = inDocument || !info.previous ? 'Back' : 'Back to ' + info.previous;
        button.textContent = ARROW + ' ' + label;
        button.setAttribute('aria-label', label);
    }
    window.__marcListerHistoryChanged = render;
    webview.addEventListener('message', function(e) {
        var m = e.data;
        if (m && m.type === 'history') {
            info.back = m.back === true;
            info.previous = typeof m.previous === 'string' ? m.previous : '';
            render();
        }
    });
    webview.postMessage({type: 'historyStatus'});
})();
"##;

/// The keyboard help (#59): F1 asks MARC Lister, which sends `showHelp` with
/// this program's keys. A panel like the settings panel (closed shadow root,
/// text with `textContent`); Esc, F1 or Close closes it.
const HELP_SCRIPT: &str = r##"
if (webview) (function() {
    var open = null;
    var CSS = [
        ':host{all:initial}',
        '.scrim{position:fixed;inset:0;z-index:2147483647;display:flex;align-items:flex-start;justify-content:center;padding:32px 16px;box-sizing:border-box;background:rgba(27,31,36,.35);overflow:auto;font-family:"Segoe UI",-apple-system,Helvetica,Arial,sans-serif;font-size:14px;line-height:1.45;color:#24292e}',
        '.dark.scrim{background:rgba(0,0,0,.55);color:#d4d4d4}',
        '.box{width:560px;max-width:100%;background:#fff;border:1px solid #d0d7de;border-radius:8px;box-shadow:0 8px 32px rgba(0,0,0,.28)}',
        '.dark .box{background:#252526;border-color:#454545}',
        '.head{display:flex;align-items:center;gap:12px;padding:16px 20px;border-bottom:1px solid #d0d7de}',
        '.dark .head{border-color:#454545}',
        '.head h2{margin:0;font-size:18px;font-weight:600}',
        '.muted{font-size:12px;color:#57606a}.dark .muted{color:#a3abb4}',
        '.stack{display:flex;flex-direction:column;gap:2px}',
        '.body{display:flex;flex-direction:column;gap:18px;padding:16px 20px 20px}',
        'h3{margin:0 0 6px;font-size:14px;font-weight:600}',
        'table{border-collapse:collapse;width:100%}',
        'td{padding:5px 0;border-top:1px solid #eaeef2;vertical-align:top}',
        '.dark td{border-color:#3a3a3a}',
        'td.key{width:46%;padding-right:12px}',
        'kbd{display:inline-block;padding:1px 6px;border:1px solid #d0d7de;border-bottom-width:2px;border-radius:4px;background:#f6f8fa;font-family:"Segoe UI",sans-serif;font-size:12px}',
        '.dark kbd{border-color:#555;background:#1e1e1e}',
        'button{font:inherit;color:inherit;cursor:pointer}',
        '.close{width:32px;height:32px;border:none;border-radius:4px;background:transparent;display:flex;align-items:center;justify-content:center}',
        ':focus-visible{outline:2px solid #0969da;outline-offset:2px}.dark :focus-visible{outline-color:#4493f8}'
    ].join('\n');

    function el(tag, props, children) {
        var e = document.createElement(tag);
        Object.keys(props || {}).forEach(function(k) {
            if (k === 'text') e.textContent = props[k];
            else if (k === 'className') e.className = props[k];
            else if (k.indexOf('on') === 0) e.addEventListener(k.slice(2), props[k]);
            else e.setAttribute(k, props[k]);
        });
        (children || []).forEach(function(c) { if (c) e.appendChild(c); });
        return e;
    }

    function close() {
        if (!open) return;
        open.host.remove();
        var back = open.back;
        open = null;
        panelClosed();
        if (back && back.focus) back.focus();
    }

    function show(m) {
        if (open || panels) return;
        var host = el('div', {'data-marc-lister-help': ''});
        var shadow = host.attachShadow({mode: 'closed'});
        shadow.appendChild(el('style', {text: CSS}));
        var ns = 'http://www.w3.org/2000/svg';
        var x = document.createElementNS(ns, 'svg');
        x.setAttribute('width', '14'); x.setAttribute('height', '14'); x.setAttribute('viewBox', '0 0 14 14');
        x.setAttribute('fill', 'none'); x.setAttribute('stroke', 'currentColor'); x.setAttribute('stroke-width', '1.6');
        x.setAttribute('stroke-linecap', 'round'); x.setAttribute('aria-hidden', 'true');
        var p = document.createElementNS(ns, 'path'); p.setAttribute('d', 'M3 3l8 8M11 3l-8 8'); x.appendChild(p);
        var closeButton = el('button', {type: 'button', className: 'close', 'aria-label': 'Close', title: 'Close (Esc)', onclick: close}, [x]);
        var body = el('div', {className: 'body'});
        (m.groups || []).forEach(function(g) {
            var table = el('table', {});
            (g.keys || []).forEach(function(k) {
                table.appendChild(el('tr', {}, [
                    el('td', {className: 'key'}, [el('kbd', {text: String(k[0])})]),
                    el('td', {text: String(k[1])})
                ]));
            });
            body.appendChild(el('section', {}, [el('h3', {text: String(g.title)}), table]));
        });
        var box = el('div', {className: 'box', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'marc-lister-help-title'}, [
            el('div', {className: 'head'}, [
                el('div', {className: 'stack', style: 'flex:1'}, [
                    el('h2', {id: 'marc-lister-help-title', text: 'Keyboard shortcuts'}),
                    el('span', {className: 'muted', text: String(m.program)})
                ]),
                closeButton
            ]),
            body
        ]);
        var scrim = el('div', {className: 'scrim' + (m.dark ? ' dark' : '')}, [box]);
        scrim.addEventListener('mousedown', function(e) { if (e.target === scrim) close(); });
        shadow.appendChild(scrim);
        open = {host: host, back: document.activeElement};
        document.body.appendChild(host);
        panelOpened();
        closeButton.focus();
    }

    window.addEventListener('keydown', function(e) {
        if (messageOpen || (e.key !== 'F1' && !(open && e.key === 'Escape'))) return;
        e.preventDefault();
        e.stopImmediatePropagation();
        if (open) close();
        else if (!panels) webview.postMessage({type: 'openHelp'});
    }, true);
    webview.addEventListener('message', function(e) {
        var m = e.data;
        if (m && m.type === 'showHelp' && Array.isArray(m.groups)) show(m);
    });
})();
"##;

/// MARC Lister's own text font, used when no font is chosen.
pub const DEFAULT_TEXT_STACK: &str =
    r#"-apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif"#;
/// Monospace stack for raw views (no user setting for it).
pub const MONOSPACE_STACK: &str = r#""Cascadia Code", "Fira Code", Consolas, monospace"#;

/// A CSS font-family value: the chosen font first, then MARC Lister's
/// defaults. Only a valid font name (`is_font_name`) is ever put in the CSS.
fn font_css(name: &str, stack: &str) -> String {
    if is_font_name(name) {
        format!("\"{name}\", {stack}")
    } else {
        stack.to_string()
    }
}

/// The page's colours (#68), as CSS variables so the settings panel can
/// preview Light and Dark: (name, light, dark).
const COLOURS: [(&str, &str, &str); 7] = [
    ("--marc-lister-bg", "#ffffff", "#1e1e1e"),
    ("--marc-lister-text", "#24292e", "#d4d4d4"),
    ("--marc-lister-code-bg", "#f6f8fa", "#2d2d2d"),
    ("--marc-lister-link", "#0366d6", "#58a6ff"),
    ("--marc-lister-border", "#e1e4e8", "#444"),
    ("--marc-lister-banner-bg", "#fff8c5", "#3b3420"),
    ("--marc-lister-banner-border", "#d4a72c", "#6b5b2a"),
];

fn colour_variables(dark: bool) -> String {
    COLOURS
        .iter()
        .map(|(name, light, dark_value)| {
            format!("{name}: {};", if dark { dark_value } else { light })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Both palettes as JSON, for the settings panel's live preview:
/// `{"light":{"--marc-lister-bg":"#ffffff",...},"dark":{...}}`.
pub fn colours_json() -> String {
    let palette = |dark: bool| {
        COLOURS
            .iter()
            .map(|(name, light, dark_value)| {
                format!(r#""{name}":"{}""#, if dark { dark_value } else { light })
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        r#"{{"light":{{{}}},"dark":{{{}}}}}"#,
        palette(false),
        palette(true)
    )
}

fn font_variables(fonts: &FontSettings) -> String {
    let text_size = if is_font_size(fonts.text_size) {
        fonts.text_size
    } else {
        DEFAULT_TEXT_SIZE
    };
    let heading = if fonts.heading_font.is_empty() {
        "var(--marc-lister-text-font)".to_string()
    } else {
        font_css(&fonts.heading_font, DEFAULT_TEXT_STACK)
    };
    format!(
        "--marc-lister-text-font: {}; --marc-lister-text-size: {text_size}px; --marc-lister-heading-font: {heading};",
        font_css(&fonts.text_font, DEFAULT_TEXT_STACK),
    )
}

/// CSS `zoom` value for a percentage: 125 gives `1.25`.
fn css_zoom(percent: u32) -> String {
    let whole = percent / 100;
    let fraction = percent % 100;
    if fraction == 0 {
        whole.to_string()
    } else {
        format!("{whole}.{}", format!("{fraction:02}").trim_end_matches('0'))
    }
}

/// What the user chose while a document is open (#24): whether they opened it
/// although it was downloaded from the internet. Reloading the same document
/// keeps this; another document starts fresh.
#[derive(Debug, Default)]
pub struct DocumentChoices {
    document: Option<std::path::PathBuf>,
    opened_download: bool,
}

impl DocumentChoices {
    /// Switch to `document`; choices made for another document are dropped.
    fn switch_to(&mut self, document: &std::path::Path) {
        if self.document.as_deref() != Some(document) {
            self.document = Some(document.to_path_buf());
            self.opened_download = false;
        }
    }

    /// The document whose page is shown now (the last one served).
    pub fn document(&self) -> Option<&std::path::Path> {
        self.document.as_deref()
    }

    /// Whether the user chose Open for `document` while it is open.
    pub fn opened_download(&mut self, document: &std::path::Path) -> bool {
        self.switch_to(document);
        self.opened_download
    }

    /// The user chose Open for the downloaded `document`.
    pub fn open_download(&mut self, document: &std::path::Path) {
        self.switch_to(document);
        self.opened_download = true;
    }
}

/// The gate's question and buttons. None of them close the bar: the host
/// either shows the document or, if that fails, says why and keeps the gate.
pub fn download_gate_bar() -> Bar {
    Bar {
        id: DOWNLOAD_GATE,
        text: "This document was downloaded from the internet.".to_string(),
        buttons: vec![
            BarButton {
                choice: "open",
                label: "Open",
                closes_bar: false,
            },
            BarButton {
                choice: "unblock",
                label: "Open and remove the mark",
                closes_bar: false,
            },
            BarButton {
                choice: "never",
                label: "Don't ask again",
                closes_bar: false,
            },
            BarButton {
                choice: "closeWindow",
                label: "Close",
                closes_bar: false,
            },
        ],
        show: BarShow::Now,
        closable: false,
    }
}

/// The page shown instead of a downloaded document. It contains nothing from
/// the document: only its path and, if known, where it came from, as text.
pub fn download_gate_html(path: &str, host_url: Option<&str>) -> String {
    let mut html = format!(
        "<div class=\"marc-lister-gate\"><p><code>{}</code></p>",
        html_text(path)
    );
    if let Some(url) = host_url {
        html.push_str(&format!("<p>From: <code>{}</code></p>", html_text(url)));
    }
    html.push_str("</div>");
    html
}

/// The page shown when a document cannot be shown, instead of an empty
/// window. A page that says why a file isn't shown (1.0.0): not a MARC file
/// (#55), or a location MARC Lister can't show (#53). Text only.
pub fn notice_html(heading: &str, path: &str, reason: &str) -> String {
    format!(
        "<div class=\"marc-lister-gate\"><p><strong>{}</strong></p><p><code>{}</code></p><p>{}</p></div>",
        html_text(heading),
        html_text(path),
        html_text(reason)
    )
}

pub const NOT_MARC: &str =
    "MARC Lister only opens MARC21 records (.mrc). Nothing from this file was read.";
pub const NO_ADDRESS: &str = "MARC Lister cannot show files at this location.";

pub fn read_error_html(path: &str, reason: &str) -> String {
    format!(
        "<div class=\"marc-lister-gate\"><p><strong>Could not read</strong></p><p><code>{}</code></p><p>{}</p></div>",
        html_text(path),
        html_text(reason)
    )
}

/// Text for HTML element content and attributes.
pub(crate) fn html_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Whether `choice` is an answer to a bar that is on the page.
pub fn bar_choice_offered(bars: &[Bar], bar: &str, choice: &str) -> bool {
    bars.iter().any(|b| {
        b.id == bar
            && ((b.closable && choice == CLOSE_CHOICE)
                || b.buttons.iter().any(|button| button.choice == choice))
    })
}

/// A JSON string literal that is also safe inside an HTML <script>: `<`, `>`
/// and `&` are escaped, so the text can never end the script.
pub fn script_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn bars_json(bars: &[Bar]) -> String {
    let items: Vec<String> = bars
        .iter()
        .map(|bar| {
            let buttons: Vec<String> = bar
                .buttons
                .iter()
                .map(|b| {
                    format!(
                        r#"{{"choice":{},"label":{},"closesBar":{}}}"#,
                        script_string(b.choice),
                        script_string(b.label),
                        b.closes_bar
                    )
                })
                .collect();
            let show = match bar.show {
                BarShow::Now => "now",
            };
            format!(
                r#"{{"id":{},"text":{},"buttons":[{}],"show":"{show}","closable":{}}}"#,
                script_string(bar.id),
                script_string(&bar.text),
                buttons.join(","),
                bar.closable
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// A random value for the page's Content-Security-Policy nonce. Documents are
/// written before they are shown, so they cannot know it, and only MARC
/// Lister's own scripts carry it. RandomState keys come from the OS random
/// generator.
fn new_nonce() -> String {
    use std::hash::{BuildHasher, Hasher};
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let part = |salt: u64| {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(time);
        h.write_u64(salt);
        h.finish()
    };
    format!("{:016x}{:016x}", part(1), part(2))
}

/// Content-Security-Policy for a page: only MARC Lister's own (nonced)
/// scripts run, nothing is fetched or framed, and no images are loaded from
/// the network (MARC pages load no remote content).
fn content_security_policy(nonce: &str) -> String {
    format!(
        "default-src 'none'; script-src 'nonce-{nonce}'; style-src 'unsafe-inline'; \
         img-src https://marc-lister.example https://*.marc-lister.example data:; \
         media-src https://marc-lister.example https://*.marc-lister.example; font-src 'none'; \
         connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; \
         form-action 'none'"
    )
}

/// Wrap a rendered body fragment in the full page: theme colours, fonts,
/// zoom, the bars MARC Lister offers, and the page script (link handling,
/// zoom, panels). `content` is already-rendered HTML built from trusted
/// rendering code with `html_text`-escaped values.
pub fn wrap_html(content: &str, dark_mode: bool, bars: &[Bar], look: &PageLook) -> String {
    let nonce = new_nonce();
    let zoom = css_zoom(look.zoom);
    let font_vars = font_variables(&look.fonts);
    let settings_script = SETTINGS_SCRIPT;
    let help_script = HELP_SCRIPT;
    let panel_script = PANEL_SCRIPT;
    let message_script = MESSAGE_SCRIPT;
    let back_script = BACK_SCRIPT;
    let csp = content_security_policy(&nonce);
    let bars = bars_json(bars);
    let colour_vars = colour_variables(dark_mode);

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<meta http-equiv="Content-Security-Policy" content="{csp}">
<style>
:root {{ zoom: {zoom}; {font_vars} {colour_vars} }}
h1, h2, h3, h4, h5, h6 {{ font-family: var(--marc-lister-heading-font); }}
#marc-lister-bars {{
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: -8px 0 16px 0;
}}
.marc-lister-bar {{
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 6px 10px;
    border: 1px solid var(--marc-lister-banner-border);
    border-radius: 6px;
    background-color: var(--marc-lister-banner-bg);
    font-size: 13px;
}}
.marc-lister-bar span {{ flex: 1; }}
.marc-lister-bar button {{ font: inherit; cursor: pointer; }}
.marc-lister-gate code {{ word-break: break-all; }}
.marc-lister-bar button.marc-lister-bar-close {{
    border: none;
    background: transparent;
    color: inherit;
    font-size: 16px;
    line-height: 1;
    padding: 0 4px;
}}
body {{
    font-family: var(--marc-lister-text-font);
    font-size: var(--marc-lister-text-size);
    line-height: 1.6;
    padding: 20px;
    max-width: 900px;
    margin: 0 auto;
    background-color: var(--marc-lister-bg);
    color: var(--marc-lister-text);
}}
a {{ color: var(--marc-lister-link); text-decoration: none; }}
a:hover {{ text-decoration: underline; }}
code {{
    background-color: var(--marc-lister-code-bg);
    padding: 0.2em 0.4em;
    border-radius: 3px;
    font-family: {MONOSPACE_STACK};
    font-size: 0.85em;
}}
pre {{
    background-color: var(--marc-lister-code-bg);
    padding: 16px;
    overflow: auto;
    border-radius: 6px;
}}
pre code {{
    background-color: transparent;
    padding: 0;
}}
table {{
    border-collapse: collapse;
    width: 100%;
}}
th, td {{
    border: 1px solid var(--marc-lister-border);
    padding: 8px 12px;
    text-align: left;
}}
th {{
    background-color: var(--marc-lister-code-bg);
}}
h1, h2 {{
    border-bottom: 1px solid var(--marc-lister-border);
    padding-bottom: 0.3em;
}}
hr {{
    border: none;
    border-top: 1px solid var(--marc-lister-border);
}}
a {{ cursor: pointer; }}
</style>
</head>
<body>
{content}
<script nonce="{nonce}">
(function() {{
    // Bars offered by MARC Lister, stacked at the top of the page. The
    // answer goes to MARC Lister, which saves it or reloads the page.
    var bars = {bars};
    var webview = window.chrome && window.chrome.webview;

    function showBar(def) {{
        if (!webview || document.querySelector('#marc-lister-bars > [data-bar="' + def.id + '"]')) return;
        var stack = document.getElementById('marc-lister-bars');
        if (!stack) {{
            stack = document.createElement('div');
            stack.id = 'marc-lister-bars';
            document.body.insertBefore(stack, document.body.firstChild);
        }}
        var bar = document.createElement('div');
        bar.className = 'marc-lister-bar';
        bar.setAttribute('role', 'alert');
        bar.setAttribute('data-bar', def.id);
        var text = document.createElement('span');
        text.textContent = def.text;
        bar.appendChild(text);
        function addButton(label, choice, closesBar, name) {{
            var b = document.createElement('button');
            b.type = 'button';
            b.textContent = label;
            if (name) {{
                b.setAttribute('aria-label', name);
                b.title = name;
                b.className = 'marc-lister-bar-close';
            }}
            b.addEventListener('click', function() {{
                webview.postMessage({{type: 'bar', bar: def.id, choice: choice}});
                if (closesBar) {{
                    bar.remove();
                    if (!stack.firstChild) stack.remove();
                }}
            }});
            bar.appendChild(b);
        }}
        def.buttons.forEach(function(button) {{
            addButton(button.label, button.choice, button.closesBar);
        }});
        if (def.closable) addButton('×', 'close', true, 'Close');
        stack.appendChild(bar);
    }}

    bars.forEach(function(def) {{ if (def.show === 'now') showBar(def); }});

    function scrollToHash(hash) {{
        if (!hash || hash.charAt(0) !== '#') return false;

        var id = decodeURIComponent(hash.slice(1));
        if (!id) return false;

        var target = document.getElementById(id);
        if (!target) return false;

        target.scrollIntoView();
        return true;
    }}

    if (location.hash) {{
        scrollToHash(location.hash);
    }}

    // A jump within the page is a history entry of its own (#46): Back
    // returns to where the reader was. The entry left remembers its scroll
    // position.
    function jumpToHash(hash) {{
        var id = decodeURIComponent(hash.slice(1));
        if (!id || !document.getElementById(id)) return;
        if (history.pushState) {{
            history.replaceState({{marcListerY: window.scrollY, marcListerAnchor: history.state && history.state.marcListerAnchor}}, '', location.href);
            history.pushState({{marcListerAnchor: true}}, '', hash);
        }}
        scrollToHash(hash);
        if (window.__marcListerHistoryChanged) window.__marcListerHistoryChanged();
    }}
    window.addEventListener('popstate', function(e) {{
        var s = e.state;
        if (s && typeof s.marcListerY === 'number') window.scrollTo(0, s.marcListerY);
        else if (location.hash) scrollToHash(location.hash);
        else window.scrollTo(0, 0);
        if (window.__marcListerHistoryChanged) window.__marcListerHistoryChanged();
    }});

    document.addEventListener('click', function(e) {{
        var link = e.target.closest('a');
        var webview = window.chrome && window.chrome.webview;
        if (!link) return;

        var href = link.getAttribute('href');
        if (!href) return;

        if (href.charAt(0) === '#') {{
            e.preventDefault();
            jumpToHash(href);
            return;
        }}

        // Only links to MARC records are navigations in the viewer (Back
        // works for them). Every other link goes to MARC Lister's link
        // policy, as a click: MARC Lister never opens a navigation the
        // document started itself (attack case S5).
        var target = link.href || href;
        var parsed = null;
        try {{ parsed = new URL(target); }} catch (err) {{ }}
        var marcRecord = parsed && parsed.origin === location.origin && /\.mrc$/i.test(parsed.pathname);
        if (webview && (e.ctrlKey || e.shiftKey || !marcRecord)) {{
            e.preventDefault();
            webview.postMessage({{type: 'openLink', url: target, ctrl: e.ctrlKey ? 'true' : 'false'}});
        }}
    }});

    // The middle button would ask for a new window, which MARC Lister
    // refuses: the link goes to the link policy instead, as a click.
    document.addEventListener('auxclick', function(e) {{
        var link = e.target.closest('a');
        var webview = window.chrome && window.chrome.webview;
        if (!link || e.button !== 1 || !webview) return;
        var href = link.getAttribute('href');
        if (!href || href.charAt(0) === '#') return;
        e.preventDefault();
        webview.postMessage({{type: 'openLink', url: link.href || href, ctrl: 'false'}});
    }});

    document.addEventListener('keydown', function(e) {{
        var webview = window.chrome && window.chrome.webview;
        if (e.key === 'Escape' && webview) {{
            webview.postMessage({{type: 'close'}});
        }}
    }});

    // Zoom (#16): MARC Lister picks the next step, saves it and tells the
    // page, so the zoom is part of every page shown and survives reloading.
    // WebView2's own zoom is switched off.
    if (webview) {{
        function zoom(direction) {{
            webview.postMessage({{type: 'zoom', direction: direction}});
        }}
        document.addEventListener('keydown', function(e) {{
            if (!e.ctrlKey || e.altKey || e.metaKey) return;
            var direction = (e.key === '+' || e.key === '=') ? 'in'
                : (e.key === '-' || e.key === '_') ? 'out'
                : e.key === '0' ? 'reset' : null;
            if (!direction) return;
            e.preventDefault();
            zoom(direction);
        }});
        // One step per wheel notch; small touchpad deltas add up to a step.
        var wheel = 0;
        document.addEventListener('wheel', function(e) {{
            if (!e.ctrlKey) return;
            e.preventDefault();
            wheel += e.deltaY;
            if (Math.abs(wheel) >= 50) {{
                zoom(wheel < 0 ? 'in' : 'out');
                wheel = 0;
            }}
        }}, {{passive: false}});
        webview.addEventListener('message', function(e) {{
            var m = e.data;
            if (m && m.type === 'zoom' && typeof m.percent === 'number') {{
                document.documentElement.style.zoom = String(m.percent / 100);
            }}
        }});
    }}

    // Record navigation (Phase 4): the bar's buttons. The host answers by
    // navigating to ?record=N, and the page is served again with that
    // record. The bar exists only on multi-record pages.
    if (webview) {{
        var recnav = document.getElementById('marc-lister-recnav');
        if (recnav) recnav.addEventListener('click', function(e) {{
            var b = e.target.closest('button[data-direction]');
            if (b && !b.disabled) webview.postMessage({{type: 'recordNav', direction: b.getAttribute('data-direction')}});
        }});
    }}

    // Where a link goes (#60): MARC Lister shows it in a Windows tooltip,
    // worked out the same way as a click. The link's own title (from the
    // document) is set aside meanwhile, so it can't show a second, different
    // hint.
    if (webview) {{
        var hovered = null, hoveredTitle = null;
        function hoverEnd() {{
            if (!hovered) return;
            if (hoveredTitle !== null) hovered.setAttribute('title', hoveredTitle);
            hovered = null;
            hoveredTitle = null;
            webview.postMessage({{type: 'hoverLink', url: ''}});
        }}
        document.addEventListener('mouseover', function(e) {{
            var link = e.target && e.target.closest ? e.target.closest('a[href]') : null;
            if (link === hovered) return;
            hoverEnd();
            if (!link) return;
            hovered = link;
            hoveredTitle = link.getAttribute('title');
            if (hoveredTitle !== null) link.removeAttribute('title');
            webview.postMessage({{type: 'hoverLink', url: link.href, href: link.getAttribute('href')}});
        }});
        document.addEventListener('mouseout', function(e) {{
            if (hovered && !(e.relatedTarget && hovered.contains(e.relatedTarget))) hoverEnd();
        }});
        document.addEventListener('mousedown', hoverEnd, true);
        window.addEventListener('scroll', hoverEnd, true);
        window.addEventListener('blur', hoverEnd);
    }}
{panel_script}
{settings_script}
{help_script}
{message_script}
{back_script}
}})();
</script>
</body>
</html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(content: &str, dark_mode: bool, bars: &[Bar]) -> String {
        wrap_html(content, dark_mode, bars, &PageLook::default())
    }

    #[test]
    fn test_pages_carry_the_csp_nonce_and_no_remote_sources() {
        let page = wrap("x", false, &[]);
        assert!(page.contains("script-src 'nonce-"), "{page:?}");
        // The CSP is the only place a load source is declared: images and
        // media come from the virtual origin only, nothing connects or
        // frames. (The panel scripts contain XML namespace identifiers like
        // http://www.w3.org/2000/svg, which are never fetched.)
        let csp = page
            .split("content=\"")
            .nth(1)
            .unwrap()
            .split("\">")
            .next()
            .unwrap();
        assert!(
            csp.contains("img-src https://marc-lister.example https://*.marc-lister.example data:"),
            "{csp:?}"
        );
        assert!(
            !csp.contains("http:"),
            "no plain-http source in the CSP: {csp:?}"
        );
        assert!(
            csp.contains("connect-src 'none'") && csp.contains("frame-src 'none'"),
            "{csp:?}"
        );
    }

    #[test]
    fn test_dark_and_light_colours() {
        assert!(wrap("x", true, &[]).contains("--marc-lister-bg: #1e1e1e;"));
        assert!(wrap("x", false, &[]).contains("--marc-lister-bg: #ffffff;"));
    }

    #[test]
    fn test_zoom_steps_and_messages() {
        assert!(is_zoom_step(100) && !is_zoom_step(105));
        assert_eq!(next_zoom(100, "in"), Some(110));
        assert_eq!(next_zoom(25, "out"), Some(25));
        assert_eq!(next_zoom(500, "in"), Some(500));
        assert_eq!(next_zoom(100, "reset"), Some(100));
        assert_eq!(next_zoom(100, "sideways"), None);
        assert_eq!(zoom_message(125), r#"{"type":"zoom","percent":125}"#);
    }

    #[test]
    fn test_the_download_gate_bar_is_offered_with_its_choices() {
        let bars = [download_gate_bar()];
        assert!(bar_choice_offered(&bars, DOWNLOAD_GATE, "open"));
        assert!(bar_choice_offered(&bars, DOWNLOAD_GATE, "unblock"));
        assert!(
            !bar_choice_offered(&bars, DOWNLOAD_GATE, "close"),
            "the gate is not closable"
        );
        assert!(!bar_choice_offered(&bars, "other-bar", "open"));
        let page = wrap("x", false, &bars);
        assert!(page.contains(r#""id":"download-gate""#), "{page:?}");
    }

    #[test]
    fn test_font_settings_are_validated() {
        assert!(is_font_name("Segoe UI") && !is_font_name("a\"b"));
        assert!(is_font_size(14) && !is_font_size(99));
        let look = PageLook {
            zoom: 125,
            fonts: FontSettings {
                text_font: "Georgia".into(),
                text_size: 17,
                heading_font: String::new(),
            },
        };
        let page = wrap_html("x", false, &[], &look);
        assert!(
            page.contains("--marc-lister-text-font: \"Georgia\", ")
                && page.contains("--marc-lister-text-size: 17px"),
            "{page:?}"
        );
        assert!(page.contains("zoom: 1.25"), "{page:?}");
        // An invalid font name never reaches the CSS.
        let bad = PageLook {
            zoom: 100,
            fonts: FontSettings {
                text_font: "x\"; } body {}".into(),
                ..FontSettings::default()
            },
        };
        let page = wrap_html("x", false, &[], &bad);
        assert!(!page.contains("x\"; } body {}"), "{page:?}");
    }

    #[test]
    fn test_document_choices_follow_the_document() {
        let mut choices = DocumentChoices::default();
        let a = std::path::Path::new("a.mrc");
        let b = std::path::Path::new("b.mrc");
        assert!(!choices.opened_download(a));
        choices.open_download(a);
        assert!(choices.opened_download(a));
        assert!(!choices.opened_download(b), "another document starts fresh");
        assert_eq!(choices.document(), Some(b));
    }
}
