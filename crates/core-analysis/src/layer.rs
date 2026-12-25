use std::ops::Range;

use core_raster::{LayerRuns, PixelPitch};

use crate::cups::Holes;
use crate::pull::pull_n;

/// What one layer cures, read off the runs written for it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LayerMeasure {
    /// Cured area, square millimetres; a grey pixel counts for the share of light it gets.
    pub area_mm2: f32,
    /// How hard the layer pulls on the film, newtons: the sum of its pieces' pulls.
    pub pull_n: f32,
    /// Separate pieces the layer cures.
    pub pieces: u32,
}

/// One connected piece of a layer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub area_mm2: f32,
    /// Centre of the cured area, panel millimetres from the top-left pixel.
    pub centre_mm: [f32; 2],
    /// What the piece pulls on the film, newtons. See `docs/design/analysis.md`.
    pub pull_n: f32,
    /// Second moments of the cured area about its centre over that area, `[xx, xy, yy]`,
    /// mm²: how far it reaches each way.
    pub spread_mm2: [f32; 3],
}

impl Piece {
    /// Radius of gyration of the cured area about its centre, millimetres: how far off
    /// that centre the pull acts while the film still holds half the piece.
    pub fn gyration_mm(&self) -> f32 {
        let [xx, _, yy] = self.spread_mm2;
        (xx + yy).max(0.0).sqrt()
    }
}

/// A layer's lit pixels grouped into pieces: what the stack is read from.
#[derive(Debug, Clone, PartialEq)]
pub struct Cured {
    width: u32,
    height: u32,
    pitch: PixelPitch,
    spans: Vec<Span>,
    pieces: Vec<Piece>,
    holes: Holes,
}

/// Lit pixels of one row, `x0..x1`, whatever their greys, and the piece they belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub row: u32,
    pub x0: u32,
    pub x1: u32,
    pub piece: u32,
}

/// Lit pixels `x0..x1` of one row, taken out of a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stretch {
    pub row: u32,
    pub x0: u32,
    pub x1: u32,
}

/// Groups one layer on a panel of `pitch` into pieces, in one pass over its runs.
pub fn cure(layer: &LayerRuns, pitch: PixelPitch) -> Cured {
    let raw = spans(layer, pitch);
    let mut roots = Roots::new(raw.len());
    join(&raw, &mut roots);

    let mut piece_of = vec![u32::MAX; raw.len()];
    let mut moments: Vec<Moments> = Vec::new();
    let mut spans = Vec::with_capacity(raw.len());
    for (index, span) in raw.iter().enumerate() {
        let root = roots.root(index);
        if piece_of[root] == u32::MAX {
            piece_of[root] = moments.len() as u32;
            moments.push(Moments::default());
        }
        let piece = piece_of[root];
        moments[piece as usize].merge(&span.moments);
        spans.push(Span {
            row: span.row,
            x0: span.x0,
            x1: span.x1,
            piece,
        });
    }

    Cured {
        width: layer.width(),
        height: layer.height(),
        pitch,
        holes: Holes::of(&spans, layer.height()),
        spans,
        pieces: moments.iter().map(Moments::piece).collect(),
    }
}

/// The area and pull of one layer on a panel of `pitch`.
pub fn measure(layer: &LayerRuns, pitch: PixelPitch) -> LayerMeasure {
    cure(layer, pitch).measure()
}

impl Cured {
    pub fn measure(&self) -> LayerMeasure {
        let (area, pull) = self.pieces.iter().fold((0.0, 0.0), |(area, pull), piece| {
            (area + piece.area_mm2, pull + piece.pull_n)
        });
        LayerMeasure {
            area_mm2: area,
            pull_n: pull,
            pieces: self.pieces.len() as u32,
        }
    }

    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    pub fn pitch(&self) -> PixelPitch {
        self.pitch
    }

    /// The piece with a pixel nearest `at_mm`, panel millimetres, no further than `reach_mm`.
    pub fn piece_near(&self, at_mm: [f32; 2], reach_mm: f32) -> Option<u32> {
        let [x_mm, y_mm] = at_mm;
        let (pitch_x, pitch_y) = (self.pitch.x, self.pitch.y);
        let first_row = ((y_mm - reach_mm) / pitch_y).floor().max(0.0) as u32;
        let last_row = ((y_mm + reach_mm) / pitch_y).ceil().max(0.0) as u32;
        let first = self.spans.partition_point(|span| span.row < first_row);
        let mut nearest: Option<(f32, u32)> = None;
        for span in self.spans[first..]
            .iter()
            .take_while(|span| span.row <= last_row)
        {
            let (left, right) = (
                (span.x0 as f32 + 0.5) * pitch_x,
                (span.x1 as f32 - 0.5) * pitch_x,
            );
            let across = (left - x_mm).max(x_mm - right).max(0.0);
            let distance = across.hypot((span.row as f32 + 0.5) * pitch_y - y_mm);
            if distance <= reach_mm && nearest.is_none_or(|(best, _)| distance < best) {
                nearest = Some((distance, span.piece));
            }
        }
        nearest.map(|(_, piece)| piece)
    }

    pub(crate) fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// A layer of the same panel with nothing cured on it.
    pub(crate) fn emptied(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            pitch: self.pitch,
            spans: Vec::new(),
            pieces: Vec::new(),
            holes: Holes::default(),
        }
    }

    pub(crate) fn holes(&self) -> &Holes {
        &self.holes
    }

    /// This layer in two: the pieces `dropped` flags, and everything else. Both keep the
    /// panel they were cured on, so either can be read against another layer.
    pub(crate) fn split(self, dropped: &[bool]) -> (Self, Self) {
        let Self {
            width,
            height,
            pitch,
            spans,
            pieces,
            holes: _,
        } = self;
        let mut renumbered = vec![0u32; pieces.len()];
        let mut halves: [(Vec<Piece>, Vec<Span>); 2] =
            [(Vec::new(), Vec::new()), (Vec::new(), Vec::new())];
        for (index, piece) in pieces.iter().enumerate() {
            let (pieces, _) = &mut halves[usize::from(dropped[index])];
            renumbered[index] = pieces.len() as u32;
            pieces.push(*piece);
        }
        for span in spans {
            let (_, spans) = &mut halves[usize::from(dropped[span.piece as usize])];
            spans.push(Span {
                piece: renumbered[span.piece as usize],
                ..span
            });
        }
        let [(kept, kept_spans), (taken, taken_spans)] = halves;
        (
            Self {
                width,
                height,
                pitch,
                holes: Holes::of(&kept_spans, height),
                spans: kept_spans,
                pieces: kept,
            },
            Self {
                width,
                height,
                pitch,
                holes: Holes::of(&taken_spans, height),
                spans: taken_spans,
                pieces: taken,
            },
        )
    }

    /// The stretches of panel this layer's pixels cover, in reading order.
    pub(crate) fn stretches(&self) -> Vec<Stretch> {
        self.spans
            .iter()
            .map(|span| Stretch {
                row: span.row,
                x0: span.x0,
                x1: span.x1,
            })
            .collect()
    }

    /// The pixels of the pieces `wanted` names, lit, and everything else dark.
    pub(crate) fn runs_of(&self, wanted: &[bool]) -> LayerRuns {
        let mut builder = LayerRuns::builder(self.width, self.height);
        for span in &self.spans {
            if wanted.get(span.piece as usize) == Some(&true) {
                builder.pad_to(span.row * self.width + span.x0);
                builder.push(span.x1 - span.x0, u8::MAX);
            }
        }
        builder.finish()
    }
}

/// `layer` with `stretches`, in reading order, made dark: what a file is written with once
/// its islands are taken out.
pub fn erase(layer: &LayerRuns, stretches: &[Stretch]) -> LayerRuns {
    let width = u64::from(layer.width());
    let mut cuts = stretches
        .iter()
        .map(|cut| {
            let row = u64::from(cut.row) * width;
            (row + u64::from(cut.x0), row + u64::from(cut.x1))
        })
        .peekable();
    let mut builder = LayerRuns::builder(layer.width(), layer.height());
    let mut at = 0u64;
    for run in layer.runs() {
        let end = at + u64::from(run.length);
        let mut pos = at;
        while pos < end {
            while cuts.next_if(|&(_, cut_end)| cut_end <= pos).is_some() {}
            let (length, value) = match cuts.peek() {
                Some(&(start, stop)) if start <= pos => (stop.min(end) - pos, 0),
                Some(&(start, _)) if start < end => (start - pos, run.value),
                _ => (end - pos, run.value),
            };
            builder.push(length as u32, value);
            pos += length;
        }
        at = end;
    }
    builder.finish()
}

/// A span while the layer is being read, with what its pixels add up to.
#[derive(Debug, Clone, Copy)]
struct Raw {
    row: u32,
    x0: u32,
    x1: u32,
    moments: Moments,
}

/// The lit stretches of each row in reading order. An anti-aliased edge is a run a pixel,
/// so runs are merged here rather than joined as pieces later.
fn spans(layer: &LayerRuns, pitch: PixelPitch) -> Vec<Raw> {
    let width = layer.width();
    let mut spans: Vec<Raw> = Vec::new();
    if width == 0 {
        return spans;
    }
    // Where the next run starts, kept as row and column so a short run needs no division.
    let (mut row, mut x) = (0u32, 0u32);
    for run in layer.runs() {
        if run.value == 0 {
            (row, x) = advanced(row, x, run.length, width);
            continue;
        }
        let weight = f64::from(run.value) / 255.0;
        let mut left = run.length;
        while left > 0 {
            let x1 = x + left.min(width - x);
            match spans.last_mut() {
                Some(last) if last.row == row && last.x1 == x => last.x1 = x1,
                _ => spans.push(Raw {
                    row,
                    x0: x,
                    x1,
                    moments: Moments::default(),
                }),
            }
            if let Some(last) = spans.last_mut() {
                last.moments.add(row, x..x1, weight, pitch);
            }
            left -= x1 - x;
            (row, x) = advanced(row, x, x1 - x, width);
        }
    }
    spans
}

/// The pixel `length` past column `x` of `row`, on a panel `width` wide.
fn advanced(row: u32, x: u32, length: u32, width: u32) -> (u32, u32) {
    match x.checked_add(length) {
        Some(end) if end < width => (row, end),
        _ => {
            let end = u64::from(x) + u64::from(length);
            let width = u64::from(width);
            (row + (end / width) as u32, (end % width) as u32)
        }
    }
}

/// Unites spans overlapping the row above.
fn join(spans: &[Raw], roots: &mut Roots) {
    let mut above = 0..0;
    let mut start = 0;
    while start < spans.len() {
        let row = spans[start].row;
        let end = start + spans[start..].iter().take_while(|s| s.row == row).count();
        if !above.is_empty() && spans[above.start].row + 1 == row {
            overlapping(spans, above, start..end, roots);
        }
        above = start..end;
        start = end;
    }
}

/// Unites every span of `here` with the spans of the row above it overlaps, walking both
/// rows once.
fn overlapping(spans: &[Raw], above: Range<usize>, here: Range<usize>, roots: &mut Roots) {
    let (mut up, mut down) = (above.start, here.start);
    while up < above.end && down < here.end {
        let (a, b) = (&spans[up], &spans[down]);
        if a.x0 < b.x1 && b.x0 < a.x1 {
            roots.union(up, down);
        }
        if a.x1 <= b.x1 {
            up += 1;
        } else {
            down += 1;
        }
    }
}

/// Union-find over span indices.
struct Roots {
    parent: Vec<usize>,
}

impl Roots {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
        }
    }

    fn root(&mut self, mut index: usize) -> usize {
        while self.parent[index] != index {
            self.parent[index] = self.parent[self.parent[index]];
            index = self.parent[index];
        }
        index
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.parent[a.max(b)] = a.min(b);
    }
}

/// Area and its first and second moments about the panel's corner, mm.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Moments {
    area: f64,
    x: f64,
    y: f64,
    xx: f64,
    xy: f64,
    yy: f64,
}

impl Moments {
    /// Adds pixels `columns` of `row` as the rectangle of panel they cover, weighted by
    /// their grey.
    pub(crate) fn add(&mut self, row: u32, columns: Range<u32>, weight: f64, pitch: PixelPitch) {
        let (px, py) = (f64::from(pitch.x), f64::from(pitch.y));
        let (x0, x1) = (f64::from(columns.start) * px, f64::from(columns.end) * px);
        let (y0, y1) = (f64::from(row) * py, f64::from(row + 1) * py);
        let (across, down) = ((x1 - x0) * weight, (y1 - y0) * weight);

        self.area += across * (y1 - y0);
        self.x += down * (x1 * x1 - x0 * x0) / 2.0;
        self.xx += down * (x1.powi(3) - x0.powi(3)) / 3.0;
        self.y += across * (y1 * y1 - y0 * y0) / 2.0;
        self.yy += across * (y1.powi(3) - y0.powi(3)) / 3.0;
        self.xy += weight * (x1 * x1 - x0 * x0) * (y1 * y1 - y0 * y0) / 4.0;
    }

    pub(crate) fn area_mm2(&self) -> f64 {
        self.area
    }

    pub(crate) fn centre_mm(&self) -> [f64; 2] {
        [self.x / self.area, self.y / self.area]
    }

    pub(crate) fn merge(&mut self, other: &Self) {
        self.area += other.area;
        self.x += other.x;
        self.y += other.y;
        self.xx += other.xx;
        self.xy += other.xy;
        self.yy += other.yy;
    }

    fn piece(&self) -> Piece {
        let [xx, xy, yy] = self.central();
        let polar = (xx + yy).max(0.0);
        Piece {
            area_mm2: self.area as f32,
            centre_mm: [(self.x / self.area) as f32, (self.y / self.area) as f32],
            pull_n: pull_n(self.area, polar) as f32,
            spread_mm2: [xx, xy, yy].map(|moment| (moment / self.area) as f32),
        }
    }

    /// Second moments of the area about its own centre, `[xx, xy, yy]`, mm^4.
    pub(crate) fn central(&self) -> [f64; 3] {
        [
            self.xx - self.x * self.x / self.area,
            self.xy - self.x * self.y / self.area,
            self.yy - self.y * self.y / self.area,
        ]
    }
}

#[cfg(test)]
pub(crate) mod tests;
