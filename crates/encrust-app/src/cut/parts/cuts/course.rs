//! A cut's line as the runs between the points it is moved by, each walked over the model on
//! its own: a point moved walks the two runs beside it again, and the rest stay as they ran.

use core_geometry::{Vec3, segment_segment_squared};

use crate::cut::steps;

/// A line through points, closed or open, and the way it runs from each to the next.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Course {
    points: Vec<Vec3>,
    /// From each point to the next; one fewer than the points on an open line.
    runs: Vec<Run>,
    closed: bool,
    /// Every run in turn, the last point after them on an open line.
    line: Vec<Vec3>,
}

/// The way from one point of a line to the next, that point first and the next left out.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    /// What it passes through: the border it was found along, or its point alone.
    through: Vec<Vec3>,
    /// Over the model's surface; none until walked, `through` meanwhile.
    walked: Option<Vec<Vec3>>,
}

impl Run {
    fn from(point: Vec3) -> Self {
        Self {
            through: vec![point],
            walked: None,
        }
    }

    fn shown(&self) -> &[Vec3] {
        self.walked.as_deref().unwrap_or(&self.through)
    }
}

impl Course {
    /// Through `points`, not yet walked.
    pub fn new(points: Vec<Vec3>, closed: bool) -> Self {
        let runs = (points.iter().take(run_count(points.len(), closed)))
            .map(|point| Run::from(*point))
            .collect();
        Self::of(points, runs, closed)
    }

    /// Along `line`, moved by its points at `handles`, by index, rising; by every point of it
    /// where they are not such.
    pub fn along(line: &[Vec3], handles: &[usize], closed: bool) -> Self {
        let rising = handles.windows(2).all(|pair| pair[0] < pair[1]);
        if !rising || handles.last().is_none_or(|last| *last >= line.len()) {
            return Self::new(line.to_vec(), closed);
        }
        let points: Vec<Vec3> = handles.iter().map(|at| line[*at]).collect();
        let runs = (0..run_count(points.len(), closed))
            .map(|run| {
                let from = handles[run];
                let through = match handles.get(run + 1) {
                    Some(&to) => line[from..to].to_vec(),
                    None => (line[from..].iter())
                        .chain(&line[..handles[0]])
                        .copied()
                        .collect(),
                };
                Run {
                    through,
                    walked: None,
                }
            })
            .collect();
        Self::of(points, runs, closed)
    }

    fn of(points: Vec<Vec3>, runs: Vec<Run>, closed: bool) -> Self {
        let mut course = Self {
            points,
            runs,
            closed,
            line: Vec::new(),
        };
        course.join();
        course
    }

    fn join(&mut self) {
        let mut line: Vec<Vec3> = self.runs.iter().flat_map(Run::shown).copied().collect();
        if !self.closed {
            line.extend(self.points.last());
        }
        self.line = line;
    }

    pub fn points(&self) -> &[Vec3] {
        &self.points
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// The line it runs along, plate mm.
    pub fn line(&self) -> &[Vec3] {
        &self.line
    }

    /// The points a cut runs through, plate mm: what each run is walked through, so the cut
    /// walks them as the line shown was. A walk's points lie on edges and would cut astray.
    pub fn cut_through(&self) -> Vec<Vec3> {
        let mut through: Vec<Vec3> = (self.runs.iter())
            .flat_map(|run| run.through.iter().copied())
            .collect();
        if !self.closed {
            through.extend(self.points.last());
        }
        through
    }

    /// The pieces it is drawn as, plate mm.
    pub fn pieces(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        steps::pieces(&self.line, self.closed)
    }

    pub fn is_walked(&self) -> bool {
        self.runs.iter().all(|run| run.walked.is_some())
    }

    /// The points each run not yet walked is to be walked through, the next point last.
    pub fn unwalked(&self) -> impl Iterator<Item = Vec<Vec3>> + '_ {
        (0..self.runs.len()).filter_map(|run| self.to_walk(run))
    }

    fn to_walk(&self, run: usize) -> Option<Vec<Vec3>> {
        let Run { through, walked } = &self.runs[run];
        let next = self.points[(run + 1) % self.points.len()];
        walked
            .is_none()
            .then(|| through.iter().copied().chain([next]).collect())
    }

    /// Whether run `run` is not yet walked, and is to be walked through `through`.
    fn walks_through(&self, run: usize, through: &[Vec3]) -> bool {
        let next = self.points[(run + 1) % self.points.len()];
        let Run {
            through: own,
            walked,
        } = &self.runs[run];
        walked.is_none() && through.split_last() == Some((&next, own.as_slice()))
    }

    /// Takes `walked`, the way over the model through `through`, for each run not yet walked
    /// through those points.
    pub fn take_walk(&mut self, through: &[Vec3], walked: &[Vec3]) {
        let mut took = false;
        for run in 0..self.runs.len() {
            if self.walks_through(run, through) {
                let way = match walked.split_last() {
                    Some((_, way)) if !way.is_empty() => way,
                    _ => &through[..1],
                };
                self.runs[run].walked = Some(way.to_vec());
                took = true;
            }
        }
        if took {
            self.join();
        }
    }

    /// Moves point `point` to `at`; the runs to and from it are walked again, straight.
    pub fn move_point(&mut self, point: usize, at: Vec3) {
        let Some(moved) = self.points.get_mut(point) else {
            return;
        };
        *moved = at;
        for run in self.beside(point) {
            self.runs[run] = Run::from(self.points[run]);
        }
        self.join();
    }

    /// The runs to and from point `point`, by index.
    fn beside(&self, point: usize) -> Vec<usize> {
        let count = self.runs.len();
        let before = match point {
            0 if self.closed => count.checked_sub(1),
            0 => None,
            _ => Some(point - 1),
        };
        before
            .into_iter()
            .chain((point < count).then_some(point))
            .collect()
    }

    /// Puts point `at` down on piece `piece` of the line, between the points that piece runs
    /// between; the line runs as it did.
    pub fn insert_point(&mut self, piece: usize, at: Vec3) {
        let mut start = 0;
        for run in 0..self.runs.len() {
            let length = self.runs[run].shown().len();
            if piece < start + length {
                let split = piece - start + 1;
                let next = self.points[(run + 1) % self.points.len()];
                let old = &mut self.runs[run];
                let after = match &mut old.walked {
                    Some(walked) => Run {
                        through: std::iter::once(at)
                            .chain(old.through.drain(split_near(&old.through, next, at)..))
                            .collect(),
                        walked: Some(std::iter::once(at).chain(walked.drain(split..)).collect()),
                    },
                    None => Run {
                        through: std::iter::once(at)
                            .chain(old.through.drain(split..))
                            .collect(),
                        walked: None,
                    },
                };
                self.points.insert(run + 1, at);
                self.runs.insert(run + 1, after);
                self.join();
                return;
            }
            start += length;
        }
    }

    /// Takes point `point` away; the run past it is walked again from the one before.
    pub fn remove_point(&mut self, point: usize) {
        if point >= self.points.len() {
            return;
        }
        let beside = self.beside(point);
        if let [before, after] = beside[..] {
            self.runs[before] = Run::from(self.points[before]);
            self.runs.remove(after);
        } else if let [only] = beside[..] {
            self.runs.remove(only);
        }
        self.points.remove(point);
        self.join();
    }
}

/// Where `at` splits `through`, a run on to `next`: past the start of its piece nearest `at`.
fn split_near(through: &[Vec3], next: Vec3, at: Vec3) -> usize {
    let ends = through.iter().skip(1).chain([&next]);
    (through.iter().zip(ends).enumerate())
        .map(|(index, (from, to))| (index + 1, segment_segment_squared([at, at], [*from, *to])))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(through.len(), |(split, _)| split)
}

fn run_count(points: usize, closed: bool) -> usize {
    if closed {
        points
    } else {
        points.saturating_sub(1)
    }
}

#[cfg(test)]
mod tests;
