//! The edges the window is resized by where it draws its own title bar and so has no frame of
//! the system's. See `docs/design/ui-design-system.md`.

use egui::{CursorIcon, Event, PointerButton, Pos2, RawInput, Rect, ResizeDirection};

/// macOS keeps its own frame round the window, and a browser's page is not resized from inside.
const DRAWN_BY_US: bool = !cfg!(any(target_os = "macos", target_arch = "wasm32"));
/// How far into the window an edge is held, and how far along it a corner reaches, points.
const EDGE: f32 = 6.0;
const CORNER: f32 = 16.0;

/// Hands a press on an edge to the system as a resize, before any control under it sees it.
pub fn take_press(ctx: &egui::Context, raw_input: &mut RawInput) {
    if !DRAWN_BY_US {
        return;
    }
    if let Some(direction) = pressed(raw_input) {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
    }
}

/// Shows which way the edge under the pointer goes. Last in the frame, over any control's cursor.
pub fn show_cursor(ctx: &egui::Context) {
    if !DRAWN_BY_US {
        return;
    }
    let direction = ctx.input(|input| {
        let free = resizable(input.viewport()) && !input.pointer.any_down();
        let at = input.pointer.hover_pos().filter(|_| free)?;
        direction_at(input.viewport_rect(), at)
    });
    if let Some(direction) = direction {
        ctx.set_cursor_icon(cursor(direction));
    }
}

/// Takes the press on an edge out of `raw_input`. A finger's is left: Wayland resizes by a mouse alone.
fn pressed(raw_input: &mut RawInput) -> Option<ResizeDirection> {
    let window = raw_input.screen_rect?;
    let touched = |event: &Event| matches!(event, Event::Touch { .. });
    if !resizable(raw_input.viewport()) || raw_input.events.iter().any(touched) {
        return None;
    }
    let (index, direction) =
        (raw_input.events.iter().enumerate()).find_map(|(index, event)| match event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                ..
            } => Some((index, direction_at(window, *pos)?)),
            _ => None,
        })?;
    raw_input.events.remove(index);
    Some(direction)
}

fn resizable(viewport: &egui::ViewportInfo) -> bool {
    !viewport.maximized.unwrap_or(false) && !viewport.fullscreen.unwrap_or(false)
}

fn direction_at(window: Rect, at: Pos2) -> Option<ResizeDirection> {
    if !window.contains(at) || window.shrink(EDGE).contains(at) {
        return None;
    }
    let north = at.y - window.top() < CORNER;
    let south = window.bottom() - at.y < CORNER;
    let west = at.x - window.left() < CORNER;
    let east = window.right() - at.x < CORNER;
    Some(match (north, south, west, east) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (true, _, _, true) => ResizeDirection::NorthEast,
        (_, true, true, _) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::North,
        (_, true, ..) => ResizeDirection::South,
        (_, _, true, _) => ResizeDirection::West,
        _ => ResizeDirection::East,
    })
}

fn cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}

#[cfg(test)]
mod tests {
    use egui::{pos2, vec2};

    use super::*;

    const WINDOW: Rect = Rect::from_min_max(Pos2::ZERO, pos2(800.0, 600.0));

    fn press(pos: Pos2) -> RawInput {
        RawInput {
            screen_rect: Some(WINDOW),
            events: vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn each_edge_and_corner_resizes_its_own_way() {
        for (x, y, expected) in [
            (400.0, 2.0, ResizeDirection::North),
            (400.0, 598.0, ResizeDirection::South),
            (2.0, 300.0, ResizeDirection::West),
            (798.0, 300.0, ResizeDirection::East),
            (2.0, 12.0, ResizeDirection::NorthWest),
            (788.0, 2.0, ResizeDirection::NorthEast),
            (12.0, 598.0, ResizeDirection::SouthWest),
            (798.0, 588.0, ResizeDirection::SouthEast),
        ] {
            assert_eq!(direction_at(WINDOW, pos2(x, y)), Some(expected), "{x} {y}");
        }
    }

    #[test]
    fn a_press_inside_the_edges_is_left_to_the_controls() {
        for at in [WINDOW.center(), WINDOW.right_top() + vec2(-10.0, 10.0)] {
            let mut input = press(at);
            assert_eq!(pressed(&mut input), None, "{at}");
            assert_eq!(input.events.len(), 1);
        }
    }

    #[test]
    fn a_press_on_an_edge_reaches_no_control() {
        let mut input = press(pos2(400.0, 2.0));
        assert_eq!(pressed(&mut input), Some(ResizeDirection::North));
        assert!(input.events.is_empty());
    }

    #[test]
    fn a_window_filling_the_screen_has_no_edges() {
        for fill in [
            |viewport: &mut egui::ViewportInfo| viewport.maximized = Some(true),
            |viewport: &mut egui::ViewportInfo| viewport.fullscreen = Some(true),
        ] {
            let mut input = press(pos2(400.0, 2.0));
            let root = input.viewports.entry(egui::ViewportId::ROOT).or_default();
            fill(root);
            assert_eq!(pressed(&mut input), None);
        }
    }

    #[test]
    fn a_fingers_press_on_an_edge_is_left_to_the_controls() {
        let mut input = press(pos2(400.0, 2.0));
        input.events.push(Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(1),
            phase: egui::TouchPhase::Start,
            pos: pos2(400.0, 2.0),
            force: None,
        });
        assert_eq!(pressed(&mut input), None);
    }
}
