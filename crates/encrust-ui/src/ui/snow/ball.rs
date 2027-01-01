use egui::{Id, Pos2, Rect, Vec2, vec2};

use super::{STEP_S, Snow, landing, off_the_sides};

/// Points a second squared.
const GRAVITY: f32 = 1800.0;
/// The speed a ball breaks at, points a second: a fall of some 220 points. Each point of
/// snow under it takes `CUSHION` more.
const BREAK_SPEED: f32 = 900.0;
const CUSHION: f32 = 20.0;
/// Slower landings than this do not bounce, and slower rolling stops, points a second.
const BOUNCE_SPEED: f32 = 150.0;
const STILL_SPEED: f32 = 4.0;
const BOUNCE: f32 = 0.2;
/// The share of its speed a rolling ball loses a second, and more a point of snow depth.
const ROLL_DRAG: f32 = 0.9;
const SNOW_DRAG: f32 = 0.15;
/// How much of the snow under a ball it sinks through.
pub(super) const SINK: f32 = 0.6;
/// The radius at which half the snow rolled over still sticks, points: the bigger a ball,
/// the slower it grows, without end.
const HALF_STICKS_PT: f32 = 24.0;
/// Balls this near to one above the other stack rather than roll apart.
const STACKS: f32 = 0.35;

/// Snow rolled into a ball.
pub(super) struct Ball {
    pub(super) id: u64,
    pub(super) at: Pos2,
    pub(super) velocity: Vec2,
    /// The snow in it, points squared.
    pub(super) area: f32,
    /// How far round it has rolled, radians.
    pub(super) angle: f32,
    /// The ledge it stands on, straight or on another ball.
    pub(super) on: Option<Id>,
    pub(super) still: bool,
}

impl Ball {
    pub(super) fn radius(&self) -> f32 {
        (self.area / std::f32::consts::PI).sqrt()
    }

    pub(super) fn foot(&self) -> Pos2 {
        self.at + vec2(0.0, self.radius())
    }

    /// Falls for one step, not yet stopped by anything.
    fn fall(&mut self) {
        self.velocity.y += GRAVITY * STEP_S;
        self.at += self.velocity * STEP_S;
        self.on = None;
    }

    /// Stands on snow `depth` deep, bouncing from a drop and slowing as it rolls.
    fn land(&mut self, foot: Pos2, depth: f32, on: Id) {
        self.at = foot - vec2(0.0, self.radius());
        self.on = Some(on);
        self.velocity.y = if self.velocity.y > BOUNCE_SPEED {
            -self.velocity.y * BOUNCE
        } else {
            0.0
        };
        self.velocity.x *= (1.0 - (ROLL_DRAG + SNOW_DRAG * depth) * STEP_S).max(0.0);
        self.still = self.velocity.length() < STILL_SPEED;
        if self.still {
            self.velocity = Vec2::ZERO;
        }
    }
}

/// Loose snow in the air.
pub(super) struct Clump {
    pub(super) at: Pos2,
    pub(super) velocity: Vec2,
    pub(super) area: f32,
}

impl Clump {
    pub(super) fn radius(&self) -> f32 {
        (self.area / std::f32::consts::PI).sqrt()
    }
}

impl Snow {
    /// Clumps fall and lie down as snow; what passes the last ledge is gone.
    pub(super) fn step_clumps(&mut self, page: Rect) {
        let floor = self.floor(page);
        let drifts = &mut self.drifts;
        self.clumps.retain_mut(|clump| {
            let from = clump.at;
            clump.velocity.y += GRAVITY * STEP_S;
            clump.at += clump.velocity * STEP_S;
            off_the_sides(&mut clump.at, &mut clump.velocity, 0.0, page);
            if let Some((index, at)) = landing(drifts, from, clump.at, 0.0) {
                drifts[index].add(at.x, (2.0 * clump.radius()).max(6.0), clump.area);
                return false;
            }
            clump.at.y < floor + clump.radius()
        });
    }

    /// Balls out of the hand fall, roll, gather and break.
    pub(super) fn step_balls(&mut self, page: Rect) {
        let held = self.hand.held();
        let mut broken = Vec::new();
        for ball in self.balls.iter_mut().filter(|ball| Some(ball.id) != held) {
            let (from, was_x) = (ball.foot(), ball.at.x);
            ball.fall();
            ball.still = false;
            let radius = ball.radius();
            let side = off_the_sides(&mut ball.at, &mut ball.velocity, radius, page);
            let speed = ball.velocity.y;
            let mut breaks = side > BREAK_SPEED;
            if let Some((index, foot)) = landing(&self.drifts, from, ball.foot(), SINK) {
                let drift = &mut self.drifts[index];
                let depth = drift.depth_at(foot.x);
                breaks |= speed > BREAK_SPEED + CUSHION * depth;
                ball.land(foot, depth, drift.id);
                gather(ball, drift, was_x);
            }
            if breaks {
                broken.push(ball.id);
            }
        }
        self.part_balls(held, &mut broken);
        broken.into_iter().for_each(|id| self.shatter(id));
        let floor = self.floor(page);
        self.balls
            .retain(|ball| Some(ball.id) == held || ball.at.y < floor + ball.radius());
    }

    /// Keeps balls out of each other and over their ledges, noting those that met too hard.
    /// Swept along x, so the cost is the pairs that overlap there.
    fn part_balls(&mut self, held: Option<u64>, broken: &mut Vec<u64>) {
        self.balls.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
        let widest = self.balls.iter().map(Ball::radius).fold(0.0, f32::max);
        let mut pairs = Vec::new();
        for (left, a) in self.balls.iter().enumerate() {
            let reach = a.at.x + a.radius() + widest;
            let near = self.balls[left + 1..].iter();
            for (step, b) in near.take_while(|ball| ball.at.x < reach).enumerate() {
                pairs.push((a.at.y.max(b.at.y), left, left + 1 + step));
            }
        }
        // From the lowest up: a ball rests only on one already at rest.
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
        let feet: Vec<Pos2> = self.balls.iter().map(Ball::foot).collect();
        for (_, left, right) in pairs {
            let (before, after) = self.balls.split_at_mut(right);
            let (a, b) = (&mut before[left], &mut after[0]);
            if meet(a, b, held) > BREAK_SPEED {
                broken.push(if a.area < b.area { a.id } else { b.id });
            }
        }
        for (ball, foot) in self.balls.iter_mut().zip(feet) {
            if let Some((_, bed)) = landing(&self.drifts, foot, ball.foot(), SINK)
                && Some(ball.id) != held
            {
                ball.at.y = bed.y - ball.radius();
            }
        }
    }

    /// Turns a ball back into loose snow, all of it.
    pub(super) fn shatter(&mut self, id: u64) {
        let Some(index) = self.balls.iter().position(|ball| ball.id == id) else {
            return;
        };
        let ball = self.balls.remove(index);
        let count = (ball.area / 40.0).clamp(6.0, 60.0) as usize;
        let speed = ball.velocity.length().max(BREAK_SPEED * 0.4);
        for _ in 0..count {
            let out = vec2(self.rng.signed(), -self.rng.unit());
            self.clumps.push(Clump {
                at: ball.at + out * ball.radius() * 0.7,
                velocity: vec2(out.x * 0.4, out.y * 0.35) * speed,
                area: ball.area / count as f32,
            });
        }
    }
}

/// Rolls `ball` on from `was_x` over `drift`, taking up what sticks of the snow under it.
pub(super) fn gather(ball: &mut Ball, drift: &mut super::Drift, was_x: f32) {
    let (rolled, radius) = (ball.at.x - was_x, ball.radius());
    if rolled.abs() < 1e-3 {
        return;
    }
    let half_w = (radius * 0.7).max(5.0);
    let sticks = HALF_STICKS_PT / (HALF_STICKS_PT + radius);
    let share = sticks * (rolled.abs() / (2.0 * half_w)).min(1.0);
    let (left, right) = (was_x.min(ball.at.x), was_x.max(ball.at.x));
    let foot = ball.foot();
    ball.area += drift.take(left - half_w, right + half_w, share);
    ball.angle += rolled / radius.max(1.0);
    ball.at.y = foot.y - ball.radius();
}

/// Moves two overlapping balls apart, the held one not at all, and answers how hard they
/// met, points a second.
fn meet(a: &mut Ball, b: &mut Ball, held: Option<u64>) -> f32 {
    let (between, reach) = (b.at - a.at, a.radius() + b.radius());
    let apart = between.length();
    if apart >= reach || apart < 1e-3 {
        return 0.0;
    }
    let normal = between / apart;
    let closing = (a.velocity - b.velocity).dot(normal).max(0.0);
    if normal.x.abs() < STACKS {
        let (upper, lower) = if between.y > 0.0 { (a, b) } else { (b, a) };
        if Some(upper.id) != held {
            stack(upper, lower, reach);
            return closing;
        }
        return 0.0;
    }
    let whole = a.area + b.area;
    let share = match held {
        Some(id) if id == a.id => 0.0,
        Some(id) if id == b.id => 1.0,
        _ => b.area / whole,
    };
    a.at -= normal * (reach - apart) * share;
    b.at += normal * (reach - apart) * (1.0 - share);
    let push = normal * closing * (1.0 + BOUNCE);
    a.velocity -= push * share;
    b.velocity += push * (1.0 - share);
    closing
}

/// Stands `upper` on `lower`, where packed snow holds it from rolling off.
fn stack(upper: &mut Ball, lower: &Ball, reach: f32) {
    let aside = upper.at.x - lower.at.x;
    upper.at.y = lower.at.y - (reach * reach - aside * aside).sqrt();
    upper.velocity.y = upper.velocity.y.min(lower.velocity.y);
    upper.velocity.x += (lower.velocity.x - upper.velocity.x) * 0.2;
    upper.on = lower.on;
    upper.still = lower.still && upper.velocity.length() < STILL_SPEED;
    if upper.still {
        upper.velocity = Vec2::ZERO;
    }
}
