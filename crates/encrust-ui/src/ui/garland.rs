//! A string of lights under the top bar, over the start page. See `docs/design/snow.md`.

use std::f32::consts::{PI, TAU};

use egui::epaint::Mesh;
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Ui, Vec2, lerp, pos2, vec2};

use super::wake::{Wake, draw_again_calmly};
use crate::ui::theme::{self, motion};

/// About how far apart the wire is pinned up, and the bulbs between two pins, points.
const SPAN_PT: f32 = 168.0;
const BULBS: usize = 6;
/// How low each span hangs in turn, points: even ones look printed.
const SAGS: [f32; 4] = [17.0, 13.0, 19.0, 15.0];
/// A bulb's glass, its cap over it, and how far its light reaches, points.
const GLASS_H: f32 = 11.0;
const GLASS_R: f32 = 3.7;
const CAP: Vec2 = vec2(3.6, 3.0);
const HALO_R: f32 = 19.0;
/// How stiffly a bulb swings back and how soon it stops, a second.
const STIFFNESS: f32 = 90.0;
const DAMPING: f32 = 2.2;
/// How near the pointer has to pass to set a bulb swinging, points.
const BRUSH_PT: f32 = 20.0;
/// How far the air alone sways a bulb, radians.
const BREEZE: f32 = 0.05;
/// A swing faster than this has every frame, radians a second.
const LIVELY: f32 = 0.4;

/// The lights along one page's top.
#[derive(Default)]
pub struct Garland {
    bulbs: Vec<Bulb>,
    wake: Wake,
    /// How long it has shone, s: it stands still while the window sleeps.
    shone_s: f32,
}

/// How far a bulb hangs aside, radians, and how fast that changes.
#[derive(Clone, Copy, Default)]
struct Bulb {
    angle: f32,
    speed: f32,
}

impl Garland {
    /// Moves the lights on to this frame and draws them along the top of `page`; under
    /// *Reduce motion* they shine evenly and hang still.
    pub fn show(&mut self, ui: &Ui, page: Rect) {
        if !page.is_positive() {
            return;
        }
        let spans = spans(page.width());
        self.bulbs.resize(spans * BULBS, Bulb::default());
        let still = motion::reduced(ui.ctx());
        if still {
            self.bulbs.fill(Bulb::default());
        } else {
            self.sway(ui, page);
        }
        for span in 0..spans {
            paint_wire(ui.painter(), page, span);
        }
        for (index, bulb) in self.bulbs.iter().enumerate() {
            let light = if still { 1.0 } else { self.light(index) };
            let colour = theme::colors().lights[index % theme::colors().lights.len()];
            paint_bulb(
                ui.painter(),
                hangs_at(page, index),
                bulb.angle,
                colour,
                light,
            );
        }
    }

    /// Swings each bulb on, brushed by the pointer, and asks for the frames that takes.
    fn sway(&mut self, ui: &Ui, page: Rect) {
        let (gone_s, awake) = self.wake.tick(ui);
        let (pointer, velocity) =
            ui.input(|input| (input.pointer.latest_pos(), input.pointer.velocity()));
        if awake {
            self.shone_s += gone_s;
        }
        for (index, bulb) in self.bulbs.iter_mut().enumerate() {
            let middle = hangs_at(page, index) + vec2(0.0, GLASS_H / 2.0);
            let near = pointer.map_or(0.0, |at| 1.0 - at.distance(middle) / BRUSH_PT);
            let turn = self.shone_s / motion::BREEZE_S * TAU + index as f32 * 0.7;
            let breeze = BREEZE * turn.sin();
            bulb.swing(breeze, near.max(0.0) * velocity.x * 0.2, gone_s);
        }
        if self.bulbs.iter().any(Bulb::is_lively) {
            ui.ctx().request_repaint();
        } else if awake {
            draw_again_calmly(ui);
        }
    }

    /// How bright light `index` is, 0.3 to 1: neighbours take turns.
    fn light(&self, index: usize) -> f32 {
        let turn = self.shone_s / motion::TWINKLE_S + index as f32 * 0.38;
        0.65 + 0.35 * (turn * TAU).sin()
    }
}

impl Bulb {
    /// Whether it swings, or hangs further aside than the breeze holds it.
    fn is_lively(&self) -> bool {
        self.speed.abs() > LIVELY || self.angle.abs() > 2.0 * BREEZE
    }

    /// A damped pendulum pulled to `rest`, pushed by `push` radians a second squared.
    fn swing(&mut self, rest: f32, push: f32, gone_s: f32) {
        self.speed += ((rest - self.angle) * STIFFNESS + push) * gone_s;
        self.speed *= (-DAMPING * gone_s).exp();
        self.angle = (self.angle + self.speed * gone_s).clamp(-1.2, 1.2);
    }
}

fn spans(width: f32) -> usize {
    ((width / SPAN_PT).round() as usize).max(1)
}

/// The wire at `along` its `span`, 0 to 1: a parabola, which so shallow a catenary is.
fn wire_at(page: Rect, span: usize, along: f32) -> Pos2 {
    let width = page.width() / spans(page.width()) as f32;
    let sag = SAGS[span % SAGS.len()];
    pos2(
        page.left() + (span as f32 + along) * width,
        page.top() + 4.0 * sag * along * (1.0 - along),
    )
}

/// Where bulb `index` hangs from the wire.
fn hangs_at(page: Rect, index: usize) -> Pos2 {
    let along = ((index % BULBS) as f32 + 0.5) / BULBS as f32;
    wire_at(page, index / BULBS, along)
}

fn paint_wire(painter: &Painter, page: Rect, span: usize) {
    const PIECES: usize = 24;
    let points = (0..=PIECES)
        .map(|piece| wire_at(page, span, piece as f32 / PIECES as f32))
        .collect();
    let stroke = Stroke::new(1.3, theme::colors().light_wire);
    painter.add(Shape::line(points, stroke));
}

/// A bulb hanging from `top`, turned aside by `angle`, its light over the page round it.
fn paint_bulb(painter: &Painter, top: Pos2, angle: f32, colour: Color32, light: f32) {
    let (down, across) = (
        vec2(angle.sin(), angle.cos()),
        vec2(angle.cos(), -angle.sin()),
    );
    let at = |x: f32, y: f32| top + across * x + down * y;
    halo(painter, at(0.0, CAP.y + GLASS_H * 0.55), colour, light);
    let glass = (0..18)
        .map(|step| {
            let round = step as f32 / 18.0 * TAU;
            let along = (1.0 - round.cos()) / 2.0;
            // Fuller above its middle, drawn in towards the tip.
            let half_w = GLASS_R * (PI * along.powf(0.8)).sin().max(0.0).powf(0.8);
            at(half_w * round.sin().signum(), CAP.y + GLASS_H * along)
        })
        .collect();
    let unlit = colour.lerp_to_gamma(theme::colors().sunken, 0.55);
    let glass_colour = unlit.lerp_to_gamma(colour, light);
    painter.add(Shape::convex_polygon(glass, glass_colour, Stroke::NONE));
    let glint = theme::colors().knob.gamma_multiply(lerp(0.25..=0.8, light));
    painter.circle_filled(at(-1.1, CAP.y + GLASS_H * 0.38), 1.1, glint);
    let half = CAP.x / 2.0;
    let cap = vec![
        at(-half, 0.0),
        at(half, 0.0),
        at(half, CAP.y + 0.8),
        at(-half, CAP.y + 0.8),
    ];
    let wire = theme::colors().light_wire;
    painter.add(Shape::convex_polygon(cap, wire, Stroke::NONE));
}

/// The glow round a light, strongest at it and gone at `HALO_R`.
fn halo(painter: &Painter, at: Pos2, colour: Color32, light: f32) {
    const RIM: u32 = 28;
    // Rings fall off as the square of what is left, where one fan would show its cone.
    const RINGS: [(f32, f32); 4] = [(0.0, 1.0), (0.3, 0.49), (0.6, 0.16), (1.0, 0.0)];
    let mut glow = Mesh::default();
    for (out, strength) in RINGS {
        let shade = colour.gamma_multiply(0.42 * light * strength);
        for step in 0..RIM {
            let round = step as f32 / RIM as f32 * TAU;
            glow.colored_vertex(at + Vec2::angled(round) * HALO_R * out, shade);
        }
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for step in 0..RIM {
            let (a, b) = (ring * RIM + step, ring * RIM + (step + 1) % RIM);
            glow.add_triangle(a, b, a + RIM);
            glow.add_triangle(b, a + RIM, b + RIM);
        }
    }
    painter.add(Shape::mesh(glow));
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: Rect = Rect::from_min_max(pos2(0.0, 50.0), pos2(1280.0, 800.0));

    #[test]
    fn the_wire_is_pinned_at_the_pages_edges_and_hangs_lowest_midway() {
        assert_eq!(wire_at(PAGE, 0, 0.0), PAGE.left_top());
        let last = spans(PAGE.width()) - 1;
        assert!(wire_at(PAGE, last, 1.0).distance(PAGE.right_top()) < 1e-2);
        let lowest = wire_at(PAGE, 0, 0.5).y;
        assert!(
            (lowest - 67.0).abs() < 1e-3,
            "17 under the bar, not {lowest}"
        );
    }

    #[test]
    fn the_lights_clear_the_pages_title() {
        let most = SAGS.into_iter().fold(0.0, f32::max) + CAP.y + GLASS_H;
        assert!(most < theme::layout::start::PAD_TOP, "{most} hangs over it");
    }

    #[test]
    fn a_brushed_bulb_swings_and_comes_to_rest() {
        let mut bulb = Bulb::default();
        bulb.swing(0.0, 200.0, 1.0 / 60.0);
        let mut widest = 0.0_f32;
        for _ in 0..600 {
            bulb.swing(0.0, 0.0, 1.0 / 60.0);
            widest = widest.max(bulb.angle.abs());
        }
        assert!(widest > 0.1, "it swung {widest}");
        assert!(bulb.angle.abs() < 1e-3 && bulb.speed.abs() < 1e-2);
    }

    #[test]
    fn a_bulb_at_the_end_of_its_swing_still_has_frames() {
        let aside = Bulb {
            angle: 0.8,
            speed: 0.0,
        };
        assert!(aside.is_lively(), "or a sleeping window leaves it aslant");
        assert!(!Bulb::default().is_lively());
    }

    #[test]
    fn a_late_frame_does_not_set_the_bulbs_wild() {
        let mut bulb = Bulb {
            angle: 0.5,
            speed: 0.0,
        };
        for _ in 0..100 {
            bulb.swing(0.0, 0.0, 0.1);
        }
        assert!(
            bulb.angle.abs() < 0.05,
            "at {} after ten seconds",
            bulb.angle
        );
    }

    #[test]
    fn no_light_goes_out_or_flashes() {
        let mut garland = Garland::default();
        let mut turns = 0;
        let mut rising = true;
        let mut was = garland.light(0);
        for _ in 0..1000 {
            garland.shone_s += 0.01;
            let light = garland.light(0);
            assert!((0.29..=1.01).contains(&light), "{light}");
            turns += usize::from((light > was) != rising);
            rising = light > was;
            was = light;
        }
        // Ten seconds hold 10 / 4.4 rounds, each turning twice.
        assert!(turns <= 6, "{turns} turns in ten seconds");
    }
}
