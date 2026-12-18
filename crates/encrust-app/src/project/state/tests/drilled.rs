use core_volume::HoleSize;

use super::*;
use crate::drilling::Drilling;
use crate::drilling::fixtures::{a_block_drilled_by, settle};
use crate::status::Status;

/// A 10 mm block with a hole down into its top, the hole taken out exactly.
fn drilled_block() -> (Bench, ObjectId) {
    let (mut scene, id) = a_block_drilled_by(HoleSize::default());
    settle(&mut Drilling::default(), &mut scene, &mut Status::default());
    let bench = Bench {
        scene,
        slicing: on_saturn(),
        tools: Tools::default(),
    };
    (bench, id)
}

#[test]
fn a_model_saved_drilled_opens_drilled_and_nothing_is_cut_again() {
    let (saved, id) = drilled_block();
    let object = saved.scene.get(id).expect("the block");
    let drilled = object
        .hollow
        .drilled(object.uncut())
        .expect("the hole was taken out");
    let drilled = Arc::clone(&drilled.mesh);

    let back = round_trip(&saved);
    let object = &back.scene.objects()[0];
    let opened = (object.hollow.drilled(object.uncut())).expect("opened with the hole out");
    assert_eq!(*opened.mesh, *drilled, "the model as it was saved");
    let mut drilling = Drilling::default();
    drilling.start(&back.scene, true);
    assert!(!drilling.is_running(), "nothing to cut on opening");
}
