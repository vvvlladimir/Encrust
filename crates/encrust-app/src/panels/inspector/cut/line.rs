//! The Cut tool's Line mode: what a point of the line is caught by, the line drawn so far, and
//! what a closed line cuts along.

use core_engine::project::LineSettings;

use crate::cut::{CutTool, Preview};
use crate::i18n::tr;
use crate::measure::Snap;
use crate::scene::SceneObject;
use crate::ui::{
    Segment, Segmented, describe, hint, icon, number_row, readings, secondary_button, switch,
};

/// Percent per point of drag on the dome.
const BULGE_STEP: f64 = 1.0;

/// What a click is caught by, how far the line has got on `object`, and taking it back.
pub fn drawing(ui: &mut egui::Ui, cut: &mut CutTool, object: &SceneObject) {
    snap(ui, &mut cut.snap);
    let count = cut.line.points_on(object).len();
    if count == 0 {
        hint(ui, &tr!("cut-line-empty"));
        return;
    }
    let shape = match cut.line.is_closed() {
        true => tr!("cut-line-closed"),
        false => tr!("cut-line-open"),
    };
    readings(
        ui,
        &[
            (tr!("cut-line-points"), count.to_string()),
            (tr!("cut-line-shape"), shape),
        ],
    );
    if let Some(Preview::Refused(why)) = cut.line.shown(object) {
        hint(ui, why);
    }
    if !cut.line.is_closed() {
        describe(ui, &tr!("cut-line-knife-note"));
    }
    if secondary_button(ui, icon::UNDO, &tr!("cut-line-take-back")).clicked() {
        cut.line.take_back();
    }
    if secondary_button(ui, icon::CANCEL, &tr!("cut-line-clear")).clicked() {
        cut.line.clear();
    }
}

/// What a point snaps to; Alt shows Free for as long as it is held, as Measure's does.
fn snap(ui: &mut egui::Ui, chosen: &mut Snap) {
    let snaps = [
        Segment::new(Snap::Corner, tr!("cut-snap-corner")),
        Segment::new(Snap::Edge, tr!("cut-snap-edge")),
        Segment::new(Snap::Free, tr!("cut-snap-free")),
    ];
    let alt = ui.input(|input| input.modifiers.alt);
    let mut shown = if alt { Snap::Free } else { *chosen };
    let width = ui.available_width();
    if Segmented::new(&snaps).width(width).show(ui, &mut shown) && !alt {
        *chosen = shown;
    }
    describe(ui, &tr!("cut-snap-note"));
}

/// Whether a closed line cuts across a film spanned over it or straight through, and how the
/// film domes.
pub fn shape(ui: &mut egui::Ui, line: &mut LineSettings) {
    let shapes = [
        Segment::new(false, tr!("cut-line-film")),
        Segment::new(true, tr!("cut-line-through")),
    ];
    let width = ui.available_width();
    Segmented::new(&shapes)
        .width(width)
        .show(ui, &mut line.through);
    if line.through {
        describe(ui, &tr!("cut-line-through-note"));
        return;
    }
    describe(ui, &tr!("cut-line-film-note"));
    let mut percent = line.bulge * 100.0;
    if number_row(
        ui,
        &tr!("cut-line-bulge"),
        &mut percent,
        "%",
        BULGE_STEP,
        0.0..=100.0,
        0,
    ) {
        line.bulge = percent / 100.0;
    }
    switch(ui, &mut line.flipped, &tr!("cut-line-flipped"));
    describe(ui, &tr!("cut-line-flipped-note"));
}
