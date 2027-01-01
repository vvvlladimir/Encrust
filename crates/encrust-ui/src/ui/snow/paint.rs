use egui::epaint::Mesh;
use egui::{Painter, Pos2, Shape, Stroke, Vec2, pos2};

use super::Snow;
use super::ball::Ball;
use super::drift::Drift;
use super::flakes::{Flake, Flakes, NEAREST, PLANES};
use crate::ui::theme;

/// Snow thinner than this is not drawn, points.
const BARE_PT: f32 = 0.15;
/// The lumps on a ball: how far out, which way round, how big, all to its radius.
const LUMPS: [(f32, f32, f32); 5] = [
    (0.55, 0.3, 0.13),
    (0.7, 1.7, 0.09),
    (0.35, 2.9, 0.1),
    (0.68, 3.9, 0.12),
    (0.5, 5.2, 0.08),
];

impl Flakes {
    /// The flakes that fall behind the page.
    pub(super) fn paint_far(&self, painter: &Painter) {
        self.paint(painter, |flake| flake.plane != NEAREST);
    }

    fn paint(&self, painter: &Painter, wanted: impl Fn(&Flake) -> bool) {
        for flake in self.all.iter().filter(|flake| flake.aloft && wanted(flake)) {
            let plane = &PLANES[flake.plane];
            let colour = theme::colors().snow.gamma_multiply(plane.opacity);
            painter.circle_filled(flake.at, plane.radius, colour);
        }
    }
}

impl Snow {
    /// What lies, what was rolled, and the near flakes over both.
    pub(super) fn paint(&self, painter: &Painter) {
        for drift in self.drifts.iter().filter(|drift| drift.shown) {
            paint_drift(painter, drift);
        }
        for ball in &self.balls {
            paint_ball(painter, ball);
        }
        for clump in &self.clumps {
            painter.circle_filled(clump.at, clump.radius(), theme::colors().snow);
        }
        self.flakes.paint(painter, |flake| flake.plane == NEAREST);
    }
}

/// A band from the ledge's top up to the snow's, its edge drawn as a line to be smooth.
fn paint_drift(painter: &Painter, drift: &Drift) {
    let colors = theme::colors();
    let mut band = Mesh::default();
    let mut edge: Vec<Pos2> = Vec::new();
    let mut edges = Vec::new();
    for (column, &height) in drift.heights.iter().enumerate() {
        if height < BARE_PT {
            edges.push(std::mem::take(&mut edge));
            continue;
        }
        let (x, ground) = (drift.centre_x(column), drift.ground(column));
        let top = pos2(x, ground - height);
        let next = band.vertices.len() as u32;
        band.colored_vertex(top, colors.snow);
        band.colored_vertex(pos2(x, ground), colors.snow_shade);
        if !edge.is_empty() {
            band.add_triangle(next - 2, next - 1, next);
            band.add_triangle(next - 1, next, next + 1);
        }
        edge.push(top);
    }
    edges.push(edge);
    painter.add(Shape::mesh(band));
    for edge in edges.into_iter().filter(|edge| edge.len() > 1) {
        painter.add(Shape::line(edge, Stroke::new(1.5, colors.snow)));
    }
}

/// A ball lit from the upper left, its lumps turning as it rolls.
fn paint_ball(painter: &Painter, ball: &Ball) {
    let (colors, radius) = (theme::colors(), ball.radius());
    painter.circle_filled(ball.at, radius, colors.snow_shade);
    let lit = ball.at - Vec2::splat(radius * 0.07);
    painter.circle_filled(lit, radius * 0.9, colors.snow);
    for (out, round, size) in LUMPS {
        let at = lit + Vec2::angled(ball.angle + round) * radius * out;
        let colour = colors.snow_shade.gamma_multiply(0.6);
        painter.circle_filled(at, radius * size, colour);
    }
}
