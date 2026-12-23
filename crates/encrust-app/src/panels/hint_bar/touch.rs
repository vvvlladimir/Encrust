//! The hint bar under fingers: what a tap does, and a chip for every hint that asks for a key.

use egui::{Align2, Id, Modifiers, Pos2, Rect, vec2};

use super::keys::{By, Key, Keys};
use super::{Hint, pairs};
use crate::panels::Window;
use crate::shortcuts::act;
use crate::ui::{TouchChip, theme, touch_bar, touch_said};

/// Where the bar stands in its room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum At {
    /// In the middle of its top.
    Top,
    /// At its top left.
    TopLeft,
    /// At its foot, where a thumb is, with what a tap does behind its question mark.
    Foot,
}

impl At {
    fn place(self, room: Rect) -> (Pos2, Align2) {
        match self {
            Self::Top => (room.center_top(), Align2::CENTER_TOP),
            Self::TopLeft => (room.left_top(), Align2::LEFT_TOP),
            Self::Foot => (room.left_bottom(), Align2::LEFT_BOTTOM),
        }
    }

    /// Where the words of a held chip stand beside the `bar`.
    fn said(self, bar: Rect) -> (Pos2, Align2) {
        let gap = vec2(0.0, theme::ICON_GAP);
        match self {
            Self::Top => (bar.center_bottom() + gap, Align2::CENTER_TOP),
            Self::TopLeft => (bar.left_bottom() + gap, Align2::LEFT_TOP),
            Self::Foot => (bar.left_top() - gap, Align2::LEFT_BOTTOM),
        }
    }
}

/// The bar in `room`, and what its chips ask for: a key held until the chip is tapped again or
/// the tool no longer has it, or a key pressed once.
pub(super) fn ui(ui: &egui::Ui, window: &mut Window, room: Rect, at: At) {
    let hints = pairs(window, &Keys::touch(ui.ctx())).unwrap_or_default();
    let held = By::Held(window.view.held);
    if !hints.iter().any(|(key, _)| key.by == held) {
        window.view.held = Modifiers::NONE;
    }
    let (plain, keyed): (Vec<&Hint>, Vec<&Hint>) =
        (hints.iter()).partition(|(key, _)| key.by == By::Finger);
    if hints.is_empty() {
        return;
    }
    let chips: Vec<TouchChip<'_>> = keyed
        .iter()
        .map(|(key, what)| TouchChip {
            name: &key.name,
            what: said(key, what),
            held: key.by == held,
        })
        .collect();
    let gestures: Vec<_> = (plain.iter())
        .map(|(key, what)| (&*key.face, &**what))
        .collect();
    let (corner, pivot) = at.place(room);
    let bar = egui::Area::new(Id::new("hint-bar"))
        .order(egui::Order::Middle)
        .fixed_pos(corner)
        .pivot(pivot)
        .show(ui.ctx(), |ui| {
            touch_bar(ui, &gestures, &chips, room.width(), at == At::Foot)
        });
    if let Some((key, what)) = keyed.iter().find(|(key, _)| key.by == held) {
        let (corner, pivot) = at.said(bar.response.rect);
        egui::Area::new(Id::new("hint-said"))
            .order(egui::Order::Middle)
            .interactable(false)
            .fixed_pos(corner)
            .pivot(pivot)
            .show(ui.ctx(), |ui| {
                touch_said(ui, said(key, what), room.width());
            });
    }
    let tapped = bar.inner.and_then(|index| keyed.get(index));
    if let Some((key, _)) = tapped {
        follow(window, key.by);
    }
}

/// What the chip of `key` says of itself: its own sentence, or `what` the hint does.
fn said<'a>(key: &'a Key, what: &'a str) -> &'a str {
    match key.said.is_empty() {
        true => what,
        false => &key.said,
    }
}

fn follow(window: &mut Window, by: By) {
    match by {
        By::Held(modifiers) if window.view.held == modifiers => {
            window.view.held = Modifiers::NONE;
        }
        By::Held(modifiers) => window.view.held = modifiers,
        By::Pressed(action) => act(window, action),
        By::Finger => {}
    }
}
