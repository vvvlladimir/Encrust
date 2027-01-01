//! Snow over the start page: it falls, lies on what the page shows, and rolls into balls
//! that can be thrown. See `docs/design/snow.md`.

mod ball;
mod drift;
mod flakes;
mod hand;
mod paint;
mod rng;
#[cfg(test)]
mod tests;

use egui::{Id, Pos2, Rect, Ui, Vec2, pos2, vec2};

use super::wake::{Wake, draw_again_calmly};
use crate::ui::theme::motion;
use ball::{Ball, Clump};
use drift::Drift;
use flakes::Flakes;
use hand::Hand;
use rng::Rng;

/// The simulation's step, s.
const STEP_S: f32 = 1.0 / 120.0;
/// A slide slower than this a step is not worth a frame, points.
const SLIDING_PT: f32 = 0.05;

/// The snow on one page: what falls, what lies and what was rolled from it.
#[derive(Default)]
pub struct Snow {
    drifts: Vec<Drift>,
    balls: Vec<Ball>,
    clumps: Vec<Clump>,
    flakes: Flakes,
    hand: Hand,
    rng: Rng,
    next_ball: u64,
    wake: Wake,
    /// What a frame left over of a step, s.
    owed_s: f32,
}

impl Snow {
    /// Says where the page drew something snow lies on, each frame before `show`. What is
    /// not said stands aside with its snow until it is again.
    pub fn ledge(&mut self, id: Id, rect: Rect) {
        let Some(drift) = self.drifts.iter_mut().find(|drift| drift.id == id) else {
            self.drifts.push(Drift::new(id, rect));
            return;
        };
        let was = drift.place(rect);
        if was == rect {
            return;
        }
        let across = rect.width() / was.width().max(1.0);
        for ball in self.balls.iter_mut().filter(|ball| ball.on == Some(id)) {
            ball.at.x = rect.left() + (ball.at.x - was.left()) * across;
            ball.at.y += rect.top() - was.top();
        }
    }

    /// Draws the far flakes and watches for drags, before the page is laid over both: a
    /// watch over a tile would keep the tile's clicks to itself.
    pub fn show_behind(&mut self, ui: &mut Ui) {
        if !motion::reduced(ui.ctx()) {
            self.flakes.paint_far(ui.painter());
            self.watch_presses(ui);
        }
    }

    /// Moves the snow on to this frame and draws it over `page`, a held ball with
    /// the pointer.
    pub fn show(&mut self, ui: &mut Ui, page: Rect) {
        if motion::reduced(ui.ctx()) || !page.is_positive() {
            return;
        }
        for drift in &mut self.drifts {
            drift.shown = std::mem::take(&mut drift.said);
        }
        self.follow_pointer(ui);
        let (gone_s, awake) = self.wake.tick(ui);
        self.flakes.falling = awake;
        self.flakes.fill(page, &mut self.rng);
        if let Some(pointer) = ui.input(|input| input.pointer.latest_pos()) {
            let velocity = ui.input(|input| input.pointer.velocity());
            self.flakes.blow(pointer, velocity * gone_s);
        }
        self.advance(gone_s, page);
        self.paint(ui.painter());
        if self.is_lively() {
            ui.ctx().request_repaint();
        } else if self.flakes.any_aloft() {
            draw_again_calmly(ui);
        }
    }

    /// Runs as many steps as `gone_s` holds, keeping the rest for the next frame.
    fn advance(&mut self, gone_s: f32, page: Rect) {
        self.owed_s += gone_s;
        while self.owed_s >= STEP_S {
            self.owed_s -= STEP_S;
            self.step(page);
        }
    }

    fn step(&mut self, page: Rect) {
        self.flakes.step(page, &mut self.drifts, &mut self.rng);
        for drift in self.drifts.iter_mut().filter(|drift| drift.shown) {
            drift.settle(&mut self.clumps);
        }
        self.step_clumps(page);
        self.step_balls(page);
    }

    /// Whether anything but flakes moves, so every frame counts.
    fn is_lively(&self) -> bool {
        self.hand.is_holding()
            || !self.clumps.is_empty()
            || self.balls.iter().any(|ball| !ball.still)
            || self
                .drifts
                .iter()
                .any(|drift| drift.shown && drift.sliding > SLIDING_PT)
    }

    /// The height under which nothing is left to land on.
    fn floor(&self, page: Rect) -> f32 {
        self.drifts
            .iter()
            .filter(|drift| drift.shown)
            .map(|drift| drift.rect.bottom())
            .fold(page.bottom(), f32::max)
    }
}

/// Where a foot going from `from` to `to` comes down, with the ledge's place in `drifts`.
/// Ledges stop what falls and let through what rises, `sink` of their snow giving way.
fn landing(drifts: &[Drift], from: Pos2, to: Pos2, sink: f32) -> Option<(usize, Pos2)> {
    if to.y < from.y {
        return None;
    }
    drifts
        .iter()
        .enumerate()
        .filter(|(_, drift)| drift.shown)
        .filter_map(|(index, drift)| {
            let down = ((drift.rect.top() - from.y) / (to.y - from.y).max(1e-3)).clamp(0.0, 1.0);
            // A foot already on the snow slides the whole way; one from above stops at it.
            let level = drift.bed_at(to.x, sink).or(drift.bed_at(from.x, sink))?;
            let above = from.y < level - 1.0;
            let x = if above {
                from.x + (to.x - from.x) * down
            } else {
                to.x
            };
            let bed = drift.bed_at(x, sink)?;
            let ground = drift.bed_at(x, 1.0)?;
            (from.y <= ground + 1.0 && to.y >= bed).then_some((index, pos2(x, bed)))
        })
        .min_by(|(_, a), (_, b)| a.y.total_cmp(&b.y))
}

/// `velocity` turned back at the page's sides, and how hard it met one, points a second.
fn off_the_sides(at: &mut Pos2, velocity: &mut Vec2, radius: f32, page: Rect) -> f32 {
    let (left, right) = (page.left() + radius, page.right() - radius);
    let outwards = (at.x < left && velocity.x < 0.0) || (at.x > right && velocity.x > 0.0);
    if left < right {
        at.x = at.x.clamp(left, right);
    }
    if !outwards {
        return 0.0;
    }
    let hit = velocity.x.abs();
    *velocity = vec2(-velocity.x * 0.3, velocity.y);
    hit
}
