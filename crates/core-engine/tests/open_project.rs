//! A `.encrust` project opened into a plate, which is the file's own geometry: nothing
//! is hollowed again and no support is grown again.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::sync::Arc;

use core_engine::project::{
    Array, Axis, BuiltCavity, Cavity, CutState, DrainState, FillProfiles, Group, HollowState, Keep,
    Manifest, ModelMeshes, ObjectHollowState, ObjectId, ObjectState, ObjectSupportState,
    PlateEntry, Project, SlicingState, Summary, SupportState, VERSION,
};
use core_engine::{EngineError, Machine, Opening, SupportCount, open_plate};
use core_geometry::{Bvh, Mesh, Orientation, Region, Transform, Vec3, diagnose};
use core_raster::Shading;
use core_supports::{ModelSupports, ProjectSettings, SupportPoint, SupportTree};
use core_volume::{DrainHole, HoleSize, HollowMode, InfillSettings};
use printer_profiles::{
    Catalogue, MaterialProfile, OutputFormat, PrinterProfile, ProfileError, SupportProfile,
};

const PRINTER: &str = r#"
name = "Test panel"
manufacturer = "Test"

[display]
width_px = 400
height_px = 400
width_mm = 80.0
height_mm = 80.0

[build_volume]
x = 80.0
y = 80.0
z = 80.0
"#;

const SATURN: &str = "elegoo-saturn-4-ultra";
const GREY: &str = "standard-grey";

/// A closed box, twelve triangles, wound outward.
fn box_mesh(mins: Vec3, maxs: Vec3) -> Mesh {
    core_geometry::cuboid(mins, maxs)
}

fn object(name: &str, mesh: &Mesh, transform: Transform) -> ObjectState {
    ObjectState {
        id: ObjectId::UNSET,
        name: name.to_owned(),
        roles: Vec::new(),
        plate: 0,
        transform,
        visible: true,
        summary: Summary {
            vertices_merged: 0,
            faces_removed: 0,
            seams_stitched: 0,
            orientation: Orientation {
                flipped_faces: 0,
                inverted_shells: 0,
                orientable: true,
            },
            diagnostics: diagnose(mesh),
        },
        supports: ObjectSupportState::default(),
        hollow: ObjectHollowState::default(),
        own_hollow: None,
        own_drain: None,
        own_supports: Vec::new(),
        own_raft: None,
        plug_of: None,
        plugs_laid: None,
        relief_painted: Region::default(),
        shown_painted: Region::default(),
        lift_mm: None,
    }
}

/// The small test panel and a stock resin, which every plate here is opened on.
fn machine() -> Machine {
    Machine {
        printer: PrinterProfile::from_toml_str(PRINTER, std::path::Path::new("inline.toml"))
            .expect("the inline profile is valid"),
        printer_id: None,
        resin: MaterialProfile::default(),
    }
}

/// A project of one 20 mm cube standing on the plate, naming a shipped printer and resin.
fn project() -> Project {
    let cube = box_mesh(Vec3::ZERO, Vec3::splat(20.0));
    Project {
        manifest: Manifest {
            version: VERSION,
            written_by: None,
            slicing: SlicingState {
                remove_islands: false,
                hanging_passes: 0,
                format: OutputFormat::Goo,
            },
            supports: SupportState {
                groups: vec![Group {
                    name: "Default".to_owned(),
                    profile: SupportProfile::shipped("medium").expect("the medium preset ships"),
                    link: None,
                }],
                active: 0,
                fill: ProjectSettings::default(),
                brush_radius_mm: 2.0,
                flood_angle_deg: 30.0,
                inline_spacing_mm: 4.0,
                fill_profiles: FillProfiles::default(),
                raft: None,
                sizing: None,
            },
            hollow: HollowState {
                thickness_mm: 2.0,
                mode: HollowMode::default(),
                precision: 0.5,
                infill_on: false,
                infill: InfillSettings::default(),

                open_floor: false,
                solid_under_mm: None,
            },
            drain: DrainState::round(3.0, 3.0, 1.0),
            cut: CutState {
                axis: Axis::Z,
                height_mm: 10.0,
                tilt_deg: [0.0; 2],
                keep: Keep::Both,
                joints: core_joint::Joints::default(),
                parts: core_volume::PartSettings::default(),
                line: core_engine::project::LineSettings::default(),
                precision: core_engine::project::PartsPrecision::Middle,
                brush_radius_mm: core_engine::project::PARTS_BRUSH_MM,
            },
            array: Array::default(),
            plates: vec![PlateEntry::on(
                "Plate 1",
                Some(SATURN.to_owned()),
                Some(GREY.to_owned()),
            )],
            active_plate: 0,
            objects: vec![object("cube", &cube, Transform::default())],
            next_id: None,
        },
        models: vec![ModelMeshes {
            source: Arc::new(cube),
            shell: None,
            drilled: None,
        }],
        preview: None,
    }
}

fn opening() -> Opening {
    Opening {
        plate: 0,
        raster_window: 2,
        created_unix_s: 0,
    }
}

/// A shell of `thickness_mm` as a run would have left it, standing on `saved`'s only
/// model: a box 2 mm inside the cube, which no run would produce from the cube itself.
fn hollowed(saved: &mut Project, thickness_mm: f32) {
    saved.manifest.objects[0].hollow.built = Some(BuiltCavity {
        wall: Cavity {
            thickness_mm,
            mode: HollowMode::default(),
            precision: 0.5,
            infill: None,
            open_toward: None,
            solid_under_mm: None,
        },
        cavity_faces: 0..12,
        cavity_mm3: 16.0f32.powi(3),
        voxel_mm: 0.2,
        coarsened: false,
        scale: Vec3::ONE,
        stretched: None,
    });
    saved.models[0].shell = Some(Arc::new(box_mesh(
        Vec3::splat(thickness_mm),
        Vec3::splat(20.0 - thickness_mm),
    )));
}

/// The trees an automatic run grows under a cube standing at `transform` from one point,
/// in the model's own space: what the window writes into a project.
fn grown_under(mesh: &Mesh, transform: Transform, contact: Vec3) -> Vec<SupportTree> {
    let mut supports = ModelSupports::default();
    supports.add(contact, transform, 0);
    supports.refresh(
        mesh,
        &Bvh::build(mesh),
        transform,
        std::slice::from_ref(&SupportProfile::shipped("medium").expect("the medium preset ships")),
    );
    supports.grown(transform)
}

#[test]
fn a_solid_model_opens_as_the_mesh_it_was_saved_with() {
    let saved = project();
    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");

    let [model] = plate.models.as_slice() else {
        panic!("one object on the plate");
    };
    assert!(
        Arc::ptr_eq(&model.mesh, &saved.models[0].source),
        "nothing to rebuild"
    );
    assert!(model.cuts.is_none(), "no hole was drilled");
    assert!(
        model.supports.iter().all(|group| group.faces.is_empty()),
        "no support was placed"
    );
}

#[test]
fn a_hollowed_model_opens_as_the_shell_in_the_file() {
    let mut saved = project();
    hollowed(&mut saved, 2.0);
    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");

    let shell = saved.models[0]
        .shell
        .as_ref()
        .expect("the model was given a shell");
    assert!(
        Arc::ptr_eq(&plate.models[0].mesh, shell),
        "the shell is read, not hollowed again"
    );
}

#[test]
fn a_drilled_model_opens_drilled_as_the_window_drills_it() {
    let mut saved = project();
    let size = HoleSize::round(4.0, 5.0, 1.0);
    saved.manifest.objects[0].hollow.drains = vec![DrainHole::sized(
        Vec3::new(10.0, 10.0, 0.0),
        Vec3::Z,
        size,
        0.0,
    )];
    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");

    let model = &plate.models[0];
    assert!(model.cuts.is_some(), "the hole is a cut");
    let drilled = model
        .drilled
        .as_ref()
        .expect("the hole is taken out exactly, so supports stand against its bore");
    assert!(
        drilled.faces.len() > saved.models[0].source.faces.len(),
        "a bore adds faces to the cube"
    );
}

#[test]
fn a_tree_the_file_keeps_stands_down_to_the_plate() {
    let mut saved = project();
    let lifted = Transform::from_translation(Vec3::new(30.0, 30.0, 10.0));
    let object = &mut saved.manifest.objects[0];
    object.transform = lifted;
    // The contact is clicked on the plate: the underside of a cube standing at (30, 30, 10).
    object.supports.grown =
        grown_under(&saved.models[0].source, lifted, Vec3::new(40.0, 40.0, 10.0));
    assert_eq!(object.supports.grown.len(), 1, "one point, one tree");

    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");
    let [column] = plate.models[0].supports.as_slice() else {
        panic!("one group of supports");
    };
    let bounds = column.aabb().expect("the column has geometry");
    assert!(
        bounds.mins.z <= 0.0,
        "it stands on the plate, got {}",
        bounds.mins.z
    );
}

#[test]
fn an_opened_model_counts_its_trees_and_the_tips_they_carry() {
    let mut saved = project();
    let lifted = Transform::from_translation(Vec3::new(30.0, 30.0, 10.0));
    let tips = [Vec3::new(9.0, 10.0, 0.0), Vec3::new(11.0, 10.0, 0.0)];
    let object = &mut saved.manifest.objects[0];
    object.transform = lifted;
    object.supports.points = tips.map(SupportPoint::new).to_vec();

    let counted = |saved: &Project| {
        let plate = open_plate(saved, &machine(), &opening()).expect("the project is complete");
        plate.models[0].support_count
    };
    let merged = SupportCount { trees: 1, tips: 2 };
    assert_eq!(counted(&saved), merged, "grown on opening, 2 mm apart");

    saved.manifest.objects[0].supports.frozen =
        grown_under(&saved.models[0].source, lifted, Vec3::new(48.0, 48.0, 10.0));
    let beside = SupportCount { trees: 2, tips: 3 };
    assert_eq!(counted(&saved), beside, "a frozen tree counts with them");
}

#[test]
fn a_raft_the_profile_lays_opens_apart_from_the_trees() {
    let mut saved = project();
    saved.manifest.supports.groups[0].profile.raft.enabled = true;
    let lifted = Transform::from_translation(Vec3::new(30.0, 30.0, 10.0));
    let object = &mut saved.manifest.objects[0];
    object.transform = lifted;
    object.supports.grown =
        grown_under(&saved.models[0].source, lifted, Vec3::new(40.0, 40.0, 10.0));

    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");
    let model = &plate.models[0];
    let raft = model.raft.as_ref().expect("the profile lays a raft");
    let column = model.supports[0].aabb().expect("the column has geometry");
    assert!(
        raft.aabb()
            .is_some_and(|raft| raft.maxs.z <= column.mins.z + 1.0),
        "the raft lies under the tree, not in its mesh"
    );
}

#[test]
fn a_point_without_a_tree_grows_nothing() {
    let mut saved = project();
    saved.manifest.objects[0].supports.points = vec![SupportPoint::new(Vec3::new(10.0, 10.0, 0.0))];

    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");
    assert!(
        plate.models[0]
            .supports
            .iter()
            .all(|group| group.faces.is_empty()),
        "opening a project decides nothing about where a support goes"
    );
}

#[test]
fn only_what_is_visible_on_the_opened_plate_is_taken() {
    let mut saved = project();
    let cube = Arc::clone(&saved.models[0].source);
    let mut elsewhere = object("elsewhere", &cube, Transform::default());
    elsewhere.plate = 1;
    let mut hidden = object("hidden", &cube, Transform::default());
    hidden.visible = false;
    saved.manifest.objects.extend([elsewhere, hidden]);
    saved.models.extend([
        ModelMeshes {
            source: Arc::clone(&cube),
            shell: None,
            drilled: None,
        },
        ModelMeshes {
            source: cube,
            shell: None,
            drilled: None,
        },
    ]);

    let plate = open_plate(&saved, &machine(), &opening()).expect("the project is complete");
    assert_eq!(plate.models.len(), 1);
}

#[test]
fn a_plate_prints_as_its_resin_says() {
    let mut resin = MaterialProfile {
        exposure_s: 3.75,
        layer_height_mm: 0.03,
        ..MaterialProfile::default()
    };
    resin.edges.anti_alias = false;
    let machine = Machine { resin, ..machine() };

    let plate = open_plate(&project(), &machine, &opening()).expect("the project is complete");
    assert_eq!(plate.material.exposure_s, 3.75, "the resin's exposure");
    assert_eq!(plate.cutting.layer_height_mm, 0.03, "and its layer height");
    assert_eq!(plate.panel.shading, Shading::Binary, "and its edges");
    assert!(plate.cutting.adaptive.is_none());
}

/// The shipped printers and one resin of the user's, which nothing ships, in a directory
/// of the calling test's own: tests run side by side, and one may read as another writes.
fn shipped(test: &str) -> Catalogue {
    let dir = std::env::temp_dir().join(format!(
        "encrust-open-project-{}-{test}",
        std::process::id()
    ));
    let mut catalogue = Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    catalogue
        .save_resin(GREY, &MaterialProfile::default())
        .expect("the temporary directory is writable");
    catalogue
}

#[test]
fn the_machine_a_project_names_is_the_catalogues() {
    let machine =
        Machine::named(&project().manifest, 0, &shipped("names")).expect("both are shipped");
    assert_eq!(machine.printer_id.as_deref(), Some(SATURN));
    assert_eq!(
        machine.printer,
        shipped("names").printer(SATURN).expect("ships").profile
    );
}

#[test]
fn a_project_without_a_printer_is_refused() {
    let mut saved = project();
    saved.manifest.plates[0].printer = None;
    let error = Machine::named(&saved.manifest, 0, &shipped("no-printer"))
        .expect_err("there is no panel to cut for");
    assert!(matches!(error, EngineError::NoPrinter));
}

#[test]
fn a_project_without_a_resin_is_refused() {
    let mut saved = project();
    saved.manifest.plates[0].resin = None;
    let error = Machine::named(&saved.manifest, 0, &shipped("no-resin"))
        .expect_err("there is nothing to expose");
    assert!(matches!(error, EngineError::NoResin));
}

#[test]
fn a_printer_this_catalogue_lacks_is_refused() {
    let mut saved = project();
    saved.manifest.plates[0].printer = Some("someone-elses-0a1b2c3d".to_owned());
    let error =
        Machine::named(&saved.manifest, 0, &shipped("lacks")).expect_err("nobody here has it");
    assert!(matches!(
        error,
        EngineError::NotHere(ProfileError::Unknown {
            kind: "printer",
            ..
        })
    ));
}
