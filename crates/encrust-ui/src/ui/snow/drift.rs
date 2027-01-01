use egui::{Id, Rect, pos2, vec2};

use super::ball::Clump;
use crate::ui::theme;

/// How wide a column of snow is, points; a ledge takes a whole number of them.
const COLUMN_PT: f32 = 3.0;
/// The tangent of snow's angle of repose, 38 degrees.
const REPOSE: f32 = 0.78;
/// How much of what is too steep moves a step: a half would swing it back and forth.
const SLIDE: f32 = 0.25;
/// The snow falling off an end comes down in clumps of this area, points squared.
const SPILL_AREA: f32 = 12.0;

/// The snow lying on one ledge, a height a column, points.
pub(super) struct Drift {
    pub(super) id: Id,
    pub(super) rect: Rect,
    pub(super) heights: Vec<f32>,
    /// Whether the page drew the ledge this frame, and whether it has said so since.
    pub(super) shown: bool,
    pub(super) said: bool,
    /// The most a column gave a neighbour in the last step, points.
    pub(super) sliding: f32,
    /// What slid off each end and has not come down yet, points squared.
    spilt: [f32; 2],
}

impl Drift {
    pub(super) fn new(id: Id, rect: Rect) -> Self {
        Self {
            id,
            rect,
            heights: vec![0.0; columns(rect)],
            shown: false,
            said: true,
            sliding: 0.0,
            spilt: [0.0; 2],
        }
    }

    /// Moves the ledge to `rect`, its snow stretched over the new width and none of it
    /// lost. Answers where it was.
    pub(super) fn place(&mut self, rect: Rect) -> Rect {
        self.said = true;
        let was = std::mem::replace(&mut self.rect, rect);
        let count = columns(rect);
        if count == self.heights.len() {
            return was;
        }
        let area = self.heights.iter().sum::<f32>() * was.width() / self.heights.len() as f32;
        let old = &self.heights;
        let mut heights: Vec<f32> = (0..count)
            .map(|index| old[index * old.len() / count])
            .collect();
        let now = heights.iter().sum::<f32>() * rect.width() / count as f32;
        if now > 0.0 {
            heights.iter_mut().for_each(|height| *height *= area / now);
        }
        self.heights = heights;
        was
    }

    pub(super) fn column_w(&self) -> f32 {
        self.rect.width() / self.heights.len() as f32
    }

    /// The snow on the ledge and on its way off it, points squared.
    #[cfg(test)]
    pub(super) fn area(&self) -> f32 {
        self.heights.iter().sum::<f32>() * self.column_w() + self.spilt.iter().sum::<f32>()
    }

    fn column_at(&self, x: f32) -> Option<usize> {
        let along = (x - self.rect.left()) / self.column_w();
        (along >= 0.0 && along < self.heights.len() as f32).then_some(along as usize)
    }

    pub(super) fn centre_x(&self, column: usize) -> f32 {
        self.rect.left() + (column as f32 + 0.5) * self.column_w()
    }

    /// The hard top under `column`, lower where the ledge's corner rounds away.
    pub(super) fn ground(&self, column: usize) -> f32 {
        let radius = f32::from(theme::R_PANEL.nw).min(self.rect.width() / 2.0);
        let x = self.centre_x(column);
        let inside = (x - self.rect.left()).min(self.rect.right() - x);
        let past = (radius - inside).max(0.0);
        self.rect.top() + radius - (radius * radius - past * past).sqrt()
    }

    /// How deep the snow is at `x`, nought off the ledge.
    pub(super) fn depth_at(&self, x: f32) -> f32 {
        self.column_at(x).map_or(0.0, |column| self.heights[column])
    }

    /// Where something sinking through `sink` of the snow at `x` stops.
    pub(super) fn bed_at(&self, x: f32, sink: f32) -> Option<f32> {
        let column = self.column_at(x)?;
        Some(self.ground(column) - self.heights[column] * (1.0 - sink))
    }

    /// Lays `area` of snow around `x`, thinning out to `half_w` either side.
    pub(super) fn add(&mut self, x: f32, half_w: f32, area: f32) {
        let half_w = half_w.max(self.column_w());
        let weigh = |centre: f32| (1.0 - (centre - x).abs() / half_w).max(0.0);
        let range = self.columns_within(x - half_w, x + half_w);
        let whole: f32 = range
            .clone()
            .map(|column| weigh(self.centre_x(column)))
            .sum();
        if whole <= 0.0 {
            return;
        }
        let share = area / (whole * self.column_w());
        for column in range {
            let weight = weigh(self.centre_x(column));
            self.heights[column] += weight * share;
        }
    }

    /// Takes `share` of the snow between `left` and `right`, answering its area.
    pub(super) fn take(&mut self, left: f32, right: f32, share: f32) -> f32 {
        let range = self.columns_within(left, right);
        let mut taken = 0.0;
        for height in &mut self.heights[range] {
            taken += *height * share;
            *height *= 1.0 - share;
        }
        taken * self.column_w()
    }

    fn columns_within(&self, left: f32, right: f32) -> std::ops::Range<usize> {
        let count = self.heights.len();
        let column = |x: f32| ((x - self.rect.left()) / self.column_w()).max(0.0) as usize;
        let end = if right < self.rect.left() {
            0
        } else {
            (column(right) + 1).min(count)
        };
        column(left).min(end)..end
    }

    /// Lets what is steeper than snow stands slide one step, off the ends into `clumps`.
    pub(super) fn settle(&mut self, clumps: &mut Vec<Clump>) {
        let steep = self.column_w() * REPOSE;
        self.sliding = 0.0;
        for left in 0..self.heights.len() - 1 {
            let level = |column: usize| self.heights[column] - self.ground(column);
            let fall = level(left) - level(left + 1);
            let (from, to) = if fall > 0.0 {
                (left, left + 1)
            } else {
                (left + 1, left)
            };
            let slid = ((fall.abs() - steep) * SLIDE).clamp(0.0, self.heights[from]);
            self.heights[from] -= slid;
            self.heights[to] += slid;
            self.sliding = self.sliding.max(slid);
        }
        for (end, column) in [0, self.heights.len() - 1].into_iter().enumerate() {
            let slid = ((self.heights[column] - steep) * SLIDE).max(0.0);
            self.heights[column] -= slid;
            self.spilt[end] += slid * self.column_w();
            self.sliding = self.sliding.max(slid);
            if self.spilt[end] >= SPILL_AREA {
                let area = std::mem::take(&mut self.spilt[end]);
                clumps.push(self.spill(end, area));
            }
        }
    }

    /// A clump of `area` coming off the left end or the right one.
    fn spill(&self, end: usize, area: f32) -> Clump {
        let (x, way) = if end == 0 {
            (self.rect.left() - 2.0, -1.0)
        } else {
            (self.rect.right() + 2.0, 1.0)
        };
        Clump {
            at: pos2(x, self.rect.top()),
            velocity: vec2(way * 14.0, 0.0),
            area,
        }
    }
}

fn columns(rect: Rect) -> usize {
    ((rect.width() / COLUMN_PT).round() as usize).max(1)
}
