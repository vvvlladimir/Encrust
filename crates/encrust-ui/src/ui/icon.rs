//! The Phosphor glyphs the window uses, under the names it uses them for.
//!
//! One family, one weight. A screen that wants a new icon names it here rather than
//! pasting a codepoint into a panel.

pub use egui_phosphor::regular::{
    ALIGN_BOTTOM as DROP_TO_PLATE, ALIGN_CENTER_HORIZONTAL as ARRANGE, ARROW_CIRCLE_UP as UPDATE,
    ARROW_COUNTER_CLOCKWISE as RESET, ARROW_LEFT as BACK, ARROW_SQUARE_OUT as OPEN_SHEET,
    ARROWS_CLOCKWISE as RESCAN, ARROWS_OUT as FIT, BANDAIDS as REPAIR, BUG, CARET_DOWN,
    CARET_DOWN as LAYER_DOWN, CARET_RIGHT, CARET_UP as LAYER_UP, CHECK as IN_HAND,
    CHECK_CIRCLE as CLEAR, CIRCLE_DASHED as HOLLOW, CIRCLE_HALF as XRAY, CIRCLE_NOTCH as JOB,
    CLIPBOARD_TEXT as CLIPBOARD, COLUMNS as SIDE_BY_SIDE, COPY as DUPLICATE, CROSSHAIR as CENTRE,
    CUBE as MODEL, CUBE_FOCUS as EMPTY_PLATE, CURSOR as SELECT, DOWNLOAD_SIMPLE as SLICE_TO_FILE,
    DROP_HALF_BOTTOM as DRAIN, ERASER as ERASE, EXPORT, EYE as VISIBLE, EYE_SLASH as HIDDEN,
    FLASK as RESIN, FLOPPY_DISK as SAVE, FOLDER_OPEN as OPEN, FRAME_CORNERS as FRAME,
    GEAR as SETTINGS, GRID_FOUR as GRID, GRID_NINE as ARRAY, HAND_POINTING as LAY_ON_FACE,
    HOUSE as HOME, KEYBOARD, KNIFE as CUT, LIST_CHECKS as CHECK, MAGIC_WAND as AUTO_ORIENT,
    MAGIC_WAND as AUTO_DRAIN, MAGNIFYING_GLASS as FIND, MAGNIFYING_GLASS_MINUS as ZOOM_OUT,
    MAGNIFYING_GLASS_PLUS as ZOOM_IN, PAINT_BRUSH as PAINT, PAUSE, PENCIL_SIMPLE as EDIT,
    PERSPECTIVE, PLAY, PLUS as ADD, PRINTER, QUESTION as ARMED, QUESTION_MARK as HELP,
    ROBOT as AGENTS, RULER as MEASURE, SEAL_CHECK as PREPARE, SELECTION_INVERSE as INVERT,
    SELECTION_PLUS as PICK_SMALL, SLIDERS as GENERAL, SLIDERS_HORIZONTAL as PARAMETERS,
    SPARKLE as RENDER, SQUARE_HALF as MASK, STACK as SLICE, STAMP as RELIEF, STOP, SWAP as FLIP,
    TEXT_T as TEXT, TRASH as REMOVE, TRAY_ARROW_DOWN as IMPORT, TREE_STRUCTURE as SUPPORTS,
    UNITE as COMBINE, UPLOAD_SIMPLE as DROP_HERE, VIDEO_CAMERA as CAMERA, WARNING,
    WIFI_HIGH as NETWORK, WRENCH as SHAPE, X as CANCEL,
};

pub use egui_phosphor::regular::{
    ARROW_UP_RIGHT as ELSEWHERE, BOOKMARK_SIMPLE as PRESET, CHECKERBOARD as TEXTURE,
    LINE_SEGMENT as POINTS, LINE_SEGMENTS as CUT_LINE, PARALLELOGRAM as PLANES,
    PUZZLE_PIECE as PARTS, SLIDERS as PROFILES, TEXT_AA as FONT, WARNING_OCTAGON as ERROR,
};

/// The view tools' supports button off whole: tips alone, or contacts and their way.
pub use egui_phosphor::regular::{PUSH_PIN as SUPPORT_CONTACTS, TRIANGLE as SUPPORT_TIPS};

/// A stage message that is neither a failure nor a warning.
pub use egui_phosphor::regular::INFO;

/// A phone's top bar: every menu, and what the bar has no room for.
pub use egui_phosphor::regular::{DOTS_THREE as MORE, LIST as MENU};

/// The key sheet's groups.
pub use egui_phosphor::regular::{APP_WINDOW as WINDOW, MOUSE as POINTER, TOOLBOX as TOOLS};

/// The menus' own: what a row of File or Edit does where no tool glyph says it.
pub use egui_phosphor::regular::{
    ARROW_SQUARE_RIGHT as MOVE_TO_PLATE, ARROW_U_UP_LEFT as UNDO, ARROW_U_UP_RIGHT as REDO,
    CLOCK_COUNTER_CLOCKWISE as RECENT, FILE_PLUS as NEW_PROJECT, SELECTION_ALL as SELECT_ALL,
    SQUARES_FOUR as ALL_PLATES, TEST_TUBE as TEST_PRINT,
};

/// Settings' Appearance page; the update sheet's changes, and a step of its install not yet
/// reached.
pub use egui_phosphor::regular::{
    CIRCLE as STEP_LATER, LIST_BULLETS as CHANGES, PALETTE as APPEARANCE,
};

/// A recipe's editor: a step dragged or moved up or down, a stop condition, a name put into
/// a condition, and a setting worked out by an expression.
pub use egui_phosphor::regular::{
    ARROW_DOWN as MOVE_DOWN, ARROW_UP as MOVE_UP, BRACKETS_CURLY as VARIABLE,
    DOTS_SIX_VERTICAL as GRIP, FUNCTION as EXPRESSION, SIGN_OUT as GATE,
};

/// The faces of the keys the plain fonts have no glyph for: Shift, Option, Return and
/// the rest of a Mac keyboard's symbols; a click and a drag of the mouse.
pub use egui_phosphor::regular::{
    ARROW_FAT_UP as KEY_SHIFT, BACKSPACE as KEY_BACKSPACE, COMMAND as KEY_COMMAND,
    CONTROL as KEY_CONTROL, HAND_GRABBING as KEY_DRAG, KEY_RETURN, MOUSE_LEFT_CLICK as KEY_CLICK,
    OPTION as KEY_OPTION,
};

/// The window buttons the strip draws itself. macOS keeps its own over the content view,
/// and a browser tab has the browser's.
#[cfg(not(any(target_os = "macos", target_arch = "wasm32")))]
pub use egui_phosphor::regular::{MINUS as MINIMISE, SQUARE as MAXIMISE};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// Every name above, by name.
    const NAMED: &[(&str, &str)] = &[
        ("ARRANGE", ARRANGE),
        ("UPDATE", UPDATE),
        ("RESCAN", RESCAN),
        ("RESET", RESET),
        ("BACK", BACK),
        ("OPEN_SHEET", OPEN_SHEET),
        ("REPAIR", REPAIR),
        ("BUG", BUG),
        ("CARET_DOWN", CARET_DOWN),
        ("LAYER_DOWN", LAYER_DOWN),
        ("CARET_RIGHT", CARET_RIGHT),
        ("LAYER_UP", LAYER_UP),
        ("IN_HAND", IN_HAND),
        ("CLEAR", CLEAR),
        ("HOLLOW", HOLLOW),
        ("XRAY", XRAY),
        ("RENDER", RENDER),
        ("JOB", JOB),
        ("CLIPBOARD", CLIPBOARD),
        ("SIDE_BY_SIDE", SIDE_BY_SIDE),
        ("DUPLICATE", DUPLICATE),
        ("FRAME", FRAME),
        ("MODEL", MODEL),
        ("EMPTY_PLATE", EMPTY_PLATE),
        ("SELECT", SELECT),
        ("DRAIN", DRAIN),
        ("ERASE", ERASE),
        ("EXPORT", EXPORT),
        ("VISIBLE", VISIBLE),
        ("HIDDEN", HIDDEN),
        ("RESIN", RESIN),
        ("SAVE", SAVE),
        ("OPEN", OPEN),
        ("SETTINGS", SETTINGS),
        ("GRID", GRID),
        ("ARRAY", ARRAY),
        ("HOME", HOME),
        ("KEYBOARD", KEYBOARD),
        ("CUT", CUT),
        ("CHECK", CHECK),
        ("FIND", FIND),
        ("ZOOM_OUT", ZOOM_OUT),
        ("ZOOM_IN", ZOOM_IN),
        ("PAINT", PAINT),
        ("PAUSE", PAUSE),
        ("EDIT", EDIT),
        ("AUTO_ORIENT", AUTO_ORIENT),
        ("PREPARE", PREPARE),
        ("PERSPECTIVE", PERSPECTIVE),
        ("PLAY", PLAY),
        ("ADD", ADD),
        ("PRINTER", PRINTER),
        ("HELP", HELP),
        ("ARMED", ARMED),
        ("MEASURE", MEASURE),
        ("INVERT", INVERT),
        ("PICK_SMALL", PICK_SMALL),
        ("GENERAL", GENERAL),
        ("PARAMETERS", PARAMETERS),
        ("MASK", MASK),
        ("SLICE", SLICE),
        ("SLICE_TO_FILE", SLICE_TO_FILE),
        ("RELIEF", RELIEF),
        ("STOP", STOP),
        ("FLIP", FLIP),
        ("REMOVE", REMOVE),
        ("IMPORT", IMPORT),
        ("SUPPORTS", SUPPORTS),
        ("DROP_HERE", DROP_HERE),
        ("FIT", FIT),
        ("CENTRE", CENTRE),
        ("LAY_ON_FACE", LAY_ON_FACE),
        ("TEXT", TEXT),
        ("COMBINE", COMBINE),
        ("CAMERA", CAMERA),
        ("WARNING", WARNING),
        ("NETWORK", NETWORK),
        ("SHAPE", SHAPE),
        ("CANCEL", CANCEL),
        ("DROP_TO_PLATE", DROP_TO_PLATE),
        ("PRESET", PRESET),
        ("ELSEWHERE", ELSEWHERE),
        ("PROFILES", PROFILES),
        ("TEXTURE", TEXTURE),
        ("POINTS", POINTS),
        ("SUPPORT_TIPS", SUPPORT_TIPS),
        ("SUPPORT_CONTACTS", SUPPORT_CONTACTS),
        ("PLANES", PLANES),
        ("CUT_LINE", CUT_LINE),
        ("PARTS", PARTS),
        ("FONT", FONT),
        ("ERROR", ERROR),
        ("INFO", INFO),
        ("APPEARANCE", APPEARANCE),
        ("STEP_LATER", STEP_LATER),
        ("MOVE_UP", MOVE_UP),
        ("MOVE_DOWN", MOVE_DOWN),
        ("EXPRESSION", EXPRESSION),
        ("VARIABLE", VARIABLE),
        ("CHANGES", CHANGES),
        ("MOVE_TO_PLATE", MOVE_TO_PLATE),
        ("ALL_PLATES", ALL_PLATES),
        ("MENU", MENU),
        ("MORE", MORE),
        ("UNDO", UNDO),
        ("REDO", REDO),
        ("RECENT", RECENT),
        ("NEW_PROJECT", NEW_PROJECT),
        ("SELECT_ALL", SELECT_ALL),
        ("TEST_PRINT", TEST_PRINT),
        ("KEY_SHIFT", KEY_SHIFT),
        ("KEY_BACKSPACE", KEY_BACKSPACE),
        ("KEY_COMMAND", KEY_COMMAND),
        ("KEY_CONTROL", KEY_CONTROL),
        ("KEY_RETURN", KEY_RETURN),
        ("KEY_OPTION", KEY_OPTION),
        ("KEY_CLICK", KEY_CLICK),
        ("KEY_DRAG", KEY_DRAG),
    ];

    /// Names the glyph table gives one glyph: a caret folds a block and steps a layer down alike,
    /// and Settings' General and its profiles share the sliders.
    const SHARED: &[[&str; 2]] = &[["CARET_DOWN", "LAYER_DOWN"], ["GENERAL", "PROFILES"]];

    #[test]
    fn no_glyph_stands_for_two_meanings() {
        let mut by_glyph: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (name, glyph) in NAMED {
            by_glyph.entry(glyph).or_default().push(name);
        }
        for names in by_glyph.values().filter(|names| names.len() > 1) {
            assert!(
                SHARED
                    .iter()
                    .any(|pair| names.len() == 2 && pair.iter().all(|n| names.contains(n))),
                "{names:?} share one glyph, and the glyph table gives each its own"
            );
        }
    }
}
