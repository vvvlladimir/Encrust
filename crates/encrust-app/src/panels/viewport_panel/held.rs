//! What the hand holding something in the view is told: how far it went, why it may not stand.

use crate::ui::{on_touch, theme};

use super::bounds::{figure_on, figure_plate};

/// Where the first line stands from a cursor, and how much lower the next, points.
const BESIDE_CURSOR: egui::Vec2 = egui::vec2(36.0, 22.0);
const HELD_LINE: f32 = 22.0;

/// How far over a touch the middle of the first line stands, and how far to the side of one at
/// the top of the view its near edge does, points: clear of the fingertip.
const OVER_FINGER: f32 = 64.0;
const BESIDE_FINGER: f32 = 44.0;
/// Between two lines over a finger, points.
const LINE_GAP: f32 = 4.0;

/// What the hand holding something is told, `line` 0 or the one after it: below and to the right
/// of a cursor, larger and over a finger, which would hide it there.
pub(super) fn held_plate(
    ui: &egui::Ui,
    viewport: egui::Rect,
    line: u8,
    (text, colour): (String, egui::Color32),
) {
    let Some(at) = ui.input(|input| input.pointer.latest_pos()) else {
        return;
    };
    let painter = ui.painter_at(viewport);
    if !on_touch(ui.ctx()) {
        let under = egui::vec2(0.0, HELD_LINE * f32::from(line));
        return figure_plate(&painter, at + BESIDE_CURSOR + under, text, colour);
    }
    let galley = painter.layout_no_wrap(text, theme::figures(15.0), colour);
    let size = galley.size() + egui::vec2(16.0, 10.0);
    let plate = over_finger(viewport, at, size, line);
    figure_on(&painter, plate, galley, colour);
}

/// The plate of `line`, of `size`, over the `finger` and moved in to stay in `viewport`. Where
/// two lines have no room over it they stand beside it, on the side with more.
fn over_finger(viewport: egui::Rect, finger: egui::Pos2, size: egui::Vec2, line: u8) -> egui::Rect {
    let next = (size.y + LINE_GAP) * f32::from(line);
    let first = finger.y - OVER_FINGER - size.y / 2.0;
    let (x, top) = if first - size.y - LINE_GAP >= viewport.top() {
        (finger.x, first - next)
    } else {
        let off = BESIDE_FINGER + size.x / 2.0;
        let left = finger.x > viewport.center().x;
        let x = if left { finger.x - off } else { finger.x + off };
        (x, first.max(viewport.top()) + next)
    };
    let left = (x - size.x / 2.0).min(viewport.right() - size.x);
    egui::Rect::from_min_size(egui::pos2(left.max(viewport.left()), top), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: egui::Rect =
        egui::Rect::from_min_max(egui::pos2(0.0, 50.0), egui::pos2(400.0, 700.0));
    const SIZE: egui::Vec2 = egui::vec2(180.0, 28.0);

    #[test]
    fn what_a_finger_holds_is_told_clear_of_it_and_inside_the_view() {
        for x in [4.0, 200.0, 396.0] {
            for y in [55.0, 100.0, 130.0, 155.0, 400.0, 695.0] {
                let finger = egui::pos2(x, y);
                let lines = [0, 1].map(|line| over_finger(VIEW, finger, SIZE, line));
                for plate in lines {
                    assert!(VIEW.contains_rect(plate), "{plate:?} at {finger:?}");
                    let off = plate.distance_to_pos(finger);
                    assert!(off >= 20.0, "{plate:?} is {off} from {finger:?}");
                }
                assert!(!lines[0].intersects(lines[1]), "{lines:?} at {finger:?}");
            }
        }
    }
}
