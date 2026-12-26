//! Which objects a run of edits left without the supports they stood on, as a cut, a label or a
//! repair does, for a front end to say so.

use core_edit::ObjectId;
use core_engine::project::ObjectState;

/// The objects of a plate before a run of edits, and which of them stood on supports.
#[derive(Debug, Clone)]
pub struct StoodOnSupports {
    objects: Vec<ObjectId>,
    supported: Vec<ObjectId>,
}

impl StoodOnSupports {
    /// `objects` as they stand now, ids given.
    pub fn of(objects: &[ObjectState]) -> Self {
        let ids = |keep: fn(&&ObjectState) -> bool| {
            (objects.iter().filter(keep))
                .map(|object| object.id)
                .collect()
        };
        Self {
            objects: ids(|_| true),
            supported: ids(|object| supported(object)),
        }
    }

    /// Those of `objects` standing on none since: one that lost its own, or one made
    /// where a supported object is gone.
    pub fn dropped_in(&self, objects: &[ObjectState]) -> Vec<ObjectId> {
        let on_plate = |id: &ObjectId| objects.iter().any(|object| object.id == *id);
        let gone = !self.supported.iter().all(on_plate);
        (objects.iter())
            .filter(|object| object.plug_of.is_none() && !supported(object))
            .filter(|object| {
                self.supported.contains(&object.id) || gone && !self.objects.contains(&object.id)
            })
            .map(|object| object.id)
            .collect()
    }
}

pub(super) fn supported(object: &ObjectState) -> bool {
    !object.supports.points.is_empty() || !object.supports.frozen.is_empty()
}

#[cfg(test)]
mod tests {
    use core_engine::project::ObjectSupportState;
    use core_geometry::Vec3;
    use core_supports::SupportPoint;

    use super::*;
    use crate::fixtures::heap;

    fn plate(supported: [bool; 2]) -> Vec<ObjectState> {
        let mut objects = heap(2, 10.0).objects().to_vec();
        for (object, stands) in objects.iter_mut().zip(supported) {
            object.supports = ObjectSupportState::default();
            if stands {
                object.supports.points.push(SupportPoint::new(Vec3::ZERO));
            }
        }
        objects
    }

    #[test]
    fn an_object_that_lost_its_supports_is_dropped_and_a_bare_one_is_not() {
        let stood = StoodOnSupports::of(&plate([true, false]));
        assert_eq!(stood.dropped_in(&plate([false, false])), [ObjectId(1)]);
        assert!(stood.dropped_in(&plate([true, false])).is_empty());
    }

    #[test]
    fn a_piece_of_a_supported_object_is_dropped_and_of_a_bare_one_is_not() {
        let mut cut = plate([false, false]);
        cut[0].id = ObjectId(3);
        let supported = StoodOnSupports::of(&plate([true, false]));
        assert_eq!(supported.dropped_in(&cut), [ObjectId(3)]);
        let bare = StoodOnSupports::of(&plate([false, false]));
        assert!(bare.dropped_in(&cut).is_empty());
    }
}
