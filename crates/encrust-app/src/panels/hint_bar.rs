//! How to work the viewport with the tool in hand, under the tool row; drawn only for a
//! tool the pointer does something with there. See `docs/design/ui-screens.md`.

use egui::{Align2, Id, Modifiers, Rect, pos2};

use crate::cut::parts::{PartsStep, PartsTool};
use crate::cut::{CLOSED_POINTS, CutMode};
use crate::drain::Placing as Drain;
use crate::i18n::tr;
use crate::measure::{Snap, Target};
use crate::panels::Window;
use crate::panels::viewport_panel::moves_by_hand;
use crate::relief::ReliefMode;
use crate::repair::{Picking, RepairMode};
use crate::supports::Placing as Supports;
use crate::ui::{hint_bar, hint_bar_names, icon};
use crate::workspace::Tool;

/// The tool in hand's hint bar at the top of `room`, centred in it; the keys alone, flush with
/// the tool `row`'s left, when it is narrow or `keys_only`, as beside the mask. A narrow window
/// keeps it at the `room`'s left either way.
pub fn ui(ui: &egui::Ui, window: &Window, room: Rect, row: Option<Rect>, keys_only: bool) {
    let Some(named) = pairs(window, &Keys::words(ui.ctx())) else {
        return;
    };
    let glyphs = pairs(window, &Keys::glyphs(ui.ctx())).unwrap_or_default();
    let named: Vec<(&str, &str)> = named
        .iter()
        .map(|(key, what)| (key.as_str(), what.as_str()))
        .collect();
    let keys: Vec<&str> = glyphs.iter().map(|(key, _)| key.as_str()).collect();
    let names_room = if keys_only { 0.0 } else { room.width() };
    let flush = row.filter(|_| !hint_bar_names(ui, &named, names_room));
    let (corner, pivot, width) = match flush {
        Some(row) => (
            pos2(row.left(), room.top()),
            Align2::LEFT_TOP,
            room.right() - row.left(),
        ),
        None if window.view.options.narrow.is_some() => {
            (room.left_top(), Align2::LEFT_TOP, room.width())
        }
        None => (room.center_top(), Align2::CENTER_TOP, room.width()),
    };
    egui::Area::new(Id::new("hint-bar"))
        .order(egui::Order::Middle)
        .fixed_pos(corner)
        .pivot(pivot)
        .show(ui.ctx(), |ui| {
            hint_bar(ui, &named, &keys, [names_room.min(width), width])
        });
}

/// What the keys and the pointer's moves are called: in words, or as glyphs where the bar
/// is short of room.
struct Keys {
    alt: String,
    command: String,
    shift: String,
    click: String,
    drag: String,
    enter: String,
    backspace: String,
    glyphs: bool,
}

impl Keys {
    fn words(ctx: &egui::Context) -> Self {
        Self {
            alt: ctx.format_modifiers(Modifiers::ALT),
            command: ctx.format_modifiers(Modifiers::COMMAND),
            shift: tr!("hint-shift"),
            click: tr!("hint-click"),
            drag: tr!("hint-drag"),
            enter: tr!("hint-enter"),
            backspace: tr!("hint-backspace"),
            glyphs: false,
        }
    }

    /// The mouse's glyphs, and the Mac's key symbols; elsewhere the modifiers keep their names.
    fn glyphs(ctx: &egui::Context) -> Self {
        let words = Self::words(ctx);
        let mac = cfg!(target_os = "macos");
        let glyph = |glyph: &str, word: String| if mac { glyph.to_owned() } else { word };
        Self {
            alt: glyph(icon::KEY_OPTION, words.alt),
            command: glyph(icon::KEY_COMMAND, words.command),
            shift: glyph(icon::KEY_SHIFT, words.shift),
            click: icon::KEY_CLICK.to_owned(),
            drag: icon::KEY_DRAG.to_owned(),
            enter: glyph(icon::KEY_RETURN, words.enter),
            backspace: glyph(icon::KEY_BACKSPACE, words.backspace),
            glyphs: true,
        }
    }

    /// A click with `modifier` held.
    fn click_with(&self, modifier: &str) -> String {
        match self.glyphs {
            true => format!("{modifier} {}", self.click),
            false => tr!("hint-modifier-click", key = modifier.to_owned()),
        }
    }

    /// A drag with `modifier` held.
    fn drag_with(&self, modifier: &str) -> String {
        match self.glyphs {
            true => format!("{modifier} {}", self.drag),
            false => tr!("hint-modifier-drag", key = modifier.to_owned()),
        }
    }
}

/// Each key, a click or drag with its modifier, and what it does for the tool in hand;
/// `None` for a tool the pointer does nothing with in the viewport.
fn pairs(window: &Window, keys: &Keys) -> Option<Vec<(String, String)>> {
    let click = |what: String| (keys.click.clone(), what);
    let remove = || (keys.click_with(&keys.alt), tr!("hint-remove"));
    let tools = &window.tools;
    let pairs = match *window.tool {
        Tool::Measure => measure(window, keys),
        Tool::Hollow => vec![
            click(tr!("hint-hollow-solid")),
            (keys.click_with(&keys.shift), tr!("hint-hollow-rod")),
            remove(),
        ],
        Tool::Drain => {
            let first = match tools.drain.placing {
                Drain::Hole => tr!("hint-drain-hole"),
                Drain::Channel => tr!("hint-drain-channel"),
            };
            vec![click(first), remove()]
        }
        tool if tools.orient.paints_shown(tool, tools.supports.placing) => {
            brush(keys, tr!("hint-paint-shown"))
        }
        _ if moves_by_hand(window) && !window.doc.scene.selection().is_empty() => {
            vec![(keys.drag_with(&keys.shift), tr!("hint-gizmo-steps"))]
        }
        Tool::Relief => match tools.relief.mode {
            ReliefMode::Text => vec![
                click(tr!("hint-relief-write")),
                (
                    keys.click_with(&keys.command),
                    tr!("hint-pick-without-writing"),
                ),
            ],
            ReliefMode::Texture if tools.relief.paints() => brush(keys, tr!("hint-paint")),
            _ => return None,
        },
        Tool::Supports => supports(keys, !tools.supports.picked.is_empty()),
        Tool::Paint => match tools.supports.placing {
            Supports::Point => vec![
                click(tr!("hint-supports-place")),
                (keys.click_with(&keys.shift), tr!("hint-supports-line")),
                remove(),
            ],
            Supports::Paint => brush(keys, tr!("hint-area-paint")),
            Supports::Block => brush(keys, tr!("hint-area-block")),
            Supports::Erase => vec![(keys.drag.clone(), tr!("hint-erase"))],
        },
        Tool::Repair if tools.repair.mode == RepairMode::Faces => match tools.repair.picking {
            Picking::Faces => vec![
                (keys.drag.clone(), tr!("hint-repair-faces")),
                (keys.drag_with(&keys.alt), tr!("hint-let-go")),
            ],
            Picking::Edges => vec![click(tr!("hint-repair-edge"))],
        },
        Tool::Cut => return cut(window, keys),
        _ => return None,
    };
    Some(pairs)
}

/// Supports' keys in Pick: picking and carrying, and the handles' steps once something is
/// `picked`.
fn supports(keys: &Keys, picked: bool) -> Vec<(String, String)> {
    let mut pairs = vec![
        (keys.click.clone(), tr!("hint-supports-pick")),
        (keys.drag.clone(), tr!("hint-supports-carry")),
        (keys.drag_with(&keys.alt), tr!("hint-supports-level")),
        (keys.click_with(&keys.shift), tr!("hint-supports-add")),
    ];
    if picked {
        pairs.push((keys.drag_with(&keys.shift), tr!("hint-supports-steps")));
    }
    pairs
}

/// The Cut tool's keys for its mode and what is in hand.
fn cut(window: &Window, keys: &Keys) -> Option<Vec<(String, String)>> {
    let cut = &window.tools.cut;
    let pairs = match cut.mode {
        _ if cut.places() && window.doc.scene.selected_shown().is_some() => cut_spots(keys),
        _ if cut.draws_line() => cut_line(window, keys),
        CutMode::Parts if cut.picking_part => {
            vec![(keys.click.clone(), tr!("hint-cut-part"))]
        }
        CutMode::Plane if cut.through.is_some() => vec![
            (keys.click.clone(), tr!("hint-cut-through-point")),
            (tr!("hint-esc"), tr!("hint-cut-through-stop")),
        ],
        CutMode::Parts => {
            cut.parts.painting(window.doc.scene.selected_shown()?)?;
            cut_parts(&cut.parts, keys)
        }
        _ => return None,
    };
    Some(pairs)
}

/// Measure's keys: the next point or face, measuring off the snap, and starting again.
fn measure(window: &Window, keys: &Keys) -> Vec<(String, String)> {
    let measure = &window.tools.measure;
    let first = match (measure.target, measure.start().is_some()) {
        (Target::Points, false) => tr!("hint-measure-two-points"),
        (Target::Points, true) => tr!("hint-measure-second-point"),
        (Target::Planes, false) => tr!("hint-measure-two-faces"),
        (Target::Planes, true) => tr!("hint-measure-second-face"),
    };
    let mut pairs = vec![(keys.click.clone(), first)];
    if measure.target == Target::Points && measure.snap != Snap::Free {
        pairs.push((keys.click_with(&keys.alt), tr!("hint-measure-freely")));
    }
    pairs.push((tr!("hint-esc"), tr!("hint-clear")));
    pairs
}

/// The Cut tool's keys while it draws a line: the next point, putting it down off the snap,
/// one on the line, carrying or removing one, closing, taking back and starting again.
fn cut_line(window: &Window, keys: &Keys) -> Vec<(String, String)> {
    let cut = &window.tools.cut;
    let line = cut.line_in_hand();
    let next = match line.is_empty() || line.is_closed() {
        true => tr!("hint-cut-line-first"),
        false => tr!("hint-cut-line-next"),
    };
    let mut pairs = vec![(keys.click.clone(), next)];
    if cut.snap != Snap::Free {
        pairs.push((keys.click_with(&keys.alt), tr!("hint-cut-line-freely")));
    }
    if line.is_empty() {
        return pairs;
    }
    if line.len() > 1 {
        pairs.push((keys.click.clone(), tr!("hint-cut-line-insert")));
    }
    pairs.extend(point_moves(keys));
    if !line.is_closed() && line.len() >= CLOSED_POINTS {
        pairs.push((keys.enter.clone(), tr!("hint-cut-line-close")));
    }
    pairs.push((keys.backspace.clone(), tr!("hint-cut-line-take-back")));
    pairs.push((tr!("hint-esc"), tr!("hint-clear")));
    pairs
}

/// The Cut tool's keys while fixings are put down by hand: the next one, carrying one, and
/// taking one away.
fn cut_spots(keys: &Keys) -> Vec<(String, String)> {
    vec![
        (keys.click.clone(), tr!("hint-cut-spot-add")),
        (keys.drag.clone(), tr!("hint-cut-spot-move")),
        (keys.click_with(&keys.alt), tr!("hint-cut-spot-remove")),
    ]
}

/// Carrying a point of a line and taking it away.
fn point_moves(keys: &Keys) -> [(String, String); 2] {
    [
        (keys.drag.clone(), tr!("hint-cut-line-move")),
        (keys.click_with(&keys.alt), tr!("hint-cut-line-remove")),
    ]
}

/// The Parts mode's keys: picking a part, its brush, or carrying a point of the chosen cut.
fn cut_parts(parts: &PartsTool, keys: &Keys) -> Vec<(String, String)> {
    match parts.step {
        PartsStep::Parts if parts.brushing => vec![
            (keys.drag.clone(), tr!("hint-cut-parts-paint")),
            (keys.drag_with(&keys.alt), tr!("hint-cut-parts-give")),
        ],
        PartsStep::Parts => vec![(keys.click.clone(), tr!("hint-cut-parts-pick"))],
        PartsStep::Cuts | PartsStep::Joints => {
            let mut pairs = vec![(keys.click.clone(), tr!("hint-cut-parts-choose"))];
            if parts.cuts.chosen.is_some() {
                pairs.push((keys.click.clone(), tr!("hint-cut-line-insert")));
                pairs.extend(point_moves(keys));
            }
            pairs
        }
    }
}

/// A brush's keys: a drag lays `what` down, with Alt it takes it off.
fn brush(keys: &Keys, what: String) -> Vec<(String, String)> {
    vec![
        (keys.drag.clone(), what),
        (keys.drag_with(&keys.alt), tr!("hint-erase")),
    ]
}
