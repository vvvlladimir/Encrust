//! The fixings of the chosen cut's own joint put down by hand at the Joints step, as the other
//! modes put a cut's down (`docs/design/joints.md`, "Placed by hand").

use core_geometry::Vec3;
use core_joint::{JointKind, Joints};

use super::{JointsFor, PartCut, PartsStep, PartsTool};
use crate::job::FitRead;

impl PartsTool {
    /// The cut whose fixings clicks put down: the chosen one, at the Joints step, given its own
    /// joint, of a kind that stands in spots, and placed by hand.
    pub fn placing_cut(&self) -> Option<usize> {
        let index = self.cuts.chosen?;
        let own = self.joints_for == JointsFor::Chosen && self.step == PartsStep::Joints;
        let spots = (self.own_joints(index)).is_some_and(stands_in_spots);
        (own && spots && self.places_on(index)).then_some(index)
    }

    /// Whether cut `index`'s fixings may be put down by hand: its own joint stands in spots.
    pub fn may_place_on(&self, index: usize, joints: &Joints) -> bool {
        self.cuts.get(index).is_some() && stands_in_spots(joints)
    }

    /// Whether cut `index`'s fixings are put down by hand.
    pub fn places_on(&self, index: usize) -> bool {
        self.cuts.get(index).is_some_and(PartCut::by_hand)
    }

    /// Puts cut `index`'s fixings down by hand, from where `joints` were last read to stand,
    /// or spreads them over its face again.
    pub fn place_by_hand(&mut self, index: usize, joints: &Joints, on: bool) {
        let at = match (on, self.fit_of(index, joints)) {
            (true, Some(FitRead::Fits(shown))) => (shown.fit.spots.iter())
                .filter(|spot| spot.refused.is_none())
                .map(|spot| spot.at_mm)
                .collect(),
            _ => Vec::new(),
        };
        self.set_spots(index, joints, at);
        self.cuts.set_by_hand(index, on);
    }

    /// Where the fixings of the cut placed by hand stand, plate mm.
    pub fn spots(&self) -> Vec<Vec3> {
        let own = self.placing_cut().and_then(|index| self.own_joints(index));
        own.map_or_else(Vec::new, |own| own.at.clone())
    }

    /// Puts a fixing down at plate point `at` on the cut placed by hand.
    pub fn put_spot(&mut self, at: Vec3) {
        self.edit_spots(|spots| spots.push(at));
    }

    /// Moves fixing `index` of the cut placed by hand to plate point `at`.
    pub fn move_spot(&mut self, index: usize, at: Vec3) {
        self.edit_spots(|spots| {
            if let Some(held) = spots.get_mut(index) {
                *held = at;
            }
        });
    }

    /// Takes fixing `index` of the cut placed by hand away; none left, they are spread again.
    pub fn take_spot(&mut self, index: usize) {
        self.edit_spots(|spots| {
            if index < spots.len() {
                spots.remove(index);
            }
        });
        if let Some(index) = self.placing_cut()
            && self.spots().is_empty()
        {
            self.cuts.set_by_hand(index, false);
        }
    }

    /// What the cut placed by hand takes of its own joint, as last read.
    pub fn placing_read(&self) -> Option<&FitRead> {
        let index = self.placing_cut()?;
        self.fit_of(index, self.own_joints(index)?)
    }

    fn own_joints(&self, index: usize) -> Option<&Joints> {
        self.cuts.get(index)?.joints.as_ref()
    }

    fn edit_spots(&mut self, edit: impl FnOnce(&mut Vec<Vec3>)) {
        let Some(index) = self.placing_cut() else {
            return;
        };
        let Some(own) = self.own_joints(index).cloned() else {
            return;
        };
        let mut at = own.at.clone();
        edit(&mut at);
        self.set_spots(index, &own, at);
    }

    fn set_spots(&mut self, index: usize, joints: &Joints, at: Vec<Vec3>) {
        let own = Joints {
            at,
            ..joints.clone()
        };
        self.set_joints(index, Some(own));
    }
}

fn stands_in_spots(joints: &Joints) -> bool {
    joints.kind.is_some_and(JointKind::stands_in_spots)
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;
    use core_joint::Refusal;

    use crate::cut::CutTool;
    use crate::cut::parts::JointsFor;
    use crate::cut::parts::fixtures::{at_joints, settle};
    use crate::job::FitRead;
    use crate::scene::Scene;

    /// The necked body at the Joints step with dowels, the first cut that takes one chosen.
    fn chosen_with_dowels() -> (CutTool, Scene, usize) {
        let (mut tool, scene, _) = at_joints();
        let stands = |read: &FitRead| matches!(read, FitRead::Fits(shown) if shown.fit.placed > 0);
        let index = (tool.parts.fits().position(stands)).expect("a ball's cut takes a dowel");
        tool.parts.choose_cut(index);
        tool.parts.joints_for = JointsFor::Chosen;
        (tool, scene, index)
    }

    #[test]
    fn the_chosen_cuts_fixings_are_put_down_by_hand_where_they_stood() {
        let (mut tool, mut scene, index) = chosen_with_dowels();
        let joints = tool.state.joints.clone();
        tool.parts.place_by_hand(index, &joints, true);
        assert!(tool.places(), "clicks put fixings down on the chosen cut");
        let count = tool.parts.spots().len();
        assert!(count > 0, "from where they stood");
        settle(&mut tool, &mut scene);
        let read = tool.spots_read(count).expect("each is read");
        assert!(read.iter().all(|spot| spot.refused.is_none()), "{read:?}");

        let object = scene.objects()[0].clone();
        tool.put_spot(&object, Vec3::new(500.0, 500.0, 500.0));
        settle(&mut tool, &mut scene);
        let read = tool.spots_read(count + 1).expect("each is read");
        assert_eq!(read[count].refused, Some(Refusal::OffFace));

        for _ in 0..=count {
            tool.take_spot(0);
        }
        assert!(!tool.places(), "none left, they are spread again");
    }

    #[test]
    fn placing_by_hand_stays_with_its_cut_when_another_is_taken_away() {
        let (mut tool, _scene, index) = chosen_with_dowels();
        let joints = tool.state.joints.clone();
        tool.parts.place_by_hand(index, &joints, true);
        let count = tool.parts.cuts.len();
        let other = (0..count)
            .find(|at| *at != index)
            .expect("the necked body has two cuts");
        tool.parts.remove_cut(other);
        let now = if other < index { index - 1 } else { index };
        let placed: Vec<usize> = (0..count - 1)
            .filter(|at| tool.parts.places_on(*at))
            .collect();
        assert_eq!(placed, [now], "the cut placed by hand, where it now stands");
    }
}
