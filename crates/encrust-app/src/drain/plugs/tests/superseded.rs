use super::*;

#[test]
fn a_cut_for_holes_taken_back_is_stopped_and_stays_dropped_after_an_undo() {
    let (mut scene, id, mut tool) = a_block_with_holes(&[3.0]);
    let mut reads = ModelReads::default();
    tool.lay_plugs(&mut scene, 0.0, true, 0, &mut reads);
    let object = scene.get_mut(id).expect("the block is on the plate");
    let before = object.hollow.clone();
    object.hollow.clear_drains();
    tool.lay_plugs(&mut scene, 0.0, true, 0, &mut reads);
    scene.get_mut(id).expect("the block").hollow = before;
    tool.lay_plugs(&mut scene, 0.0, true, 0, &mut reads);
    assert!(
        tool.laying.iter().all(|laying| laying.stale),
        "the cut asked to stop is not taken back by the undo"
    );

    lay(&mut tool, &mut scene, &mut Status::default());
    assert_eq!(
        plugs_of(&scene, id).len(),
        1,
        "the hole put back is plugged by a cut of its own"
    );
}
