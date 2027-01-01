use std::cell::OnceCell;

use crate::field::Field;

/// The steps an edge offset is given up in where a piece is too narrow for all of it: a tip then
/// stands within a quarter of the offset of as far in as there is room.
const OFFSET_STEPS: i32 = 4;

/// How far in from a layer's outline supports go, in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insets {
    /// What puts a whole head on the surface it holds.
    pub least: i32,
    /// What the profile's edge offset adds to it, given up where there is no room.
    pub offset: i32,
}

impl Insets {
    /// These with the offset held to `most` cells.
    pub fn capped(self, most: i32) -> Self {
        Self {
            offset: self.offset.min(most),
            ..self
        }
    }

    /// The insets tried, widest first and the least last.
    fn steps(self) -> Vec<i32> {
        let offset = self.offset.max(0);
        let mut steps: Vec<i32> = (0..=OFFSET_STEPS)
            .rev()
            .map(|step| self.least + offset * step / OFFSET_STEPS)
            .collect();
        steps.dedup();
        steps
    }
}

/// Where on one layer a head may stand, at each inset it is tried at: read off the layer's own
/// outline and only once a piece asks.
pub struct Room<'a> {
    layer: &'a Field,
    steps: Vec<(i32, OnceCell<Field>)>,
}

impl<'a> Room<'a> {
    pub fn new(layer: &'a Field, insets: Insets) -> Self {
        let steps = insets.steps().into_iter();
        Self {
            layer,
            steps: steps.map(|inset| (inset, OnceCell::new())).collect(),
        }
    }

    /// The cells of `piece` a head stands on: those the widest inset leaves, then of what is too
    /// far from them those the next leaves, and last what is narrower than a head.
    pub fn standing(&self, piece: &Field) -> Vec<Field> {
        self.standing_from(0, piece)
    }

    /// The same at the least inset alone.
    pub fn standing_at_least(&self, piece: &Field) -> Vec<Field> {
        self.standing_from(self.steps.len() - 1, piece)
    }

    /// What each inset wider than the least leaves of `piece`, widest first.
    pub fn offset_from_edges<'s>(&'s self, piece: &'s Field) -> impl Iterator<Item = Field> + 's {
        (0..self.steps.len() - 1).map(|step| self.inside(step, piece))
    }

    fn standing_from(&self, first: usize, piece: &Field) -> Vec<Field> {
        let mut left = piece.clone();
        let mut standing = Vec::new();
        for step in first..self.steps.len() {
            let inset = self.steps[step].0;
            if inset <= 0 || left.is_empty() {
                break;
            }
            let clear = self.inside(step, &left);
            left = if step + 1 == self.steps.len() {
                // Read off the whole piece: a corner's last cells have room beside them, not in them.
                left.uncarried_by(&self.inside(step, piece), self.corner_reach(step))
            } else {
                left.uncarried_by(&clear, self.corner_reach(step))
            };
            standing.push(clear);
        }
        standing.push(left);
        standing
    }

    /// How far from the room inside it a cell is no narrow place, in cells: a square corner is
    /// 1.41 insets away, and past the least inset a longer reach would leave a spike unheld.
    fn corner_reach(&self, step: usize) -> i32 {
        let inset = self.steps[step].0;
        if step + 1 == self.steps.len() {
            2 * inset
        } else {
            (3 * inset + 1) / 2
        }
    }

    /// The cells of `piece` at least the inset of `step` in from the layer's outline.
    fn inside(&self, step: usize, piece: &Field) -> Field {
        let (inset, room) = &self.steps[step];
        let room = room.get_or_init(|| self.layer.shrunk(*inset));
        piece.without(&piece.without(room))
    }
}
