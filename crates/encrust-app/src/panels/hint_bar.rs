//! How to work the viewport with the tool in hand, under the tool row; drawn only for a
//! tool the pointer does something with there. See `docs/design/ui-screens.md`.

mod keys;
mod touch;

use egui::{Align2, Id, Modifiers, Rect, pos2};

use keys::{Key, Keys};
use touch::At;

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
use crate::ui::{by_fingers, hint_bar, hint_bar_names};
use crate::workspace::Tool;

/// What the pointer or a key does for the tool in hand.
type Hint = (Key, String);

/// The tool in hand's hint bar at the top of `room`, centred in it; the keys alone, flush with
/// the tool `row`'s left, when it is narrow or `keys_only`, as beside the mask. A narrow window
/// keeps it at the `room`'s left either way.
pub fn ui(ui: &egui::Ui, window: &mut Window, room: Rect, row: Option<Rect>, keys_only: bool) {
    if by_fingers() {
        let at = match window.view.options.narrow {
            Some(_) => At::TopLeft,
            None => At::Top,
        };
        return touch::ui(ui, window, room, at);
    }
    window.view.held = Modifiers::NONE;
    let Some(named) = pairs(window, &Keys::words(ui.ctx())) else {
        return;
    };
    let glyphs = pairs(window, &Keys::glyphs(ui.ctx())).unwrap_or_default();
    let named: Vec<(&str, &str)> = named
        .iter()
        .map(|(key, what)| (key.face.as_str(), what.as_str()))
        .collect();
    let keys: Vec<&str> = glyphs.iter().map(|(key, _)| key.face.as_str()).collect();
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

/// The bar at the foot of `room`, as a small screen worked by fingers has it: near the thumb,
/// and off the model.
pub fn at_foot(ui: &egui::Ui, window: &mut Window, room: Rect) {
    touch::ui(ui, window, room, At::Foot);
}

/// Each key, a click or drag with its modifier, and what it does for the tool in hand;
/// `None` for a tool the pointer does nothing with in the viewport.
fn pairs(window: &Window, keys: &Keys) -> Option<Vec<Hint>> {
    let click = |what: String| (keys.click.clone(), what);
    let remove = |said: String| {
        let key = keys.click_with(&keys.alt).named(tr!("touch-remove"));
        (key.saying(said), tr!("hint-remove"))
    };
    let tools = &window.tools;
    let pairs = match *window.tool {
        Tool::Measure => measure(window, keys),
        Tool::Hollow => vec![
            click(tr!("hint-hollow-solid")),
            (
                keys.click_with(&keys.shift)
                    .named(tr!("touch-rod"))
                    .saying(tr!("touch-rod-said")),
                tr!("hint-hollow-rod"),
            ),
            remove(tr!("touch-remove-blocker")),
        ],
        Tool::Drain => {
            let first = match tools.drain.placing {
                Drain::Hole => tr!("hint-drain-hole"),
                Drain::Channel => tr!("hint-drain-channel"),
            };
            vec![click(first), remove(tr!("touch-remove-hole"))]
        }
        tool if tools.orient.paints_shown(tool, tools.supports.placing) => {
            brush(keys, tr!("hint-paint-shown"))
        }
        _ if moves_by_hand(window) && moves(window, keys).is_some() => moves(window, keys)?,
        Tool::Relief => match tools.relief.mode {
            ReliefMode::Text => vec![
                click(tr!("hint-relief-write")),
                (
                    keys.click_with(&keys.command)
                        .named(tr!("touch-pick"))
                        .saying(tr!("touch-pick-said")),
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
                (
                    keys.click_with(&keys.shift)
                        .named(tr!("touch-line"))
                        .saying(tr!("touch-line-said")),
                    tr!("hint-supports-line"),
                ),
                remove(tr!("touch-remove-support")),
            ],
            Supports::Paint => with_surface(keys, brush(keys, tr!("hint-area-paint"))),
            Supports::Block => with_surface(keys, brush(keys, tr!("hint-area-block"))),
            Supports::Erase => with_surface(keys, vec![(keys.drag.clone(), tr!("hint-erase"))]),
        },
        Tool::Repair if tools.repair.mode == RepairMode::Faces => match tools.repair.picking {
            Picking::Faces => with_surface(
                keys,
                vec![
                    (keys.drag.clone(), tr!("hint-repair-faces")),
                    (
                        keys.drag_with(&keys.alt)
                            .named(tr!("touch-let-go"))
                            .saying(tr!("touch-let-go-said")),
                        tr!("hint-let-go"),
                    ),
                ],
            ),
            Picking::Edges => vec![click(tr!("hint-repair-edge"))],
        },
        Tool::Cut => return cut(window, keys),
        _ => return None,
    };
    Some(pairs)
}

/// The handles' steps once a model is picked and, where a finger has no key to hold, picking
/// more than one.
fn moves(window: &Window, keys: &Keys) -> Option<Vec<Hint>> {
    let scene = &window.doc.scene;
    let mut pairs = Vec::new();
    if keys.fingers && scene.objects().len() > 1 {
        let several = keys.click_with(&keys.command).named(tr!("touch-several"));
        pairs.push((several, tr!("touch-several-models")));
    }
    if !scene.selection().is_empty() {
        let steps = keys
            .drag_with(&keys.shift)
            .named(tr!("touch-steps"))
            .saying(tr!("touch-steps-said"));
        pairs.push((steps, tr!("hint-gizmo-steps")));
    }
    (!pairs.is_empty()).then_some(pairs)
}

/// Supports' keys in Pick: picking and carrying, and the handles' steps once something is
/// `picked`.
fn supports(keys: &Keys, picked: bool) -> Vec<Hint> {
    let mut pairs = vec![
        (keys.click.clone(), tr!("hint-supports-pick")),
        (keys.drag.clone(), tr!("hint-supports-carry")),
        (
            keys.drag_with(&keys.alt)
                .named(tr!("touch-level"))
                .saying(tr!("touch-level-said")),
            tr!("hint-supports-level"),
        ),
        (
            keys.click_with(&keys.shift)
                .named(tr!("touch-several"))
                .saying(tr!("touch-several-supports")),
            tr!("hint-supports-add"),
        ),
    ];
    if picked {
        pairs.push((
            keys.drag_with(&keys.shift)
                .named(tr!("touch-steps"))
                .saying(tr!("touch-steps-supports")),
            tr!("hint-supports-steps"),
        ));
    }
    pairs
}

/// The Cut tool's keys for its mode and what is in hand.
fn cut(window: &Window, keys: &Keys) -> Option<Vec<Hint>> {
    let cut = &window.tools.cut;
    let pairs = match cut.mode {
        _ if cut.places() && window.doc.scene.selected_shown().is_some() => cut_spots(keys),
        _ if cut.draws_line() => cut_line(window, keys),
        CutMode::Parts if cut.picking_part => {
            vec![(keys.click.clone(), tr!("hint-cut-part"))]
        }
        CutMode::Plane if cut.through.is_some() => vec![
            (keys.click.clone(), tr!("hint-cut-through-point")),
            (
                keys.escape.clone().named(tr!("touch-stop")),
                tr!("hint-cut-through-stop"),
            ),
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
fn measure(window: &Window, keys: &Keys) -> Vec<Hint> {
    let measure = &window.tools.measure;
    let first = match (measure.target, measure.start().is_some()) {
        (Target::Points, false) => tr!("hint-measure-two-points"),
        (Target::Points, true) => tr!("hint-measure-second-point"),
        (Target::Planes, false) => tr!("hint-measure-two-faces"),
        (Target::Planes, true) => tr!("hint-measure-second-face"),
    };
    let mut pairs = vec![(keys.click.clone(), first)];
    if measure.target == Target::Points && measure.snap != Snap::Free {
        pairs.push((
            keys.click_with(&keys.alt)
                .named(tr!("touch-freely"))
                .saying(tr!("touch-freely-said")),
            tr!("hint-measure-freely"),
        ));
    }
    pairs.push((
        keys.escape.clone().named(tr!("touch-clear")),
        tr!("hint-clear"),
    ));
    pairs
}

/// The Cut tool's keys while it draws a line: the next point, putting it down off the snap,
/// one on the line, carrying or removing one, closing, taking back and starting again.
fn cut_line(window: &Window, keys: &Keys) -> Vec<Hint> {
    let cut = &window.tools.cut;
    let line = cut.line_in_hand();
    let next = match line.is_empty() || line.is_closed() {
        true => tr!("hint-cut-line-first"),
        false => tr!("hint-cut-line-next"),
    };
    let mut pairs = vec![(keys.click.clone(), next)];
    if cut.snap != Snap::Free {
        pairs.push((
            keys.click_with(&keys.alt)
                .named(tr!("touch-freely"))
                .saying(tr!("touch-freely-said")),
            tr!("hint-cut-line-freely"),
        ));
    }
    if line.is_empty() {
        return pairs;
    }
    if line.len() > 1 {
        pairs.push((keys.click.clone(), tr!("hint-cut-line-insert")));
    }
    pairs.extend(point_moves(keys));
    if !line.is_closed() && line.len() >= CLOSED_POINTS {
        pairs.push((
            keys.enter.clone().named(tr!("touch-close-line")),
            tr!("hint-cut-line-close"),
        ));
    }
    pairs.push((
        keys.backspace.clone().named(tr!("touch-take-back")),
        tr!("hint-cut-line-take-back"),
    ));
    pairs.push((
        keys.escape.clone().named(tr!("touch-clear")),
        tr!("hint-clear"),
    ));
    pairs
}

/// The Cut tool's keys while fixings are put down by hand: the next one, carrying one, and
/// taking one away.
fn cut_spots(keys: &Keys) -> Vec<Hint> {
    vec![
        (keys.click.clone(), tr!("hint-cut-spot-add")),
        (keys.drag.clone(), tr!("hint-cut-spot-move")),
        (
            keys.click_with(&keys.alt)
                .named(tr!("touch-remove"))
                .saying(tr!("touch-remove-fixing")),
            tr!("hint-cut-spot-remove"),
        ),
    ]
}

/// Carrying a point of a line and taking it away.
fn point_moves(keys: &Keys) -> [Hint; 2] {
    [
        (keys.drag.clone(), tr!("hint-cut-line-move")),
        (
            keys.click_with(&keys.alt)
                .named(tr!("touch-remove"))
                .saying(tr!("touch-remove-point")),
            tr!("hint-cut-line-remove"),
        ),
    ]
}

/// The Parts mode's keys: picking a part, its brush, or carrying a point of the chosen cut.
fn cut_parts(parts: &PartsTool, keys: &Keys) -> Vec<Hint> {
    match parts.step {
        PartsStep::Parts if parts.brushing => vec![
            (keys.drag.clone(), tr!("hint-cut-parts-paint")),
            (
                keys.drag_with(&keys.alt)
                    .named(tr!("touch-give"))
                    .saying(tr!("touch-give-said")),
                tr!("hint-cut-parts-give"),
            ),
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

/// `pairs` and, where a finger has no keys to hold, a whole surface at a tap.
fn with_surface(keys: &Keys, mut pairs: Vec<Hint>) -> Vec<Hint> {
    if keys.fingers {
        let both = (String::new(), Modifiers::COMMAND | Modifiers::SHIFT);
        let whole = keys.click_with(&both).named(tr!("touch-surface"));
        pairs.push((whole, tr!("touch-whole-surface")));
    }
    pairs
}

/// A brush's keys: a drag lays `what` down, with Alt it takes it off.
fn brush(keys: &Keys, what: String) -> Vec<Hint> {
    vec![
        (keys.drag.clone(), what),
        (
            keys.drag_with(&keys.alt)
                .named(tr!("touch-erase"))
                .saying(tr!("touch-erase-said")),
            tr!("hint-erase"),
        ),
    ]
}
