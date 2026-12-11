//! Where the models of a plate made here stand: spread over it, and the plugs for their holes
//! kept clear of the plate's edge and of each other.

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use core_document::turned_by;
use core_geometry::{Aabb, Mesh, Scalar, Transform, Vec2, transform_mesh};
use core_plate::{
    ArrangeSettings, Body, BodyKind, Footprint, PlateArea, Rect, arrange, crossings, in_the_way,
    place, turned_onto,
};
use printer_profiles::PrinterProfile;

/// What of `printer`'s plate its inset leaves.
fn plate_area(printer: &PrinterProfile) -> PlateArea {
    let [low, high] = printer.usable_area_mm();
    PlateArea {
        low_mm: Vec2::from_array(low),
        high_mm: Vec2::from_array(high),
    }
}

/// A model as clearing reads it: where it prints, the supports and raft under it, and the file
/// it came from.
pub(crate) struct Clearing<'a> {
    pub(crate) model: Mesh,
    pub(crate) supports: Vec<Arc<Mesh>>,
    pub(crate) path: &'a Path,
}

impl Clearing<'_> {
    /// The model and its supports as one mesh.
    fn whole(&self) -> Mesh {
        let mut whole = self.model.clone();
        for supports in &self.supports {
            whole.append(supports);
        }
        whole
    }

    /// What packing sees of it turned by `turn`: the model and its supports apart (ADR 0486).
    fn footprint(&self, turn: Transform, cell_mm: Scalar) -> Result<Footprint> {
        let supports: Vec<(&Mesh, Transform)> =
            self.supports.iter().map(|mesh| (&**mesh, turn)).collect();
        Footprint::standing((&self.model, turn), &supports, cell_mm)
            .with_context(|| format!("{} has no footprint", self.path.display()))
    }
}

/// How each of `laid` moves so that only what is past the usable area or meets another
/// moves, the least it takes, else as [`arranged`] packs it (ADR 0418, 0486).
pub(crate) fn cleared(
    laid: &[Clearing<'_>],
    printer: Option<&PrinterProfile>,
    settings: &ArrangeSettings,
) -> Result<Vec<Transform>> {
    let printer = printer.context("moving models clear needs a printer to know the plate")?;
    let area = plate_area(printer);
    let whole: Vec<Mesh> = laid.iter().map(Clearing::whole).collect();
    let astray = astray_of(&whole, area);
    let turns = turns_onto(&whole, area, settings, &astray);
    let turned = turned_meshes(&whole, &turns);
    let footprints = (laid.iter().zip(&turns))
        .map(|(one, turn)| one.footprint(*turn, settings.cell_mm))
        .collect::<Result<Vec<_>>>()?;
    let covers: Vec<_> = (turned.iter())
        .map(|mesh| {
            mesh.aabb()
                .map_or(0.0, |bounds| Rect::under(&bounds).area_mm2())
        })
        .collect();
    let moving = in_the_way(&covers, &astray, &meeting_of(&turned));
    let cleared = place(&footprints, &moving, area, settings);
    if !cleared.left_out.is_empty() {
        return arranged(laid, &whole, area, settings);
    }
    let mut moves = turns;
    for spot in &cleared.placed {
        moves[spot.index].translation += spot.offset_mm.extend(0.0);
    }
    Ok(moves)
}

/// The indices of `whole` reaching past `area`.
fn astray_of(whole: &[Mesh], area: PlateArea) -> Vec<usize> {
    let past = |bounds: Aabb| {
        bounds.mins.truncate().cmplt(area.low_mm).any()
            || bounds.maxs.truncate().cmpgt(area.high_mm).any()
    };
    whole
        .iter()
        .enumerate()
        .filter(|(_, mesh)| mesh.aabb().is_some_and(past))
        .map(|(index, _)| index)
        .collect()
}

/// Each pair of `meshes`, by index, that meet.
fn meeting_of(meshes: &[Cow<'_, Mesh>]) -> Vec<[usize; 2]> {
    let bodies: Vec<Body<'_>> = meshes
        .iter()
        .enumerate()
        .map(|(owner, mesh)| Body {
            owner,
            kind: BodyKind::Model,
            mesh,
            bvh: None,
            transform: Transform::default(),
        })
        .collect();
    crossings(&bodies)
        .iter()
        .map(|meeting| meeting.owners)
        .collect()
}

/// How each of `laid`, `whole` with its supports, moves to pack the plate biggest first, a model
/// no slide fits turned; one that finds no room is said and set aside past the plate.
fn arranged(
    laid: &[Clearing<'_>],
    whole: &[Mesh],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Result<Vec<Transform>> {
    let every: Vec<usize> = (0..laid.len()).collect();
    let turns = turns_onto(whole, area, settings, &every);
    let footprints = (laid.iter().zip(&turns))
        .map(|(one, turn)| one.footprint(*turn, settings.cell_mm))
        .collect::<Result<Vec<_>>>()?;
    let arranged = arrange(&footprints, area, settings);
    if let Some(&first) = arranged.left_out.first() {
        tracing::warn!(
            "{} of {} models found no room and stand past the plate, {} among them",
            arranged.left_out.len(),
            laid.len(),
            laid[first].path.display()
        );
    }
    let mut moves = turns;
    for spot in arranged.placed.iter().chain(&arranged.aside) {
        let moved = &mut moves[spot.index];
        *moved = turned_by(*moved, spot.turn);
        moved.translation += spot.offset_mm.extend(0.0);
    }
    Ok(moves)
}

/// The turn about the vertical through its middle that brings each of `whole` named in
/// `only` onto `area` where no slide does, the least that does (ADR 0418); none for the rest.
fn turns_onto(
    whole: &[Mesh],
    area: PlateArea,
    settings: &ArrangeSettings,
    only: &[usize],
) -> Vec<Transform> {
    let mut turns = vec![Transform::default(); whole.len()];
    for &index in only {
        let mesh = &whole[index];
        let Some(bounds) = mesh.aabb() else {
            continue;
        };
        let rect = Rect::under(&bounds);
        let outline = || {
            mesh.vertices
                .iter()
                .map(|vertex| vertex.truncate())
                .collect()
        };
        if let Some(moved) = turned_onto(rect, outline, area, settings) {
            turns[index] = moved;
        }
    }
    turns
}

/// Each of `whole` as `turns` leaves it, borrowed where it was not turned.
fn turned_meshes<'a>(whole: &'a [Mesh], turns: &[Transform]) -> Vec<Cow<'a, Mesh>> {
    whole
        .iter()
        .zip(turns)
        .map(|(mesh, turn)| match *turn == Transform::default() {
            true => Cow::Borrowed(mesh),
            false => Cow::Owned(transform_mesh(mesh, *turn)),
        })
        .collect()
}
