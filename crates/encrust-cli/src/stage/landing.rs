//! Where the window would stand what the command line lays: each import on free room, copies
//! beside their model, and what a printer's plate no longer holds back on it (ADR 0489).

use anyhow::{Context, Result};
use core_document::area_of;
use core_edit::{Edit, ObjectId, Room};
use core_geometry::{center_over_area, drop_to_plate};
use printer_profiles::{Catalogue, PrinterProfile, STANDARD_PRINTER};

use super::document::{Staging, said};
use super::finished::usable_area;
use crate::pipeline::Watch;
use crate::placing::PlacingArgs;

/// The usable area of `printer`, the standard printer's where none is named, as the window
/// stands models on it, its clearance apart.
pub(super) fn room_of(printer: Option<&PrinterProfile>) -> Result<Room> {
    let standard;
    let printer = match printer {
        Some(printer) => printer,
        None => {
            let catalogue = Catalogue::bundled().context("reading the shipped printers")?;
            standard = catalogue.printer(STANDARD_PRINTER)?.profile.clone();
            &standard
        }
    };
    let (low_mm, plate_mm) = usable_area(printer);
    Ok(Room::of(low_mm, plate_mm))
}

/// Each of `entries` objects in turn stood over the middle of the usable area, then on the free
/// room nearest there among those landed before, as the window opens one model after another.
pub(super) fn landed(
    staging: &mut Staging,
    entries: usize,
    printer: Option<&PrinterProfile>,
    watch: &Watch,
) -> Result<()> {
    let room = room_of(printer)?;
    let area = area_of(&room);
    let mut unplaced: Vec<ObjectId> = (0..entries)
        .flat_map(|entry| staging.targets(entry))
        .collect();
    for entry in 0..entries {
        let objects = staging.targets(entry);
        unplaced.retain(|id| !objects.contains(id));
        for &object in &objects {
            let bounds = (staging.mesh(object).and_then(|mesh| mesh.aabb()))
                .context("mesh has no vertices")?;
            let by_mm =
                center_over_area(&bounds, area.low_mm, area.high_mm) + drop_to_plate(&bounds);
            let edit = Edit::Move { object, by_mm };
            staging.apply(&edit, object, watch.stop).map_err(said)?;
        }
        make_room(staging, (objects, unplaced.clone()), room, watch)?;
    }
    Ok(())
}

/// What stands past `printer`'s usable area brought back onto it, the rest left, as the window
/// does when the printer changes.
pub(super) fn onto_the_plate(
    staging: &mut Staging,
    printer: Option<&PrinterProfile>,
    watch: &Watch,
) -> Result<()> {
    let room = room_of(printer)?;
    let Some(&first) = staging.on_plate().first() else {
        return Ok(());
    };
    let edit = Edit::OntoThePlate { room };
    staging.apply(&edit, first, watch.stop).map_err(said)?;
    Ok(())
}

/// Of each of `objects`, the copies, mirrored copy and grid `placing` asks, each beside it and
/// then on the free room nearest, as the window's Duplicate, mirrored copy and Array make them.
pub(super) fn copied(
    staging: &mut Staging,
    (objects, placing): (&[ObjectId], &PlacingArgs),
    printer: Option<&PrinterProfile>,
    watch: &Watch,
) -> Result<()> {
    let room = room_of(printer)?;
    for &object in objects {
        let copies = (0..placing.copies.unwrap_or(0)).map(|_| None);
        let mirrored = placing.mirror_copy.map(|axis| Some(axis.into()));
        let mut edits: Vec<Edit> = (copies.chain(mirrored))
            .map(|mirror| Edit::Copy {
                object,
                mirror,
                room,
            })
            .collect();
        if let Some((columns, rows)) = placing.array {
            edits.push(Edit::Array {
                object,
                columns,
                rows,
                room,
            });
        }
        for edit in &edits {
            staging.apply(edit, object, watch.stop).map_err(said)?;
        }
    }
    Ok(())
}

fn make_room(
    staging: &mut Staging,
    (objects, unplaced): (Vec<ObjectId>, Vec<ObjectId>),
    room: Room,
    watch: &Watch,
) -> Result<()> {
    let Some(&first) = objects.first() else {
        return Ok(());
    };
    let edit = Edit::MakeRoom {
        objects,
        unplaced,
        room,
    };
    staging.apply(&edit, first, watch.stop).map_err(said)?;
    Ok(())
}
