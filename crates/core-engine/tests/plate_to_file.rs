//! A plate of placed models into a sliced file, through the public entry points alone.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use core_engine::{
    Baked, Cutting, Model, Plate, QUICK_CHECK_BIN, Run, SupportCount, bake, cut, parts,
};
use core_format::ExposurePlan;
use core_geometry::{Aabb, Mesh, Scalar, Transform, Vec3, signed_volume};
use core_pipeline::{Observer, PanelOverrides, SlicedFormat};
use core_slicer::Sliced;
use core_volume::{DrainHole, HoleShape, drill};
use format_chitu::CtbVersion;
use printer_profiles::{Compensation, MaterialProfile, PrinterProfile};

/// Panel of 64 x 32 pixels at a 0.2 mm pitch: 12.8 x 6.4 mm of build area.
const PROFILE: &str = r#"
name = "Test panel"
manufacturer = "Test"

[display]
width_px = 64
height_px = 32
width_mm = 12.8
height_mm = 6.4

[build_volume]
x = 12.8
y = 6.4
z = 10.0
"#;

/// A closed box, twelve triangles, wound outward.
fn box_mesh(mins: Vec3, maxs: Vec3) -> Mesh {
    core_geometry::cuboid(mins, maxs)
}

/// The unit cube, spanning 0..1 on every axis.
fn unit_cube() -> Arc<Mesh> {
    Arc::new(box_mesh(Vec3::ZERO, Vec3::ONE))
}

fn cube_at(x: Scalar) -> Model {
    Model::placed(
        unit_cube(),
        Transform::from_translation(Vec3::new(x, 0.0, 0.0)),
    )
}

/// A plate holding one 4 x 4 x 2 mm box, standing well inside the panel.
fn plate(format: SlicedFormat) -> Plate {
    let mesh = Arc::new(box_mesh(Vec3::new(1.0, 1.0, 0.0), Vec3::new(5.0, 5.0, 2.0)));
    Plate {
        models: vec![Model::placed(mesh, Transform::default())],
        printer: PrinterProfile::from_toml_str(PROFILE, Path::new("inline.toml"))
            .expect("the inline profile is valid"),
        material: MaterialProfile::default(),
        panel: PanelOverrides::default(),
        cutting: Cutting::uniform(0.5),
        exposure: ExposurePlan::default(),
        remove_islands: false,
        hanging_passes: 0,
        format,
        raster_window: 2,
        created_unix_s: 0,
    }
}

#[test]
fn an_empty_plate_has_nothing_to_bake() {
    assert!(bake(&[], &Compensation::default()).is_none());
}

#[test]
fn two_models_keep_all_their_faces_and_their_places() {
    let merged = bake(&[cube_at(0.0), cube_at(5.0)], &Compensation::default())
        .expect("two cubes have geometry");

    assert_eq!(merged.solid.distinct().faces.len(), 24);
    assert_eq!(merged.solid.distinct().vertices.len(), 16);
    let bounds = merged
        .solid
        .distinct()
        .aabb()
        .expect("the bake has vertices");
    assert!(bounds.mins.abs_diff_eq(Vec3::ZERO, 1e-5));
    assert!(bounds.maxs.abs_diff_eq(Vec3::new(6.0, 1.0, 1.0), 1e-5));
}

/// A drain hole reaches past the surface it pierces so that no film is left over its
/// mouth (ADR 0071), so one drilled near the top of a model stands over everything that
/// prints. Cutting to the baked mesh would plan layers there, and they come out empty.
#[test]
fn a_cut_standing_over_the_model_adds_no_layer_to_the_stack() {
    let model = Model {
        mesh: Arc::new(box_mesh(Vec3::ZERO, Vec3::ONE)),
        transform: Transform::default(),
        cuts: Some(Arc::new(box_mesh(
            Vec3::new(0.4, 0.4, 0.9),
            Vec3::new(0.6, 0.6, 2.0),
        ))),
        drilled: None,
        supports: Vec::new(),
        raft: None,
        crowded_mm: Vec::new(),
        support_count: SupportCount::default(),
    };

    let baked = bake(std::slice::from_ref(&model), &Compensation::default())
        .expect("the plate has geometry");
    assert!(
        (baked.ceiling_mm - 1.0).abs() < 1e-6,
        "the cube is a millimetre tall whatever stands over it, got {}",
        baked.ceiling_mm
    );
    assert!(
        baked
            .solid
            .mesh
            .aabb()
            .expect("the bake has vertices")
            .maxs
            .z
            > 1.5,
        "the cut itself is still there to subtract with"
    );

    let windows = cut(&baked, &Cutting::uniform(0.1)).expect("a cube slices");
    assert_eq!(
        windows.layer_count(),
        10,
        "ten layers of a one millimetre cube, and nothing over it"
    );
}

/// A 20 by 20 by 10 mm slab with a 2 mm square hole down through its middle, cut as the
/// window and the command line cut it.
fn drilled_slab() -> Model {
    let hole = DrainHole {
        at: Vec3::new(10.0, 10.0, 10.0),
        axis: Vec3::NEG_Z,
        diameter_mm: 2.0 * std::f32::consts::SQRT_2,
        depth_mm: 12.0,
        taper: 1.0,
        lift_mm: 0.0,
        shape: HoleShape::Polygon { sides: 4 },
        turn_deg: 45.0,
        kind: core_volume::HoleKind::Drain,
    };
    Model {
        cuts: Some(Arc::new(drill(&[hole], &[]).expect("the hole drills"))),
        ..Model::placed(
            Arc::new(box_mesh(Vec3::ZERO, Vec3::new(20.0, 20.0, 10.0))),
            Transform::default(),
        )
    }
}

#[test]
fn a_hole_leaves_a_model_standing_in_it_whole() {
    // A 1 mm cube inside the slab's bore: drilled into the slab, not into the cube.
    let inside = Model::placed(
        Arc::new(box_mesh(
            Vec3::new(9.5, 9.5, 4.0),
            Vec3::new(10.5, 10.5, 5.0),
        )),
        Transform::default(),
    );
    let baked = bake(&[drilled_slab(), inside], &Compensation::default()).expect("geometry");
    let volume = signed_volume(&baked.solid.distinct());
    // The slab less its 40 mm3 bore, and the whole 1 mm3 cube in the bore.
    assert!(
        (volume - 3961.0).abs() < 1e-2,
        "the hole is the slab's alone, got {volume} mm3"
    );
}

/// A 1 by 1 by 6 mm block standing in the slab's bore, its top 1 mm up in it and its foot
/// 3 mm under where the hole ends.
fn in_the_bore() -> Arc<Mesh> {
    Arc::new(box_mesh(
        Vec3::new(9.5, 9.5, -5.0),
        Vec3::new(10.5, 10.5, 1.0),
    ))
}

#[test]
fn a_support_tree_standing_in_a_hole_is_left_whole() {
    let model = Model {
        supports: vec![in_the_bore()],
        ..drilled_slab()
    };
    let baked = bake(&[model], &Compensation::default()).expect("geometry");
    let volume = signed_volume(&baked.solid.distinct());
    // The slab less its 40 mm3 bore, and the whole 6 mm3 tree.
    assert!(
        (volume - (3960.0 + 6.0)).abs() < 1e-2,
        "a hole never cuts a tree, got {volume} mm3"
    );
}

#[test]
fn a_raft_standing_in_a_hole_is_drilled_with_its_model() {
    let model = Model {
        raft: Some(in_the_bore()),
        crowded_mm: Vec::new(),
        ..drilled_slab()
    };
    let baked = bake(&[model], &Compensation::default()).expect("geometry");
    let volume = signed_volume(&baked.solid.distinct());
    // The slab less its bore, and the 6 mm3 raft less the 3 mm3 of it the hole reaches,
    // down to its tip 2 mm under the slab.
    assert!(
        (volume - (3960.0 + 3.0)).abs() < 1e-2,
        "the raft's top is taken out of the hole, got {volume} mm3"
    );
}

#[test]
fn the_second_models_faces_point_at_its_own_vertices() {
    let merged = bake(&[cube_at(0.0), cube_at(5.0)], &Compensation::default())
        .expect("two cubes have geometry");

    for face in &merged.solid.distinct().faces[12..] {
        assert!(
            face.iter().all(|index| *index >= 8),
            "the second cube must index its own vertices"
        );
    }
}

#[test]
fn a_support_goes_in_where_it_already_stands() {
    // A cube ten millimetres across, hanging ten millimetres up, with a pillar standing
    // under it in plate coordinates.
    let model = Model {
        mesh: unit_cube(),
        transform: Transform {
            translation: Vec3::new(0.0, 0.0, 10.0),
            scale: Vec3::splat(10.0),
            ..Transform::default()
        },
        cuts: None,
        drilled: None,
        supports: vec![Arc::new(box_mesh(
            Vec3::new(4.0, 4.0, 0.0),
            Vec3::new(6.0, 6.0, 10.0),
        ))],
        raft: None,
        crowded_mm: Vec::new(),
        support_count: SupportCount::default(),
    };

    let merged = bake(std::slice::from_ref(&model), &Compensation::default())
        .expect("the plate has geometry");
    assert_eq!(
        merged.solid.distinct().faces.len(),
        24,
        "the cube and the pillar"
    );
    assert_eq!(
        (
            merged.solid.mesh.faces.len(),
            merged.solid.supports.faces.len()
        ),
        (12, 12),
        "the pillar is cut as a support, apart from the cube"
    );
    let bounds = merged
        .solid
        .distinct()
        .aabb()
        .expect("the bake has vertices");
    assert!(
        bounds.mins.z <= 0.0,
        "the pillar reaches the plate, so the bake starts at z = 0, got {}",
        bounds.mins.z
    );
}

#[test]
fn a_shrinking_resin_prints_the_part_larger_where_it_already_stood() {
    let models = [cube_at(30.0)];
    let plain = bake(&models, &Compensation::default()).expect("a cube is there");
    let grown = bake(
        &models,
        &Compensation {
            shrink_x_pct: 101.0,
            shrink_y_pct: 101.0,
            ..Compensation::default()
        },
    )
    .expect("a cube is there");

    let before = plain.solid.distinct().aabb().expect("a cube has bounds");
    let after = grown.solid.distinct().aabb().expect("a cube has bounds");
    let width = |bounds: &Aabb| bounds.maxs.x - bounds.mins.x;
    let middle = |bounds: &Aabb| Scalar::midpoint(bounds.mins.x, bounds.maxs.x);
    assert!(
        (width(&after) / width(&before) - 1.01).abs() < 1e-4,
        "a unit cube comes out one percent wider"
    );
    assert!(
        (middle(&after) - middle(&before)).abs() < 1e-4,
        "and still stands where it stood"
    );
    assert!(
        (after.mins.z - before.mins.z).abs() < 1e-4,
        "and still sits on the plate"
    );
}

#[test]
fn a_models_supports_are_listed_beside_it_without_being_copied() {
    let supports = Arc::new(box_mesh(Vec3::ZERO, Vec3::splat(2.0)));
    let model = Model {
        supports: vec![Arc::clone(&supports)],
        ..cube_at(3.0)
    };

    let listed = parts(std::slice::from_ref(&model));
    assert_eq!(listed.len(), 2);
    assert_eq!(
        listed[0].1, model.transform,
        "the model keeps its placement"
    );
    assert_eq!(
        listed[1].1,
        Transform::default(),
        "supports are already in plate coordinates"
    );
    assert!(Arc::ptr_eq(&listed[1].0, &supports), "nothing is copied");
    assert_eq!(
        [listed[0].2, listed[1].2],
        [core_thumbnail::Look::Model, core_thumbnail::Look::Support],
        "the supports are drawn as supports"
    );
}

#[test]
fn every_layer_comes_through_exactly_once_whatever_the_window() {
    let mesh = box_mesh(Vec3::ZERO, Vec3::ONE);
    let collect = |slice_window: usize| {
        let windows = cut(
            &Baked::of(mesh.clone()).expect("a cube has geometry"),
            &Cutting {
                slice_window,
                ..Cutting::uniform(0.1)
            },
        )
        .expect("a cube slices");
        let mut heights = Vec::new();
        let mut widest = 0;
        windows
            .stream(&mesh, |sliced: &Sliced| {
                widest = widest.max(sliced.layers.len());
                heights.extend(sliced.layers.iter().map(|layer| layer.z));
                Ok::<(), core_slicer::SliceError>(())
            })
            .expect("a cube slices");
        (heights, widest)
    };

    let (whole, _) = collect(1024);
    let (chopped, widest) = collect(3);
    assert_eq!(whole.len(), 10, "a 1 mm cube at 0.1 mm is ten layers");
    assert_eq!(whole, chopped);
    assert_eq!(widest, 3, "a window holds at most its own layers");
}

/// Every window and every layer count the run reported, in the order it reported them.
#[derive(Default)]
struct Watching {
    windows: usize,
    layers: Vec<usize>,
}

impl Observer for Watching {
    fn window(&mut self, _sliced: &Sliced) {
        self.windows += 1;
    }

    fn layers(&mut self, done: usize, total: usize) {
        assert_eq!(total, 4, "2 mm of model at half a millimetre a layer");
        self.layers.push(done);
    }
}

#[test]
fn a_run_writes_every_layer_into_the_sink_and_reports_them_in_order() {
    let run = Run::of(&plate(SlicedFormat::Goo)).expect("a box on the panel is a run");
    assert_eq!(run.layer_count(), 4);

    let mut file = Cursor::new(Vec::new());
    let mut watching = Watching::default();
    let written = run
        .write("cube", &mut file, &mut watching)
        .expect("the run writes")
        .expect("nothing cancelled it");

    assert_eq!(written.layers, 4);
    assert_eq!(
        written.clipped_layers, 0,
        "the box is well inside the panel"
    );
    // 4 x 4 mm of footprint over 2 mm of height.
    assert!(
        (written.measured.volume_mm3() - 32.0).abs() < 0.5,
        "expected about 32 mm^3, got {}",
        written.measured.volume_mm3()
    );
    assert_eq!(watching.layers, vec![2, 4], "two layers to a raster window");
    assert!(watching.windows >= 1);
    assert!(!file.into_inner().is_empty());
}

#[test]
fn an_empty_plate_is_not_a_run() {
    let plate = Plate {
        models: Vec::new(),
        ..plate(SlicedFormat::Goo)
    };
    assert!(matches!(
        Run::of(&plate),
        Err(core_engine::EngineError::EmptyPlate)
    ));
}

#[test]
fn the_requested_revision_reaches_the_ctb_header() {
    let run = Run::of(&plate(SlicedFormat::Ctb(CtbVersion::V5))).expect("the box is a run");
    let mut file = Cursor::new(Vec::new());
    run.write("cube", &mut file, &mut ())
        .expect("the run writes")
        .expect("nothing cancelled it");

    let bytes = file.into_inner();
    assert_eq!(
        u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
        5
    );
}

#[test]
fn a_setting_the_printer_locks_is_written_whatever_the_resin_says() {
    let mut plate = plate(SlicedFormat::Goo);
    plate.printer.locked.lift_distance_mm = Some(0.05);
    plate.material.lift_distance_mm = 6.0;
    plate.material.retract_distance_mm = 6.0;

    let run = Run::of(&plate).expect("the box is a run");
    let written = &run.job().material;
    assert_eq!(written.lift_distance_mm, 0.05, "the machine's lock wins");
    assert_eq!(written.retract_distance_mm, 6.0, "what is not locked stays");
}

#[test]
fn the_written_file_carries_a_picture_of_the_plate() {
    let run = Run::of(&plate(SlicedFormat::Goo)).expect("the box is a run");
    let mut file = Cursor::new(Vec::new());
    run.write("cube", &mut file, &mut ())
        .expect("the run writes")
        .expect("nothing cancelled it");

    // The small preview is 116 by 116 RGB565 at a fixed offset; see docs/formats/goo.md
    let bytes = file.into_inner();
    let preview = &bytes[194..194 + 2 * 116 * 116];
    assert!(
        preview.iter().any(|byte| *byte != 0),
        "the box on the plate reaches the preview record"
    );
}

#[test]
fn measuring_a_run_cures_what_writing_it_does() {
    let run = Run::of(&plate(SlicedFormat::Goo)).expect("the box is a run");
    let measured = run
        .measure(&mut ())
        .expect("the stack measures")
        .expect("nothing cancelled it");

    let mut file = Cursor::new(Vec::new());
    let written = run
        .write("cube", &mut file, &mut ())
        .expect("the run writes")
        .expect("nothing cancelled it");

    assert_eq!(measured.layer_count(), written.measured.layer_count());
    assert!(
        (measured.volume_mm3() - written.measured.volume_mm3()).abs() < 1e-3,
        "measuring and writing fold the same stack"
    );
}

#[test]
fn a_quick_check_cures_the_box_the_full_one_does() {
    let run = Run::of(&plate(SlicedFormat::Goo)).expect("the box is a run");
    let quick = run
        .measure_binned(QUICK_CHECK_BIN, &mut ())
        .expect("the stack measures")
        .expect("nothing cancelled it");
    // 4 x 4 x 2 mm; its walls cut a 0.4 mm square in half, its grey rounded to 8 bits.
    assert!(
        (quick.volume_mm3() - 32.0).abs() < 0.1,
        "the box holds 32 mm³; got {}",
        quick.volume_mm3()
    );
}

/// An observer that stops the run as soon as the first group of layers has landed.
struct StopAtOnce(std::cell::Cell<bool>);

impl Observer for StopAtOnce {
    fn layers(&mut self, _done: usize, _total: usize) {
        self.0.set(true);
    }

    fn cancelled(&self) -> bool {
        self.0.get()
    }
}

#[test]
fn a_cancelled_run_comes_back_as_nothing_written() {
    let run = Run::of(&plate(SlicedFormat::Goo)).expect("the box is a run");
    let mut file = Cursor::new(Vec::new());
    let written = run
        .write(
            "cube",
            &mut file,
            &mut StopAtOnce(std::cell::Cell::new(false)),
        )
        .expect("stopping a run is not a failure");
    assert!(written.is_none());
}

/// Two 2 mm cubes held a millimetre over the plate on a pillar each, one pillar under
/// its cube's middle and the other off to one side, so their footprints differ.
fn lifted_pair(mesh: impl Fn() -> Arc<Mesh>) -> [Model; 2] {
    let lifted = |x: Scalar, pillar_x: Scalar| Model {
        mesh: mesh(),
        transform: Transform {
            translation: Vec3::new(x, 1.0, 1.0),
            scale: Vec3::splat(2.0),
            ..Transform::default()
        },
        cuts: None,
        drilled: None,
        supports: vec![Arc::new(box_mesh(
            Vec3::new(pillar_x, 1.5, 0.0),
            Vec3::new(pillar_x + 1.0, 2.5, 1.0),
        ))],
        raft: None,
        crowded_mm: Vec::new(),
        support_count: SupportCount::default(),
    };
    [lifted(1.0, 1.5), lifted(6.0, 4.5)]
}

/// Each layer's contours as their areas and centres, in a fixed order.
fn sections(baked: &Baked) -> Vec<Vec<(Scalar, Scalar, Scalar)>> {
    let windows = cut(baked, &Cutting::uniform(0.25)).expect("the pair plans");
    let sliced = windows
        .cut(&baked.solid, 0..windows.layer_count())
        .expect("the pair slices");
    sliced
        .layers
        .iter()
        .map(|layer| {
            let mut found: Vec<_> = layer
                .contours
                .iter()
                .map(|contour| {
                    let sum: core_geometry::Vec2 = contour.points.iter().copied().sum();
                    let middle = sum / contour.points.len() as Scalar;
                    (contour.area(), middle.x, middle.y)
                })
                .collect();
            found.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
            found
        })
        .collect()
}

#[test]
fn copies_of_one_mesh_are_cut_once_and_come_out_as_if_each_were_cut() {
    let shrinking = Compensation {
        shrink_x_pct: 103.0,
        shrink_y_pct: 102.0,
        shrink_z_pct: 101.0,
        ..Compensation::default()
    };
    let shared = unit_cube();
    let copies = bake(&lifted_pair(|| Arc::clone(&shared)), &shrinking).expect("two cubes");
    let apart = bake(&lifted_pair(unit_cube), &shrinking).expect("two cubes");

    assert_eq!(copies.solid.repeated.len(), 1, "the cubes are one body");
    assert_eq!(copies.solid.repeated[0].offsets_mm.len(), 1);
    assert!(apart.solid.repeated.is_empty(), "two meshes are two bodies");

    let (copies, apart) = (sections(&copies), sections(&apart));
    assert_eq!(copies.len(), apart.len());
    for (copy, cut) in copies.iter().zip(&apart) {
        assert_eq!(copy.len(), cut.len());
        for (a, b) in copy.iter().zip(cut) {
            assert!(
                (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4 && (a.2 - b.2).abs() < 1e-4,
                "each cube shrinks about its own footprint either way: {a:?} against {b:?}"
            );
        }
    }
}

#[test]
fn a_copy_standing_higher_is_a_body_of_its_own() {
    let shared = unit_cube();
    let raised = Model::placed(
        Arc::clone(&shared),
        Transform::from_translation(Vec3::new(5.0, 0.0, 0.5)),
    );
    let baked = bake(
        &[Model::placed(shared, Transform::default()), raised],
        &Compensation::default(),
    )
    .expect("two cubes");
    assert!(baked.solid.repeated.is_empty());
    assert_eq!(baked.solid.distinct().faces.len(), 24);
}

/// The cured volume of the 4 x 4 x 2 mm box, in four 0.5 mm layers with one bottom layer,
/// printed with `compensation`.
fn cured_mm3(compensation: Compensation) -> f32 {
    let mut plate = plate(SlicedFormat::Goo);
    plate.material = MaterialProfile {
        bottom_layers: 1,
        compensation,
        ..MaterialProfile::default()
    };
    plate.cutting.compensation = compensation;
    Run::of(&plate)
        .expect("the box is a run")
        .measure(&mut ())
        .expect("the stack measures")
        .expect("nothing cancelled it")
        .volume_mm3()
}

#[test]
fn every_compensation_reaches_what_the_file_cures() {
    // Each 0.2 mm offset is one pixel of the panel, so the masks cure it exactly: a layer
    // of 4 x 4 mm drawn 0.2 mm in a side is 3.6 x 3.6 mm, 1.52 mm³ less at 0.5 mm.
    let elephant = Compensation {
        bottom_outer_offset_mm: -0.2,
        ..Compensation::default()
    };
    let walls = Compensation {
        outer_offset_mm: -0.2,
        bottom_tolerance_on: false,
        ..elephant
    };
    let wider = Compensation {
        shrink_x_pct: 110.0,
        ..Compensation::default()
    };
    let cases = [
        (Compensation::default(), 32.0, "nothing moves"),
        (elephant, 32.0 - 1.52, "the bottom layer is drawn smaller"),
        (
            Compensation {
                bottom_tolerance_on: false,
                ..elephant
            },
            32.0,
            "a switched-off bottom block moves nothing",
        ),
        (
            walls,
            32.0 - 3.0 * 1.52,
            "the three upper layers move alone",
        ),
        (wider, 4.4 * 4.0 * 2.0, "ten percent wider along X"),
        (
            Compensation {
                shrinkage_on: false,
                ..wider
            },
            32.0,
            "switched-off shrinkage scales nothing",
        ),
    ];
    for (compensation, expected, why) in cases {
        let cured = cured_mm3(compensation);
        assert!(
            (cured - expected).abs() < 1e-3,
            "{why}: expected {expected} mm³, cured {cured}"
        );
    }
}

#[test]
fn a_run_short_of_memory_says_so_and_still_writes_the_same_file() {
    let plate = plate(SlicedFormat::Goo);
    let bytes_of = |run: &Run| {
        let mut file = Cursor::new(Vec::new());
        run.write("plate", &mut file, &mut ())
            .expect("the plate writes")
            .expect("nothing cancels it");
        file.into_inner()
    };
    let mut run = Run::of(&plate).expect("the plate has geometry");
    let ample = bytes_of(&run);
    assert_eq!(run.fit(u64::MAX), Ok(()));

    let short = run.fit(1).expect_err("no run fits in a byte");
    assert_eq!(short.free_bytes, 1);
    assert_eq!(short.needs_bytes, run.peak_bytes(1));
    assert!(
        bytes_of(&run) == ample,
        "one layer at a time, the same file"
    );
}

#[test]
fn baking_takes_memory_for_every_copy_and_more_for_a_mesh_of_its_own() {
    let needs = |models: Vec<Model>| {
        let plate = Plate {
            models,
            ..plate(SlicedFormat::Goo)
        };
        assert_eq!(plate.fits_to_bake(u64::MAX), Ok(()));
        plate
            .fits_to_bake(0)
            .expect_err("nothing bakes in no memory")
            .needs_bytes
    };
    let cube = cube_at(1.0);
    let copy = Model {
        transform: Transform::from_translation(Vec3::new(3.0, 0.0, 0.0)),
        ..cube.clone()
    };
    let one = needs(vec![cube.clone()]);
    let copied = needs(vec![cube.clone(), copy]);
    let apart = needs(vec![cube, cube_at(3.0)]);
    assert!(one < copied && copied < apart, "{one} {copied} {apart}");
}
