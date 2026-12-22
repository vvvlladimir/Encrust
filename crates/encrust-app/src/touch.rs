//! Hands a finger to the window in the steps a mouse takes: over a thing, down on it, up,
//! gone. See `docs/decisions/0513-fingers-reach-the-window-in-a-mouses-steps.md`.

pub mod hands;

use std::collections::VecDeque;

use egui::{Event, PointerButton, TouchPhase};

/// Frames a finger rests over a thing before it presses: on the first the handles learn where
/// it is, on the second they answer that they are under it.
const HOVER_FRAMES: usize = 2;
/// How long a finger rests on a control to read what it is, which then does not press it, and
/// how long that stays up once the finger is gone, seconds.
const HOLD_S: f32 = 0.5;
const LINGER_S: f64 = 1.5;

/// The pointer events of fingers, spread over the frames to come.
#[derive(Debug, Default)]
pub struct FingerSteps {
    /// Fingers down, by their touch ids.
    down: Vec<egui::TouchId>,
    /// The first finger's press has been taken and its release has not: a browser reports both
    /// twice, as a pointer and as a touch.
    pressed: bool,
    /// What each coming frame is handed, the next first.
    frames: VecDeque<Vec<Event>>,
    /// When a lifted finger stops standing where it was, seconds of egui's clock.
    lingers_to: Option<f64>,
}

impl FingerSteps {
    /// Takes the pointer events a finger made out of `events` and puts back those due this
    /// frame, at `now_s`. A finger lifted off a thing whose tooltip it is `reading` stays over
    /// it a while. Answers whether more are to come, which needs another frame.
    pub fn pace(&mut self, events: &mut Vec<Event>, now_s: f64, reading: bool) -> bool {
        let touched = events
            .iter()
            .any(|event| matches!(event, Event::Touch { .. }));
        if !touched && self.down.is_empty() && self.frames.is_empty() {
            return false;
        }
        self.count(events);

        let (pointer, mut now): (Vec<Event>, Vec<Event>) =
            events.drain(..).partition(moves_the_pointer);
        for event in pointer {
            self.queue(event);
        }
        if !self.lingers(now_s, reading) {
            now.extend(self.frames.pop_front().unwrap_or_default());
        }
        *events = now;
        !self.frames.is_empty()
    }

    /// Whether the finger is gone but for a tooltip still being read. Another finger ends it.
    fn lingers(&mut self, now_s: f64, reading: bool) -> bool {
        let last = self.frames.len() == 1;
        let gone = last && matches!(self.frames[0][..], [Event::PointerGone]);
        if !gone {
            self.lingers_to = None;
            return false;
        }
        if self.lingers_to.is_none() && reading {
            self.lingers_to = Some(now_s + LINGER_S);
        }
        let stays = self.lingers_to.is_some_and(|to| now_s < to);
        if !stays {
            self.lingers_to = None;
        }
        stays
    }

    fn count(&mut self, events: &[Event]) {
        for event in events {
            let Event::Touch { id, phase, pos, .. } = event else {
                continue;
            };
            self.down.retain(|down| down != id);
            match phase {
                TouchPhase::Start | TouchPhase::Move => self.down.push(*id),
                TouchPhase::Cancel if self.down.is_empty() => self.let_go(*pos),
                TouchPhase::Cancel | TouchPhase::End => {}
            }
        }
    }

    /// A system gesture that takes the finger over is told as a cancel alone, with no release.
    fn let_go(&mut self, pos: egui::Pos2) {
        self.queue(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        self.queue(Event::PointerGone);
    }

    fn queue(&mut self, event: Event) {
        match event {
            Event::PointerButton {
                pos, pressed: true, ..
            } => {
                if !std::mem::replace(&mut self.pressed, true) {
                    self.frames.push_back(vec![Event::PointerMoved(pos)]);
                    self.frames.extend((1..HOVER_FRAMES).map(|_| Vec::new()));
                    self.frames.push_back(vec![event]);
                }
            }
            Event::PointerButton { pressed: false, .. } => {
                if std::mem::take(&mut self.pressed) {
                    self.release_now(event);
                }
            }
            // On a frame of its own: a release is somewhere only until the pointer is gone.
            Event::PointerGone => self.frames.push_back(vec![event]),
            _ => match self.frames.back_mut() {
                Some(last) => last.push(event),
                None => self.frames.push_back(vec![event]),
            },
        }
    }

    /// Hands on all that waits with the release. A browser opens a keyboard or a file picker
    /// only from inside the event that lifted the finger, so a release never waits a frame.
    fn release_now(&mut self, release: Event) {
        let mut now: Vec<Event> = self.frames.drain(..).flatten().collect();
        now.push(release);
        self.frames.push_back(now);
    }
}

fn moves_the_pointer(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone
    )
}

/// Lets a press land a little beside a control once a finger has touched the window, so what is
/// drawn for a mouse is large enough for a fingertip, and has a press held read the tooltip.
pub fn widen_reach(ctx: &egui::Context) {
    let reach = crate::ui::theme::TOUCH_REACH;
    let narrower = ctx.global_style().interaction.interact_radius < reach;
    if narrower && ctx.input(egui::InputState::has_touch_screen) {
        ctx.all_styles_mut(|style| {
            style.interaction.interact_radius = reach;
            style.interaction.tooltip_delay = HOLD_S;
        });
        ctx.options_mut(|options| options.input_options.max_click_duration = f64::from(HOLD_S));
    }
}

/// Whether a tooltip stood on the last frame.
pub fn reads_a_tooltip(ctx: &egui::Context) -> bool {
    ctx.memory(|memory| {
        let areas = memory.areas();
        areas
            .visible_layer_ids()
            .iter()
            .any(|layer| layer.order == egui::Order::Tooltip)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: egui::Pos2 = egui::pos2(40.0, 30.0);

    fn button(pressed: bool) -> Event {
        Event::PointerButton {
            pos: AT,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn touch(id: u64, phase: TouchPhase) -> Event {
        Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(id),
            phase,
            pos: AT,
            force: None,
        }
    }

    /// The pointer events of each frame, given those that arrive on the first few.
    fn paced(arriving: Vec<Vec<Event>>) -> Vec<Vec<Event>> {
        let mut steps = FingerSteps::default();
        let mut frames = Vec::new();
        let mut arriving = arriving.into_iter();
        loop {
            let next = arriving.next();
            let last = next.is_none();
            let mut events = next.unwrap_or_default();
            let more = steps.pace(&mut events, 0.0, false);
            events.retain(moves_the_pointer);
            frames.push(events);
            if last && !more {
                return frames;
            }
        }
    }

    #[test]
    fn a_finger_is_over_a_thing_two_frames_before_it_presses() {
        let frames = paced(vec![vec![button(true), touch(1, TouchPhase::Start)]]);
        assert_eq!(frames[0], [Event::PointerMoved(AT)]);
        assert_eq!(frames[1], []);
        assert_eq!(frames[2], [button(true)]);
    }

    #[test]
    fn a_lift_before_the_press_was_due_brings_the_press_and_release_at_once() {
        let down = vec![button(true), touch(1, TouchPhase::Start)];
        let frames = paced(vec![down, vec![button(false)]]);
        assert_eq!(frames[0], [Event::PointerMoved(AT)]);
        assert_eq!(frames[1], [button(true), button(false)]);
    }

    #[test]
    fn a_release_reported_as_a_pointer_and_as_a_touch_is_one_release() {
        let down = vec![button(true), touch(1, TouchPhase::Start)];
        let lift = vec![button(false), Event::PointerGone, touch(1, TouchPhase::End)];
        let frames = paced(vec![down, vec![], vec![], vec![button(false)], lift]);
        assert_eq!(frames[3], [button(false)]);
        assert_eq!(frames[4], [Event::PointerGone]);
    }

    #[test]
    fn a_second_finger_does_not_press_again() {
        let first = vec![button(true), touch(1, TouchPhase::Start)];
        let second = vec![button(true), touch(2, TouchPhase::Start)];
        let frames = paced(vec![first, vec![], vec![], second]);
        assert_eq!(frames[2], [button(true)]);
        assert_eq!(frames[3], []);
    }

    #[test]
    fn a_finger_the_system_takes_over_lets_go() {
        let down = vec![button(true), touch(1, TouchPhase::Start)];
        let cancel = vec![touch(1, TouchPhase::Cancel)];
        let frames = paced(vec![down, vec![], vec![], cancel]);
        assert_eq!(frames[3], [button(false)]);
        assert_eq!(frames[4], [Event::PointerGone]);
    }

    #[test]
    fn a_finger_lifted_off_a_tooltip_stays_until_it_is_read() {
        let mut steps = FingerSteps::default();
        let mut down = vec![button(true), touch(1, TouchPhase::Start)];
        steps.pace(&mut down, 0.0, false);
        let mut lift = vec![button(false), Event::PointerGone, touch(1, TouchPhase::End)];
        steps.pace(&mut lift, 1.0, true);
        let mut gone_at = |now_s: f64| {
            let mut events = Vec::new();
            steps.pace(&mut events, now_s, true);
            events == [Event::PointerGone]
        };
        assert!(!gone_at(1.1));
        assert!(!gone_at(1.0 + LINGER_S));
        assert!(gone_at(1.2 + LINGER_S));
    }

    #[test]
    fn a_mouse_is_handed_on_as_it_came() {
        let mut events = vec![Event::PointerMoved(AT), button(true), button(false)];
        let came = events.clone();
        assert!(!FingerSteps::default().pace(&mut events, 0.0, false));
        assert_eq!(events, came);
    }

    #[test]
    fn a_press_beside_a_control_takes_it_only_once_a_finger_has_touched() {
        let ctx = egui::Context::default();
        let reach = |events: Vec<Event>| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut drawn = ctx.run_ui(input, |ui| widen_reach(ui.ctx()));
            drawn.textures_delta.clear();
            ctx.global_style().interaction.interact_radius
        };
        let mouse = reach(vec![button(true), button(false)]);
        assert!(mouse < crate::ui::theme::TOUCH_REACH, "{mouse}");
        let finger = reach(vec![touch(1, TouchPhase::Start)]);
        assert!((finger - crate::ui::theme::TOUCH_REACH).abs() < f32::EPSILON);
    }
}
