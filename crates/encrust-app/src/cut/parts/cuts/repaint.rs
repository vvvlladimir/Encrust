//! The painting following a found cut whose points were moved, and the cuts beside it found
//! again on the painting that leaves.

use core_segment::MovedCut;

use super::{Cuts, PartCut};
use crate::cut::parts::Painting;
use crate::job::{RecutJob, spawn_recut};

/// A moved cut being painted along.
#[derive(Debug)]
pub(super) struct Repaint {
    job: RecutJob,
    moved: MovedCut,
    painted: u64,
}

impl Cuts {
    /// Paints `painting` along the next moved cut once it is walked; answers whether one is
    /// being painted or was just now.
    pub(in crate::cut::parts) fn poll_repaint(&mut self, painting: &mut Painting) -> bool {
        if let Some(repaint) = &mut self.repainting {
            let Some(changes) = repaint.job.poll() else {
                return true;
            };
            if let Some(repaint) = self.repainting.take() {
                self.take_repaint(&repaint, &changes.unwrap_or_default(), painting);
            }
            return true;
        }
        // The loops of the painting as it is are found first, so one change lands at a time.
        if self.held.is_some() || self.is_finding() || self.found_for != Some(painting.painted()) {
            return false;
        }
        let Some(moved) = (0..self.found.len()).find_map(|index| self.moved_cut(index)) else {
            return false;
        };
        let faces = painting.part_of_face().to_vec();
        self.repainting = Some(Repaint {
            job: spawn_recut(&painting.paintable, faces, moved.clone()),
            moved,
            painted: painting.painted(),
        });
        true
    }

    /// Found cut `index` to be painted along, where it was moved since and is walked.
    fn moved_cut(&self, index: usize) -> Option<MovedCut> {
        let cut = self.found.get(index)?;
        let [part, _] = cut.parts?;
        let line = cut.course.is_walked().then_some(cut.course.line())?;
        let before = self.found[..index].iter().filter_map(|cut| cut.parts);
        (cut.painted != cut.points()).then(|| MovedCut {
            part,
            gone: before
                .map(|[gone, _]| gone)
                .filter(|gone| *gone != part)
                .collect(),
            was: cut.painted.clone(),
            line: line.to_vec(),
            closed: cut.course.is_closed(),
        })
    }

    fn take_repaint(
        &mut self,
        repaint: &Repaint,
        changes: &[(usize, u32)],
        painting: &mut Painting,
    ) {
        let at = (0..self.found.len())
            .find(|index| self.moved_cut(*index).as_ref() == Some(&repaint.moved));
        let Some(at) = at.filter(|_| painting.painted() == repaint.painted) else {
            return;
        };
        let cut = &mut self.found[at];
        cut.painted = cut.points().to_vec();
        if painting.relabel(changes) {
            self.keep_for = Some(painting.painted());
        }
    }

    /// Takes `found`, the loops of the painting a moved cut left: a moved cut stays where it
    /// was put, and every one where the parts would now be cut otherwise.
    pub(super) fn take_beside(&mut self, found: Vec<PartCut>) {
        let same = found.len() == self.found.len()
            && (found.iter().zip(&self.found)).all(|(new, old)| new.parts == old.parts);
        if !same {
            return;
        }
        for (old, new) in self.found.iter_mut().zip(found) {
            if !old.moved && old.course != new.course {
                let joints = old.joints.take();
                *old = PartCut {
                    joints,
                    by_hand: old.by_hand,
                    ..new
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;
    use core_joint::Joints;

    use super::*;
    use crate::cut::parts::cuts::Course;

    #[test]
    fn repaint_keeps_manual_placement_on_a_neighbouring_cut() {
        let cut = |offset| {
            let points = [Vec3::ZERO, Vec3::X, Vec3::Y]
                .map(|point| point + offset)
                .to_vec();
            PartCut::of(Course::new(points, true), Some([1, 2]))
        };
        let mut cuts = Cuts::default();
        cuts.found.push(cut(Vec3::ZERO));
        cuts.set_by_hand(0, true);
        let joints = Joints {
            at: vec![Vec3::new(0.25, 0.25, 0.0)],
            ..Joints::default()
        };
        cuts.set_joints(0, Some(joints.clone()));
        cuts.take_beside(vec![cut(Vec3::Z)]);
        assert!(cuts.found[0].by_hand());
        assert_eq!(cuts.found[0].joints, Some(joints));
    }
}
