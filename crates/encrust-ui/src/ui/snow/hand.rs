use egui::{CursorIcon, Id, Pos2, Rect, Sense, Ui, Vec2, pos2, vec2};

use super::ball::{Ball, SINK, gather};
use super::{Snow, landing};

/// How far a press on snow is drawn before a ball starts, points: a click stays a click.
const DRAWN_PT: f32 = 4.0;
/// How far under a ledge's top the pointer draws a held ball through it, points.
const PULL_PT: f32 = 40.0;
/// The snow a new ball needs, points squared, and how far either side it is scraped from.
const LEAST_AREA: f32 = 12.0;
const SCRAPE_PT: f32 = 7.0;
/// The fastest throw, points a second.
const THROW_SPEED: f32 = 3000.0;

/// What the pointer does with the snow.
#[derive(Clone, Copy, Default)]
pub(super) enum Hand {
    #[default]
    Empty,
    /// Pressed on a drift here, not yet drawn far enough for a ball.
    Reaching(Pos2),
    Holding(u64),
}

impl Hand {
    pub(super) fn held(self) -> Option<u64> {
        match self {
            Self::Holding(id) => Some(id),
            Self::Empty | Self::Reaching(_) => None,
        }
    }

    pub(super) fn is_holding(self) -> bool {
        self.held().is_some()
    }
}

impl Snow {
    /// Rolls, carries and throws what a drag has hold of.
    pub(super) fn follow_pointer(&mut self, ui: &Ui) {
        let (pointer, down, velocity) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.interact_pos(),
                pointer.primary_down(),
                pointer.velocity(),
            )
        });
        let (Some(pointer), true) = (pointer, down) else {
            self.let_go(velocity);
            return;
        };
        if let Hand::Reaching(from) = self.hand
            && from.distance(pointer) > DRAWN_PT
        {
            self.scrape(from);
        }
        if let Hand::Holding(id) = self.hand {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            self.carry(id, pointer);
        }
    }

    /// Lays out the places a drag can begin: each drift, then each ball.
    pub(super) fn watch_presses(&mut self, ui: &mut Ui) {
        let mut begun = None;
        let mut watch = |id: Id, rect: Rect, hand: Option<Hand>| {
            let response = ui.interact(rect, id, Sense::drag());
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            if response.drag_started()
                && let Some(at) = ui.input(|input| input.pointer.press_origin())
            {
                begun = Some(hand.unwrap_or(Hand::Reaching(at)));
            }
        };
        for drift in self.drifts.iter().filter(|drift| drift.shown) {
            let deepest = drift.heights.iter().copied().fold(0.0, f32::max);
            if deepest > 1.0 {
                let snow = drift.rect.with_max_y(drift.rect.top() + 2.0);
                let snow = snow.with_min_y(drift.rect.top() - deepest);
                watch(drift.id.with("snow"), snow, None);
            }
        }
        for ball in &self.balls {
            let around = Rect::from_center_size(ball.at, Vec2::splat(2.0 * ball.radius()));
            let id = Id::new(("snowball", ball.id));
            watch(id, around, Some(Hand::Holding(ball.id)));
        }
        if let Some(hand) = begun {
            self.hand = hand;
        }
    }

    /// Starts a ball of the snow around `from`, if there is enough.
    pub(super) fn scrape(&mut self, from: Pos2) {
        let Some(drift) = self.drifts.iter_mut().find(|drift| {
            let deepest = drift.heights.iter().copied().fold(0.0, f32::max);
            drift.shown
                && drift.rect.x_range().contains(from.x)
                && (from.y - drift.rect.top() + deepest).abs() <= deepest + 3.0
        }) else {
            self.hand = Hand::Empty;
            return;
        };
        let area = drift.take(from.x - SCRAPE_PT, from.x + SCRAPE_PT, 1.0);
        if area < LEAST_AREA {
            drift.add(from.x, SCRAPE_PT, area);
            self.hand = Hand::Empty;
            return;
        }
        let mut ball = Ball {
            id: self.next_ball,
            at: from,
            velocity: Vec2::ZERO,
            area,
            angle: 0.0,
            on: Some(drift.id),
            still: false,
        };
        ball.at.y = drift.rect.top() - ball.radius();
        self.next_ball += 1;
        self.hand = Hand::Holding(ball.id);
        self.balls.push(ball);
    }

    /// Brings the held ball to `pointer`, rolling it over a ledge in the way.
    pub(super) fn carry(&mut self, id: u64, pointer: Pos2) {
        let Some(ball) = self.balls.iter_mut().find(|ball| ball.id == id) else {
            self.hand = Hand::Empty;
            return;
        };
        let (from, was_x) = (ball.foot(), ball.at.x);
        let to = pointer + vec2(0.0, ball.radius());
        ball.at = pointer;
        ball.velocity = Vec2::ZERO;
        ball.still = false;
        ball.on = None;
        // Level with where it lay counts as coming down on it.
        let to = pos2(to.x, to.y.max(from.y.min(to.y + PULL_PT)));
        if let Some((index, foot)) = landing(&self.drifts, from, to, SINK) {
            let drift = &mut self.drifts[index];
            if pointer.y - drift.rect.top() < PULL_PT && pointer.y + ball.radius() >= foot.y {
                ball.at = foot - vec2(0.0, ball.radius());
                ball.on = Some(drift.id);
                gather(ball, drift, was_x);
            }
        }
    }

    /// Lets the held ball fly on as fast as the pointer went.
    pub(super) fn let_go(&mut self, velocity: Vec2) {
        if let Hand::Holding(id) = self.hand
            && let Some(ball) = self.balls.iter_mut().find(|ball| ball.id == id)
        {
            let fastest = (THROW_SPEED / velocity.length().max(1.0)).min(1.0);
            ball.velocity = velocity * fastest;
        }
        self.hand = Hand::Empty;
    }
}
