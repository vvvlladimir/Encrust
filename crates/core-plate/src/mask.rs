use core_geometry::{Mesh, Scalar, Transform, Vec2};

/// Cells of a mask, one bit each, packed into 64-bit words a row at a time. Words make testing a
/// part against the plate an `and` of a few words a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    words: Vec<u64>,
    width: usize,
    height: usize,
    /// Words in one row.
    stride: usize,
}

const BITS: usize = 64;

/// The most cells a footprint is across: 10 m at 1 mm, far past any plate. A model wider than
/// that is taken to cover them all, since its own shadow would be gigabytes no plate can hold.
const MOST_ACROSS: usize = 10_000;

impl Mask {
    pub fn empty(width: usize, height: usize) -> Self {
        let stride = width.div_ceil(BITS);
        Self {
            words: vec![0; stride * height],
            width,
            height,
            stride,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Every cell of a mask as wide and as high as asked, set.
    fn full(width: usize, height: usize) -> Self {
        let mut mask = Self::empty(width, height);
        let last = u64::MAX >> ((BITS - width % BITS) % BITS);
        for row in mask.words.chunks_mut(mask.stride.max(1)) {
            row.fill(u64::MAX);
            if let Some(word) = row.last_mut() {
                *word = last;
            }
        }
        mask
    }

    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|word| *word == 0)
    }

    pub fn count(&self) -> usize {
        self.words
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum()
    }

    /// The cells set in this mask or in `other`, a mask of the same size.
    pub fn count_with(&self, other: &Mask) -> usize {
        (self.words.iter().zip(&other.words))
            .map(|(a, b)| (a | b).count_ones() as usize)
            .sum()
    }

    pub fn set(&mut self, x: usize, y: usize) {
        if x >= self.width || y >= self.height {
            return;
        }
        self.words[y * self.stride + x / BITS] |= 1 << (x % BITS);
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.words[y * self.stride + x / BITS] & (1 << (x % BITS)) != 0
    }

    /// Whether this mask, laid down with its corner at `(at_x, at_y)`, touches anything
    /// already set in `other`.
    pub fn hits(&self, other: &Mask, at_x: usize, at_y: usize) -> bool {
        if at_x + self.width > other.width || at_y + self.height > other.height {
            return true;
        }
        let (word_shift, bit_shift) = (at_x / BITS, at_x % BITS);
        (0..self.height).any(|y| {
            let target = &other.words[(at_y + y) * other.stride..][..other.stride];
            let source = &self.words[y * self.stride..][..self.stride];
            source.iter().enumerate().any(|(word, &bits)| {
                if bits == 0 {
                    return false;
                }
                let [low, high] = shifted_word(bits, bit_shift);
                let meets = |at: usize, bits: u64| target.get(at).map_or(0, |t| t & bits);
                meets(word + word_shift, low) | meets(word + word_shift + 1, high) != 0
            })
        })
    }

    /// Ors this mask into `other` with its corner at `(at_x, at_y)`.
    pub fn paint(&self, other: &mut Mask, at_x: usize, at_y: usize) {
        let mut row = Vec::with_capacity(other.stride);
        for y in 0..self.height {
            if at_y + y >= other.height {
                break;
            }
            self.shifted_row(y, at_x, other.stride, &mut row);
            let target = &mut other.words[(at_y + y) * other.stride..][..other.stride];
            or_into(target, &row);
        }
    }

    /// The mask grown by `cells` in every direction, which is how a clearance is kept. The result
    /// is `cells` bigger on each side; its corner sits `cells` before the original's.
    pub fn grown(&self, cells: usize) -> Mask {
        if cells == 0 {
            return self.clone();
        }
        let mut grown = Mask::empty(self.width + 2 * cells, self.height + 2 * cells);
        let (mut across, mut shifted) = (vec![0; grown.stride], Vec::new());
        for y in 0..self.height {
            across.fill(0);
            for by in 0..=2 * cells {
                self.shifted_row(y, by, grown.stride, &mut shifted);
                or_into(&mut across, &shifted);
            }
            for row in grown.words[y * grown.stride..]
                .chunks_mut(grown.stride)
                .take(2 * cells + 1)
            {
                or_into(row, &across);
            }
        }
        grown
    }

    /// The mask less its first `x` columns and first `y` rows.
    pub fn without_corner(self, (x, y): (usize, usize)) -> Mask {
        if (x, y) == (0, 0) {
            return self;
        }
        let mut left = Mask::empty(self.width.saturating_sub(x), self.height.saturating_sub(y));
        let (word_shift, bit_shift) = (x / BITS, x % BITS);
        let rows = self.words.chunks(self.stride.max(1)).skip(y);
        for (row, kept) in rows.zip(left.words.chunks_mut(left.stride.max(1))) {
            for (at, word) in kept.iter_mut().enumerate() {
                let bits = |at: usize| row.get(at + word_shift).copied().unwrap_or(0);
                *word = bits(at) >> bit_shift;
                if bit_shift > 0 {
                    *word |= bits(at + 1) << (BITS - bit_shift);
                }
            }
        }
        left
    }

    /// The mask turned a quarter counter-clockwise about its middle: cell `(x, y)` lands on
    /// `(height - 1 - y, x)`.
    pub fn quarter_turned(&self) -> Mask {
        let mut turned = Mask::empty(self.height, self.width);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x, y) {
                    turned.set(self.height - 1 - y, x);
                }
            }
        }
        turned
    }

    /// One row of this mask shifted right by `at_x` bits, written into `out` as `stride`
    /// words. A row crosses word boundaries, so the shift carries between words.
    fn shifted_row(&self, y: usize, at_x: usize, stride: usize, out: &mut Vec<u64>) {
        out.clear();
        out.resize(stride, 0);

        let word_shift = at_x / BITS;
        let bit_shift = at_x % BITS;
        for word in 0..self.stride {
            let source = self.words[y * self.stride + word];
            if source == 0 {
                continue;
            }
            let [low, high] = shifted_word(source, bit_shift);
            for (at, bits) in [(word + word_shift, low), (word + word_shift + 1, high)] {
                if let Some(slot) = out.get_mut(at) {
                    *slot |= bits;
                }
            }
        }
    }
}

fn or_into(words: &mut [u64], more: &[u64]) {
    for (word, bits) in words.iter_mut().zip(more) {
        *word |= bits;
    }
}

/// `bits` shifted up by `bit_shift` < 64: what stays in its word, and what carries into the next.
#[inline]
fn shifted_word(bits: u64, bit_shift: usize) -> [u64; 2] {
    // Shifting a u64 by 64 is undefined, and a zero shift carries nothing.
    let carried = if bit_shift > 0 {
        bits >> (BITS - bit_shift)
    } else {
        0
    };
    [bits << bit_shift, carried]
}

/// The shadow a model casts on the plate, in cells of `cell_mm`, with the corner the
/// cells start at: the model and its supports apart, since supports may overlap supports.
#[derive(Debug, Clone, PartialEq)]
pub struct Footprint {
    /// What the model itself covers.
    pub mask: Mask,
    /// What its supports and raft cover, on the same cells; `None` without any.
    pub supports: Option<Mask>,
    /// Where cell (0, 0) starts, in plate millimetres.
    pub corner_mm: Vec2,
    pub cell_mm: Scalar,
}

impl Footprint {
    /// Rasterises where a placed model stands on the plate. Edges are walked too, so a sliver
    /// thinner than a cell still marks its cells: the mask must cover.
    pub fn of(mesh: &Mesh, transform: Transform, cell_mm: Scalar) -> Option<Self> {
        Self::standing((mesh, transform), &[], cell_mm)
    }

    /// Rasterises where a placed model stands with its supports and raft, which are carried
    /// with it but kept on a mask of their own.
    pub fn standing(
        model: (&Mesh, Transform),
        supports: &[(&Mesh, Transform)],
        cell_mm: Scalar,
    ) -> Option<Self> {
        if cell_mm <= 0.0 || model.0.faces.is_empty() {
            return None;
        }
        let placed_model = placed(model);
        let placed_supports: Vec<Vec<Vec2>> = supports.iter().map(|part| placed(*part)).collect();
        let (mins, maxs) = std::iter::once(&placed_model)
            .chain(&placed_supports)
            .flatten()
            .fold(
                (
                    Vec2::splat(Scalar::INFINITY),
                    Vec2::splat(Scalar::NEG_INFINITY),
                ),
                |(lo, hi), point| (lo.min(*point), hi.max(*point)),
            );
        let cells = ((maxs - mins) / cell_mm).ceil();
        let (width, height) = ((cells.x as usize).max(1), (cells.y as usize).max(1));
        if width.max(height) > MOST_ACROSS {
            return Some(Self {
                mask: Mask::full(width.min(MOST_ACROSS), height.min(MOST_ACROSS)),
                supports: None,
                corner_mm: mins,
                cell_mm,
            });
        }
        let empty = Mask::empty(width, height);
        let mut mask = empty.clone();
        rasterise(&mut mask, model.0, &placed_model, mins, cell_mm);
        let supports = (supports.iter().any(|(mesh, _)| !mesh.faces.is_empty())).then(|| {
            let mut covered = empty;
            for ((mesh, _), placed) in supports.iter().zip(&placed_supports) {
                rasterise(&mut covered, mesh, placed, mins, cell_mm);
            }
            covered
        });
        Some(Self {
            mask,
            supports,
            corner_mm: mins,
            cell_mm,
        })
    }

    /// The footprint turned a quarter counter-clockwise about the middle of its cells, as the
    /// model is when turned so about the vertical through [`Self::middle_mm`].
    #[must_use]
    pub fn quarter_turned(&self) -> Self {
        let mut turned = Self {
            mask: self.mask.quarter_turned(),
            supports: self.supports.as_ref().map(Mask::quarter_turned),
            corner_mm: Vec2::ZERO,
            cell_mm: self.cell_mm,
        };
        turned.corner_mm = self.middle_mm() - turned.size_mm() / 2.0;
        turned
    }

    /// How far the cells reach across and deep, millimetres.
    pub fn size_mm(&self) -> Vec2 {
        Vec2::new(self.mask.width() as Scalar, self.mask.height() as Scalar) * self.cell_mm
    }

    /// The middle of the cells, plate millimetres.
    pub fn middle_mm(&self) -> Vec2 {
        self.corner_mm + self.size_mm() / 2.0
    }

    /// Whether this covers the same cells as `other` from its corner, wherever each stands.
    pub(crate) fn covers_as(&self, other: &Self) -> bool {
        self.mask == other.mask && self.supports == other.supports
    }

    /// The cells the model or its supports cover.
    pub fn area_cells(&self) -> usize {
        match &self.supports {
            Some(supports) => self.mask.count_with(supports),
            None => self.mask.count(),
        }
    }
}

/// Every vertex of `mesh` where `transform` places it, seen from above.
fn placed((mesh, transform): (&Mesh, Transform)) -> Vec<Vec2> {
    let matrix = transform.to_matrix();
    (mesh.vertices.iter())
        .map(|vertex| matrix.transform_point3(*vertex).truncate())
        .collect()
}

/// Marks what `mesh`, its vertices at `placed`, covers on cells starting at `mins`.
fn rasterise(mask: &mut Mask, mesh: &Mesh, placed: &[Vec2], mins: Vec2, cell_mm: Scalar) {
    for face in &mesh.faces {
        let corners = [
            placed[face[0] as usize] - mins,
            placed[face[1] as usize] - mins,
            placed[face[2] as usize] - mins,
        ];
        fill(mask, corners, cell_mm);
    }
}

/// Marks every cell a triangle covers, and every cell its edges cross.
fn fill(mask: &mut Mask, corners: [Vec2; 3], cell_mm: Scalar) {
    let lo = corners[0].min(corners[1]).min(corners[2]) / cell_mm;
    let hi = corners[0].max(corners[1]).max(corners[2]) / cell_mm;

    for y in lo.y.floor().max(0.0) as usize..=(hi.y.floor().max(0.0) as usize) {
        for x in lo.x.floor().max(0.0) as usize..=(hi.x.floor().max(0.0) as usize) {
            let centre = Vec2::new((x as Scalar + 0.5) * cell_mm, (y as Scalar + 0.5) * cell_mm);
            if inside(corners, centre) {
                mask.set(x, y);
            }
        }
    }

    for edge in 0..3 {
        walk(mask, corners[edge], corners[(edge + 1) % 3], cell_mm);
    }
}

fn inside(corners: [Vec2; 3], point: Vec2) -> bool {
    let side = |a: Vec2, b: Vec2| (b - a).perp_dot(point - a);
    let (first, second, third) = (
        side(corners[0], corners[1]),
        side(corners[1], corners[2]),
        side(corners[2], corners[0]),
    );
    (first >= 0.0 && second >= 0.0 && third >= 0.0)
        || (first <= 0.0 && second <= 0.0 && third <= 0.0)
}

/// Marks the cells a segment passes through, sampling it every half cell.
fn walk(mask: &mut Mask, from: Vec2, to: Vec2, cell_mm: Scalar) {
    let steps = ((to - from).length() / (cell_mm / 2.0)).ceil().max(1.0) as usize;
    for step in 0..=steps {
        let point = from.lerp(to, step as Scalar / steps as Scalar) / cell_mm;
        if point.x >= 0.0 && point.y >= 0.0 {
            mask.set(point.x.floor() as usize, point.y.floor() as usize);
        }
    }
}

#[cfg(test)]
mod tests;
