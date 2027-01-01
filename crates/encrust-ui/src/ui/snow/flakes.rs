use egui::{Pos2, Rect, Vec2, pos2};

use super::drift::Drift;
use super::rng::Rng;
use super::{STEP_S, landing};

/// Flakes on a page this wide, points; a wider one has more.
const FLAKES: f32 = 200.0;
const FLAKES_PER_W: f32 = 1280.0;
/// The snow a flake brings, points squared: more than it shows, so a drift takes a minute.
const FLAKE_AREA: f32 = 34.0;
/// How far either side of a flake its snow lies, points: narrower makes heaps, not a cover.
const FLAKE_SPREAD: f32 = 28.0;
/// The depth falling snow stops adding to, points: the gap over a tile.
const FULL_DEPTH: f32 = 14.0;
/// How near the pointer has to pass to carry a flake along, points.
const BREATH_PT: f32 = 70.0;

/// How near a flake falls: only the nearest lie down.
pub(super) struct Plane {
    pub(super) radius: f32,
    pub(super) opacity: f32,
    fall: f32,
    sway: f32,
}

pub(super) const PLANES: [Plane; 3] = [
    Plane {
        radius: 1.0,
        opacity: 0.35,
        fall: 24.0,
        sway: 6.0,
    },
    Plane {
        radius: 1.5,
        opacity: 0.55,
        fall: 38.0,
        sway: 10.0,
    },
    Plane {
        radius: 2.2,
        opacity: 0.9,
        fall: 58.0,
        sway: 16.0,
    },
];
pub(super) const NEAREST: usize = PLANES.len() - 1;

#[derive(Clone)]
pub(super) struct Flake {
    pub(super) at: Pos2,
    pub(super) plane: usize,
    pub(super) aloft: bool,
    /// Where it is in its sway, radians.
    phase: f32,
    /// How many ledges it falls in front of before it lies down on one, so that the lower
    /// rows of a page have snow too.
    passes: u8,
}

/// Every flake of the page, in the air or waiting for its turn.
#[derive(Default)]
pub(super) struct Flakes {
    pub(super) all: Vec<Flake>,
    /// Whether new ones come, or the last are falling out.
    pub(super) falling: bool,
}

impl Flakes {
    /// Sends up as many flakes as `page` holds, while it snows.
    pub(super) fn fill(&mut self, page: Rect, rng: &mut Rng) {
        let count = (FLAKES * page.width() / FLAKES_PER_W).ceil() as usize;
        self.all.truncate(count);
        while self.all.len() < count {
            self.all.push(Flake {
                at: Pos2::ZERO,
                plane: self.all.len() % PLANES.len(),
                aloft: false,
                phase: 0.0,
                passes: 0,
            });
        }
        if self.falling {
            for flake in self.all.iter_mut().filter(|flake| !flake.aloft) {
                flake.rise(page, page.height(), rng);
            }
        }
    }

    /// Carries the flakes near `pointer` some of the way it `moved`.
    pub(super) fn blow(&mut self, pointer: Pos2, moved: Vec2) {
        for flake in self.all.iter_mut().filter(|flake| flake.aloft) {
            let near = 1.0 - flake.at.distance(pointer) / BREATH_PT;
            flake.at += moved * near.max(0.0) * 0.5;
        }
    }

    pub(super) fn any_aloft(&self) -> bool {
        self.all.iter().any(|flake| flake.aloft)
    }

    pub(super) fn step(&mut self, page: Rect, drifts: &mut [Drift], rng: &mut Rng) {
        for flake in self.all.iter_mut().filter(|flake| flake.aloft) {
            let from = flake.at;
            flake.fall();
            let landed = flake.plane == NEAREST && flake.lie_down(from, drifts);
            if landed || flake.at.y > page.bottom() {
                flake.aloft = false;
                if self.falling {
                    flake.rise(page, 30.0, rng);
                }
            }
        }
    }
}

impl Flake {
    /// Puts the flake somewhere in the `height` over the page, to fall into it.
    fn rise(&mut self, page: Rect, height: f32, rng: &mut Rng) {
        self.at = pos2(
            page.left() + rng.unit() * page.width(),
            page.top() - 4.0 - rng.unit() * height,
        );
        self.phase = rng.unit() * std::f32::consts::TAU;
        self.passes = match rng.unit() {
            share if share < 0.4 => 0,
            share if share < 0.75 => 1,
            share if share < 0.92 => 2,
            _ => 3,
        };
        self.aloft = true;
    }

    fn fall(&mut self) {
        let plane = &PLANES[self.plane];
        self.phase += 1.3 * STEP_S;
        self.at.y += plane.fall * STEP_S;
        self.at.x += self.phase.cos() * plane.sway * STEP_S;
    }

    /// Adds the flake to the drift it came down on, unless it falls in front of that one.
    fn lie_down(&mut self, from: Pos2, drifts: &mut [Drift]) -> bool {
        if self.passes > 0 {
            // Counted once, at the hard top: a drift is many steps deep.
            let crossed = drifts.iter().any(|drift| {
                let top = drift.rect.top();
                drift.shown
                    && drift.rect.x_range().contains(self.at.x)
                    && (from.y..self.at.y).contains(&top)
            });
            self.passes -= u8::from(crossed);
            return false;
        }
        let Some((index, at)) = landing(drifts, from, self.at, 0.0) else {
            return false;
        };
        let drift = &mut drifts[index];
        let room = (1.0 - drift.depth_at(at.x) / FULL_DEPTH).max(0.0);
        drift.add(at.x, FLAKE_SPREAD, FLAKE_AREA * room);
        true
    }
}
