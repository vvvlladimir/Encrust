//! Where the window would stand what the command line lays: each import on free room, copies
//! beside their model, and what a printer's plate no longer holds back on it (ADR 0489).

use std::path::PathBuf;

use anyhow::{Context, Result};
use core_document::{area_of, landing_mm};
use core_edit::{Edit, ObjectId, Room};
use printer_profiles::{Catalogue, PrinterProfile, STANDARD_PRINTER};

use super::Shaping;
use super::document::{Staging, said};
use super::finished::usable_area;
use crate::pipeline::Watch;
use crate::placing::PlacingArgs;

/// The usable area of `printer`, the standard printer's standing in where none is named, as the
/// window stands models on it, its clearance apart.
pub(crate) fn room_of(printer: Option<&PrinterProfile>) -> Result<Room> {
    let Some(printer) = printer else {
        let catalogue = Catalogue::bundled().context("reading the shipped printers")?;
        let (low_mm, plate_mm) = usable_area(&catalogue.printer(STANDARD_PRINTER)?.profile);
        return Ok(Room::stand_in(low_mm, plate_mm));
    };
    let (low_mm, plate_mm) = usable_area(printer);
    Ok(Room::of(low_mm, plate_mm))
}

/// Each of `entries` objects in turn stood over the middle of the usable area, then on the free
/// room nearest there among those landed before, as the window opens one model after another.
pub(super) fn landed(
    staging: &mut Staging,
    entries: &[(PathBuf, Shaping)],
    printer: Option<&PrinterProfile>,
    watch: &Watch,
) -> Result<()> {
    let room = room_of(printer)?;
    let area = area_of(&room);
    let mut unplaced: Vec<ObjectId> = (0..entries.len())
        .flat_map(|entry| staging.models_of(entry))
        .collect();
    for (entry, (_, shaping)) in entries.iter().enumerate() {
        let objects = staging.models_of(entry);
        // A turn to fit would be read by the pose or the size the flags give after it.
        let transform = &shaping.import.transform;
        let posed = transform.rotate.is_some() || transform.scale.is_some() || transform.orient;
        let room = Room {
            stand_in: room.stand_in || posed,
            ..room
        };
        unplaced.retain(|id| !objects.contains(id));
        for &object in &objects {
            let bounds = (staging.mesh(object).and_then(|mesh| mesh.aabb()))
                .context("mesh has no vertices")?;
            let by_mm = landing_mm(&bounds, area);
            let edit = Edit::Move { object, by_mm };
            staging.apply(&edit, object, watch.stop).map_err(said)?;
        }
        let stood: Vec<_> = (objects.iter())
            .map(|&object| (object, staging.transform(object)))
            .collect();
        make_room(staging, (objects, unplaced.clone()), room, watch)?;
        for (object, before) in stood {
            staging.note_turned(object, before);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_printer_named_the_standard_plate_stands_in_as_in_the_window() {
        let catalogue = Catalogue::bundled().expect("the shipped printers read");
        let standard = &catalogue
            .printer(STANDARD_PRINTER)
            .expect("it ships")
            .profile;

        let named = room_of(Some(standard)).expect("a named printer has room");
        let unnamed = room_of(None).expect("the standard printer stands in");

        assert!(
            !named.stand_in,
            "a named printer's plate counts what is past it"
        );
        assert!(
            unnamed.stand_in,
            "with none named, nothing counts as past the plate"
        );
        assert_eq!(
            unnamed.plate_mm, named.plate_mm,
            "the stand-in is the standard plate"
        );
    }
}
