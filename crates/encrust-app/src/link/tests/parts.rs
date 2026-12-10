//! A cut into parts asked over the window link.

use super::*;

#[test]
fn an_edit_cutting_into_parts_along_a_loop_runs_as_the_cut_tools_parts_job() {
    let file = scratch("after-parts");
    let mut bench = Bench::new(file.clone());
    bench.hand_over(&file, line(&file, 1, &revision_plate(&file, 1, 0.0)));
    bench.run_to_end();
    let cube = bench.doc.scene.here().next().expect("the job's box");
    let bounds = cube.world_bounds().expect("the box has a size");
    let (low, high, z) = (
        bounds.mins,
        bounds.maxs,
        (bounds.mins.z + bounds.maxs.z) / 2.0,
    );
    let ring = core_edit::CutLine {
        points: [
            [low.x, low.y],
            [high.x, low.y],
            [high.x, high.y],
            [low.x, high.y],
        ]
        .map(|[x, y]| Vec3::new(x, y, z))
        .to_vec(),
        shape: core_edit::LineShape::Loop,
    };
    let edit = core_edit::Edit::Parts {
        object: cube.id,
        cuts: core_edit::PartCuts::Drawn {
            loops: vec![vec![ring]],
        },
        joints: core_joint::Joints::default(),
        own_joints: Vec::new(),
    };
    let parts = json!({"schema": 3, "token": found(&file)["token"], "job": "cube-1",
        "base_version": bench.doc.history.plate_version(),
        "apply": [serde_json::to_value(&edit).expect("an edit writes as JSON")]});

    let applied = bench.hand_over_running(&file, parts);
    bench.run_to_end();

    assert_eq!(applied["applied"], true, "{applied}");
    assert_eq!(bench.doc.scene.objects().len(), 2, "the top and the rest");
}
