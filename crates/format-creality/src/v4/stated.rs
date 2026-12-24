//! The resin a version 4 file was printed with, past its exposure: the header's motion and
//! light, and what only the layers' own motion blocks hold (`docs/formats/creality.md`).

use core_format::{
    ChituPeel, FormatError, LayerEntry, PrinterTuning, ReadSeek, Reads, stated_pwm,
    stated_rests_by_block, stated_speed_mm_min,
};

use super::blocks::LAYER_BLOCK_BYTES;

/// Where the slicer block states the transition layers.
const TRANSITION_LAYERS: u64 = 0x40;

/// What the header and the print parameters state, and where the slicer block is.
pub(super) struct Header {
    pub stated: PrinterTuning,
    /// The normal layers' light, then the bottom ones'.
    pub light_pwm: [u16; 2],
    pub slicer_info: u64,
    pub bottom_layers: u32,
}

/// One layer's motion block, distances in mm, speeds in mm/min, rests in s.
#[derive(Clone, Copy)]
struct Motion {
    lift: [f32; 2],
    second_lift: [f32; 2],
    retract_speed: f32,
    second_retract: [f32; 2],
    rests_s: [f32; 3],
}

/// The whole tuning: the first layer's motion is the bottom block's, the first one's past it
/// every other layer's; what a block leaves at zero stays the header's.
pub(super) fn read_stated<S: ReadSeek>(
    reads: &mut Reads<S>,
    header: &Header,
    layers: &[LayerEntry],
) -> Result<PrinterTuning, FormatError> {
    let transition_layers = match header.slicer_info {
        0 => None,
        at => {
            reads.seek_to(at + TRANSITION_LAYERS)?;
            u16::try_from(reads.u32_le()?).ok()
        }
    };
    let [light_pwm, bottom_light_pwm] = header.light_pwm.map(stated_pwm);
    let stated = PrinterTuning {
        light_pwm,
        bottom_light_pwm,
        transition_layers,
        ..header.stated.clone()
    };
    let past_bottom = (header.bottom_layers as usize).min(layers.len().saturating_sub(1));
    let (Some(first), Some(normal)) = (layers.first(), layers.get(past_bottom)) else {
        return Ok(stated);
    };
    let bottom = read_motion(reads, first)?;
    let normal = read_motion(reads, normal)?;
    Ok(with_motion(&stated, bottom, normal))
}

fn read_motion<S: ReadSeek>(
    reads: &mut Reads<S>,
    layer: &LayerEntry,
) -> Result<Motion, FormatError> {
    reads.seek_to(layer.offset - u64::from(LAYER_BLOCK_BYTES))?;
    let mut block = [0.0; 10];
    for value in &mut block {
        *value = reads.f32_le()?;
    }
    let [
        lift,
        lift_speed,
        second_lift,
        second_lift_speed,
        retract_speed,
        second_retract,
        second_retract_speed,
        rests_s @ ..,
    ] = block;
    Ok(Motion {
        lift: [lift, lift_speed],
        second_lift: [second_lift, second_lift_speed],
        retract_speed,
        second_retract: [second_retract, second_retract_speed],
        rests_s,
    })
}

fn with_motion(stated: &PrinterTuning, bottom: Motion, normal: Motion) -> PrinterTuning {
    let [bottom_second_mm, bottom_second_speed] = bottom.second_lift;
    let [second_mm, second_speed] = normal.second_lift;
    let [second_retract_mm, second_retract_speed] = normal.second_retract;
    let peel = ChituPeel {
        bottom_lift_total_mm: bottom.lift[0] + bottom_second_mm,
        lift_total_mm: normal.lift[0] + second_mm,
        second_stage: [
            bottom_second_mm,
            bottom_second_speed,
            second_mm,
            second_speed,
            second_retract_mm,
            second_retract_speed,
        ],
        bottom_retract: bottom.second_retract,
    }
    .stated();
    PrinterTuning {
        bottom_lift_distance_mm: peel
            .bottom_lift_distance_mm
            .or(stated.bottom_lift_distance_mm),
        lift_distance_mm: peel.lift_distance_mm.or(stated.lift_distance_mm),
        retract_distance_mm: peel.retract_distance_mm.or(stated.retract_distance_mm),
        second_stage: peel.second_stage,
        bottom_lift_speed_mm_min: stated_speed_mm_min(bottom.lift[1])
            .or(stated.bottom_lift_speed_mm_min),
        lift_speed_mm_min: stated_speed_mm_min(normal.lift[1]).or(stated.lift_speed_mm_min),
        retract_speed_mm_min: stated_speed_mm_min(normal.retract_speed)
            .or(stated.retract_speed_mm_min),
        bottom_retract_speed_mm_min: stated_speed_mm_min(bottom.retract_speed),
        waits: stated_rests_by_block(bottom.rests_s, normal.rests_s),
        ..stated.clone()
    }
}
