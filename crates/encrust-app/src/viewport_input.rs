use core_geometry::Vec2;

/// Points the cursor may travel between press and release and still count as a click
/// rather than a drag.
const CLICK_SLOP_POINTS: f32 = 4.0;

/// What the viewport is doing with the pointer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Drag {
    #[default]
    None,
    Orbit,
    Pan,
}

/// The raw pointer state one frame of the viewport reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pointer {
    pub over_viewport: bool,
    /// Where the cursor is, in panel points.
    pub position: Option<Vec2>,
    /// A mouse button went down this frame.
    pub pressed: bool,
    pub primary_down: bool,
    /// The secondary or middle button, either of which pans.
    pub pan_button_down: bool,
    pub shift: bool,
    /// Option on a Mac, Alt elsewhere.
    pub alt: bool,
    /// Cmd on a Mac, Ctrl elsewhere: a click with it held picks the model in every tool.
    pub command: bool,
    pub delta: Vec2,
    pub scroll: f32,
    /// How much further apart two or more fingers are than on the last frame, as a ratio, while
    /// they are down. `position` and `delta` are then their middle's, and no button reads down.
    pub pinch: Option<f32>,
}

impl Pointer {
    /// A pointer that is doing nothing, which is what the viewport reads while something
    /// modal is over it.
    pub fn idle() -> Self {
        Self {
            over_viewport: false,
            position: None,
            pressed: false,
            primary_down: false,
            pan_button_down: false,
            shift: false,
            alt: false,
            command: false,
            delta: Vec2::ZERO,
            scroll: 0.0,
            pinch: None,
        }
    }

    /// Whether the wheel turned or the fingers spread over the view this frame, which zooms it.
    pub fn zooms(&self) -> bool {
        self.over_viewport && (self.scroll != 0.0 || self.pinch.is_some_and(|ratio| ratio != 1.0))
    }

    fn any_button_down(&self) -> bool {
        self.primary_down || self.pan_button_down
    }
}

/// What the viewport should do with this frame's pointer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gesture {
    pub drag: Drag,
    /// The press and release both landed on the viewport without moving: a selection.
    pub clicked: bool,
}

/// Which drag the viewport owns, carried across frames.
///
/// egui cannot arbitrate this for us. `transform-gizmo-egui` registers an interaction
/// widget one point across under the cursor on every frame it draws, and that widget is
/// created after the viewport's own, so it wins the pointer: from the first selected
/// model onwards the viewport's `Response` reports neither drags nor clicks. The viewport
/// therefore reads the raw pointer and decides for itself, yielding to the gizmo whenever
/// a handle is focused.
#[derive(Debug, Default)]
pub struct ViewportInput {
    drag: Drag,
    /// The press that started this drag was a left click on the viewport, and the cursor
    /// has not travelled far enough to stop being one.
    candidate_click: bool,
    travel_points: f32,
    /// The button is down on something else: a panel, a handle, or what the tool carries.
    held_elsewhere: bool,
    /// A second finger has joined, so what is left of the gesture neither turns the camera nor
    /// clicks until every finger is up.
    pinched: bool,
}

impl ViewportInput {
    /// Advances the gesture by one frame. `shift_clicks` is whether the tool in hand reads
    /// a shift press that stays put as a click; everywhere else shift only pans.
    pub fn update(
        &mut self,
        pointer: &Pointer,
        gizmo_focused: bool,
        shift_clicks: bool,
    ) -> Gesture {
        if pointer.pinch.is_some() {
            return self.pinch(pointer, gizmo_focused);
        }
        if !pointer.any_button_down() {
            return self.release();
        }
        if self.pinched {
            return Gesture::default();
        }

        if self.drag == Drag::None {
            // A drag starts only where it is pressed: on the viewport, off the gizmo, and
            // on the frame the button goes down, so a drag that began in another panel
            // never captures the camera on its way across.
            if !pointer.pressed || !pointer.over_viewport || gizmo_focused {
                self.held_elsewhere = true;
                return Gesture::default();
            }
            self.drag = if pointer.pan_button_down || pointer.shift {
                Drag::Pan
            } else {
                Drag::Orbit
            };
            self.candidate_click = pointer.primary_down && (shift_clicks || !pointer.shift);
            self.travel_points = 0.0;
        }

        self.travel_points += pointer.delta.length();
        if self.travel_points > CLICK_SLOP_POINTS {
            self.candidate_click = false;
        }

        Gesture {
            drag: self.drag,
            clicked: false,
        }
    }

    /// Leaves the press under way to what it landed on in the view, such as a support in hand: a
    /// second finger then does not take it for the camera.
    pub fn yield_press(&mut self) {
        self.held_elsewhere = true;
    }

    /// Two fingers slide the view and never turn it, unless the first is on something else.
    fn pinch(&mut self, pointer: &Pointer, gizmo_focused: bool) -> Gesture {
        if !self.pinched {
            let ours = self.drag != Drag::None || pointer.over_viewport && !gizmo_focused;
            self.drag = match ours && !self.held_elsewhere {
                true => Drag::Pan,
                false => Drag::None,
            };
            self.candidate_click = false;
            self.pinched = true;
        }
        Gesture {
            drag: self.drag,
            clicked: false,
        }
    }

    /// Ends the gesture, reporting a click when the pointer barely moved while it lasted.
    fn release(&mut self) -> Gesture {
        let clicked = self.candidate_click;
        *self = Self::default();
        Gesture {
            drag: Drag::None,
            clicked,
        }
    }
}

#[cfg(test)]
mod tests;
