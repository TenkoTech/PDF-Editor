//! Choose how PDFs open and move through long documents, and arrange the PDF
//! reader around the pages. Tenko labels and runs every command locally.
mod reading;

use reading::Screen;
use std::sync::atomic::{AtomicBool, Ordering};

/// "Reading bar" in this plug-in's settings. presentation() notes it on each
/// render, before Tenko asks for the reading screen, so screen() can follow it.
static BAR_BELOW: AtomicBool = AtomicBool::new(false);

/// A visual preference only. The reader keeps all document data local.
fn presentation(settings: &serde_json::Value) -> serde_json::Value {
    let dock = reading::dock(settings);
    BAR_BELOW.store(dock == "bottom", Ordering::Relaxed);
    serde_json::json!({
        "dock": dock,
        "opening": if settings["initial-mode"] == "page" { "page" } else { "scroll" },
    })
}

/// Run only on a click. Use two or three display steps, or &[] for no combined view.
/// With &[], the screen builder skips "view-1" and any band it leaves empty.
fn view(layout: &str) -> &'static [&'static str] {
    if layout == "read" { &["continuous", "fit-width"] }
    else { &["one-page", "fit-width"] }
}

/// The reading bar in the PDF editor, and in the reader on desktops that do not
/// draw the reading screens below. Where the reader draws a screen, its bands
/// replace this bar, so a tool shows there only when a screen lists it.
fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "read" => &["continuous", "one-page", "fit-width", "zoom-out", "zoom-in"],
        _ => &["first", "back-ten", "forward-ten", "last", "fit-width"],
    }
}

fn parameter(tool: &str, settings: &tenko_layout_sdk::Settings<'_>) -> Option<u32> {
    match tool {
        "back-ten" | "forward-ten" => Some(settings.number("jump-pages", 10)),
        _ => None,
    }
}

// Reading screens, for the PDF reader tab on desktops that draw them. There the
// bands replace the reading bar from tools(); the PDF editor keeps the bar. List
// every button you want, left to right, top band first: one to four bands, each
// with one to twelve items. The Reading bar setting picks the screen: "Below the
// document" uses the _BELOW one of the layout, which puts the tools under the pages.
//
// Commands: "first", "back-ten", "forward-ten", "last", "fit-width",
// "continuous", "one-page", "zoom-out", "zoom-in", "view-1" (the combined view
// from view(); see the note there) and "edit" (Edit PDF).
// Parts: "page" (previous, page number, "of N", next), which every screen
// shows, and "mode" (the page display choice). A part left out is hidden.
//
// Tenko fills the parts, labels and runs every command and puts Customize…
// and the status line at the end of the last tools-only band on the Reading
// bar's side of the document. A caption such as ("page", "Go to")
// shows after Tenko's own name for a part. A misspelt or repeated name stops
// the reading controls from loading, so a mistake shows at once.

/// Tenko's order with the bar above the document: the tools, then the page
/// display choice and the page navigation, then the pages.
const LONG_DOCUMENT: Screen = Screen {
    above: &[&["first", "back-ten", "forward-ten", "last", "fit-width", "view-1"], &["mode", "page"]],
    below: &[],
    captions: &[],
    document: &[],
    compact: false,
};

/// Tenko's order with the bar below the document: the page display choice and
/// the page navigation, then the pages, then the tools.
const LONG_DOCUMENT_BELOW: Screen = Screen {
    above: &[&["mode", "page"]],
    below: &[&["first", "back-ten", "forward-ten", "last", "fit-width", "view-1"]],
    captions: &[],
    document: &[],
    compact: false,
};

/// The display tools in one compact band above the pages, the page navigation
/// and Edit PDF below them. Continuous and Single page switch the page display,
/// so the choice is left out.
const READING: Screen = Screen {
    above: &[&["continuous", "one-page", "fit-width", "zoom-out", "zoom-in", "view-1"]],
    below: &[&["page", "edit"]],
    captions: &[],
    document: &[],
    compact: true,
};

/// Reading with the bands swapped: the page navigation and Edit PDF above the
/// pages, the display tools below them.
const READING_BELOW: Screen = Screen {
    above: &[&["page", "edit"]],
    below: &[&["continuous", "one-page", "fit-width", "zoom-out", "zoom-in", "view-1"]],
    captions: &[],
    document: &[],
    compact: true,
};

impl reading::Screens {
    /// One screen per layout in manifest.json and Reading bar position. Return
    /// None to keep Tenko's own arrangement with the bar.
    fn screen(&self, layout: &str) -> Option<&'static Screen> {
        let screen = match (layout, BAR_BELOW.load(Ordering::Relaxed)) {
            ("read", false) => &READING,
            ("read", true) => &READING_BELOW,
            (_, false) => &LONG_DOCUMENT,
            (_, true) => &LONG_DOCUMENT_BELOW,
        };
        Some(screen)
    }
}
