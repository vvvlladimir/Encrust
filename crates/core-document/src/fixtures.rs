//! The plates the tests edit.

use std::path::Path;
use std::sync::Arc;

use core_edit::ObjectId;
use core_engine::project::{Project, load};
use core_geometry::{Mesh, Transform, Vec3, cuboid};
use core_volume::HollowMode;

/// A project of version 4, before ids, holding one model named "cube".
const CUBE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/cube.encrust");

/// The side of [`cube`]'s cube, millimetres.
pub const SIDE_MM: f32 = 10.0;

/// A plate of one solid cube named "cube", [`SIDE_MM`] on a side, standing on the plate at
/// the origin: the project file's manifest round a body of known volume.
pub fn cube() -> Project {
    cube_of(SIDE_MM)
}

/// The same plate round a cube `side_mm` on a side.
pub fn cube_of(side_mm: f32) -> Project {
    let mut project = load(Path::new(CUBE)).expect("the cube fixture reads");
    project.models[0].source = Arc::new(cuboid(Vec3::ZERO, Vec3::splat(side_mm)));
    project.models[0].shell = None;
    let object = &mut project.manifest.objects[0];
    object.transform = Transform::default();
    object.hollow.built = None;
    project
}

/// `count` cubes `side_mm` on a side, every one at the origin, ids from 1.
pub fn heap(count: u64, side_mm: f32) -> crate::Document {
    let mut project = cube_of(side_mm);
    let (state, meshes) = (
        project.manifest.objects[0].clone(),
        project.models[0].clone(),
    );
    for id in 2..=count {
        project
            .manifest
            .objects
            .push(core_engine::project::ObjectState {
                id: ObjectId(id),
                ..state.clone()
            });
        project.models.push(meshes.clone());
    }
    crate::Document::from_project(project)
}

/// One cube `side_mm` on a side for each of `plates`, standing on that plate at `at_mm` across,
/// ids from 1, the first plate the one edited.
pub fn cubes_on(plates: &[(u32, f32)], side_mm: f32) -> crate::Document {
    let mut project = cube_of(side_mm);
    let (state, meshes) = (
        project.manifest.objects[0].clone(),
        project.models[0].clone(),
    );
    project.manifest.objects.clear();
    project.models.clear();
    for (index, &(plate, at_mm)) in (1..).zip(plates) {
        let mut transform = Transform::default();
        transform.translation.x = at_mm;
        project
            .manifest
            .objects
            .push(core_engine::project::ObjectState {
                id: ObjectId(index),
                plate,
                transform,
                ..state.clone()
            });
        project.models.push(meshes.clone());
    }
    project.manifest.active_plate = plates.first().map_or(0, |first| first.0);
    crate::Document::from_project(project)
}

/// [`cube`]'s plate with its cube hollowed to a 2 mm wall at the finest precision.
pub fn hollow_cube() -> crate::Document {
    hollow_cube_as(HollowMode::Internal, false)
}

/// [`hollow_cube`] hollowed by `mode`, its cavity opened through the floor where `open_floor`.
pub fn hollow_cube_as(mode: HollowMode, open_floor: bool) -> crate::Document {
    let mut document = crate::Document::from_project(cube());
    crate::apply(
        &mut document,
        &hollowing(ObjectId(1), mode, open_floor),
        core_volume::Cancel::never(),
    )
    .expect("the cube has room for a 2 mm wall");
    document
}

/// The edit hollowing `object` by `mode` to a 2 mm wall at the finest precision, opened through
/// the floor where `open_floor`.
pub fn hollowing(object: ObjectId, mode: HollowMode, open_floor: bool) -> core_edit::Edit {
    core_edit::Edit::Hollow {
        object,
        settings: core_engine::project::HollowState {
            thickness_mm: 2.0,
            mode,
            precision: 1.0,
            infill_on: false,
            infill: core_volume::InfillSettings::default(),
            open_floor,
            solid_under_mm: None,
        },
        keep_solid: Vec::new(),
        keep_solid_reach_mm: None,
    }
}

/// The cavity object `id` saves, mm³, `None` while it is solid.
pub fn cavity_mm3_of(document: &crate::Document, id: ObjectId) -> Option<f32> {
    let (state, _) = document.object(id)?;
    state.hollow.built.as_ref().map(|built| built.cavity_mm3)
}

/// How many faces of object `id`'s cavity stand outside its model, off its surface: a skin left
/// across a cut through the wall, which an opened cavity has none of.
pub fn cavity_faces_outside(document: &crate::Document, id: ObjectId) -> usize {
    // Further off the model than the engine's rounding leaves the rim of an opening.
    const OFF_MM: f32 = 1e-3;
    let (state, meshes) = document.object(id).expect("the object is on the plate");
    let (Some(built), Some(shell)) = (&state.hollow.built, &meshes.shell) else {
        return 0;
    };
    let bvh = core_geometry::Bvh::build(&meshes.source);
    shell.faces[built.cavity_faces.clone()]
        .iter()
        .filter(|face| {
            let middle = face
                .iter()
                .map(|at| shell.vertices[*at as usize])
                .sum::<Vec3>()
                / 3.0;
            bvh.closest_within(middle, OFF_MM).is_none()
                && core_geometry::winding_number(&meshes.source, middle) < 0.5
        })
        .count()
}

/// The top face alone of a cube `side_mm` on a side standing at the origin: a sheet that
/// encloses nothing.
pub fn sheet_of(side_mm: f32) -> Mesh {
    let mut open = cuboid(Vec3::ZERO, Vec3::splat(side_mm));
    let vertices = open.vertices.clone();
    open.faces.retain(|face| {
        face.iter()
            .all(|at| vertices[*at as usize].z > side_mm / 2.0)
    });
    open
}

/// [`cube`]'s plate round [`sheet_of`] its side.
pub fn sheet() -> Project {
    let mut project = cube();
    project.models[0].source = Arc::new(sheet_of(SIDE_MM));
    project
}

/// [`cube`] twice, ids 1 and 2, and a third object, id 3, which is a plug for the second
/// cube, named by its place among the objects.
pub fn cubes_with_plug() -> Project {
    let mut project = cube();
    let meshes = project.models[0].clone();
    for id in [2, 3] {
        let state = &project.manifest.objects[0];
        let mut copy = core_engine::project::ObjectState {
            id: ObjectId(id),
            ..state.clone()
        };
        copy.name = format!("cube {id}");
        project.manifest.objects.push(copy);
        project.models.push(meshes.clone());
    }
    project.manifest.objects[0].id = ObjectId(1);
    project.manifest.objects[2].plug_of = Some(1);
    project
}

/// [`cube`] with the winding of face `face` of its mesh turned, so it is no longer a solid.
pub fn cube_with_turned_face(face: usize) -> Project {
    let mut project = cube();
    let mut mesh = (*project.models[0].source).clone();
    mesh.faces[face].swap(1, 2);
    project.models[0].source = Arc::new(mesh);
    project
}

/// [`cube`] with face `face` of its mesh taken out, leaving a hole.
pub fn cube_with_hole(face: usize) -> Project {
    let mut project = cube();
    let mut mesh = (*project.models[0].source).clone();
    mesh.faces.remove(face);
    project.models[0].source = Arc::new(mesh);
    project
}

/// [`cube`]'s plate round two balls of radius 10 mm, centres 40 mm apart along X, on a rod of
/// radius 3 mm, united exactly so the rod meets each ball in a fold.
pub fn dumbbell() -> Project {
    use core_geometry::{Vec2, ball, revolve, roughened, turns};
    let rings: Vec<(f32, f32)> = (0..=30).map(|mm| (mm as f32, 3.0)).collect();
    // Faces about half a millimetre across and up to 0.05 mm astray, as a sculpt's are: the
    // painting reads them, and a turned body's repeated faces would leave its ties to an ulp.
    let circle: Vec<Vec2> = turns(48).collect();
    let rough = |mesh, seed: u32| roughened(mesh, 0.05, 3 + seed);
    let bodies = [
        rough(ball(Vec3::new(10.0, 15.0, 10.0), 10.0, 64, 96), 0),
        rough(ball(Vec3::new(50.0, 15.0, 10.0), 10.0, 64, 96), 1),
        // A ring a millimetre, as a sculpt's faces run, not one face the rod's length.
        rough(
            revolve(Vec3::new(15.0, 15.0, 10.0), Vec3::X * 30.0, &rings, &circle),
            2,
        ),
    ];
    let mut project = cube();
    let united = core_volume::combine_exact(&bodies, core_volume::Boolean::Union)
        .expect("closed primitives unite");
    project.models[0].source = Arc::new(united);
    project
}
