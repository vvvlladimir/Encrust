use core_joint::{JointKind, Joints, Key, Magnets, Pegs};

use core_volume::PartSettings;

use crate::cut::{CutMode, CutTool, Keep};
use crate::i18n::tr;
use crate::panels::Window;
use crate::scene::{Axis, ObjectId, SceneObject};
use crate::status::Status;
use crate::ui::{
    Segment, Segmented, busy, count_row, describe, hint, icon, icon_toggle, nested, number_row,
    primary_button, secondary_button, section, switch,
};

mod line;

/// The most fixings one piece of a cut face takes.
const MAX_PER_PIECE: u32 = 6;

/// Millimetres per point of drag on a clearance.
const CLEARANCE_STEP: f64 = 0.01;

/// Millimetres per point of drag on the position field.
const OFFSET_STEP: f64 = 0.1;

/// Cubic millimetres per point of drag on the smallest part.
const VOLUME_STEP: f64 = 0.1;

/// A plane, a line or the parts, as icons in the card's heading, laid right to left.
pub fn modes(ui: &mut egui::Ui, window: &mut Window) {
    let mode = &mut window.tools.cut.mode;
    for (value, glyph, name) in [
        (CutMode::Parts, icon::PARTS, tr!("cut-mode-parts")),
        (CutMode::Line, icon::CUT_LINE, tr!("cut-mode-line")),
        (CutMode::Plane, icon::PLANES, tr!("cut-mode-plane")),
    ] {
        if icon_toggle(ui, glyph, &name, *mode == value).clicked() {
            *mode = value;
        }
    }
}

/// Where the plane or the line cuts the selected model and what to do with the halves, or how
/// it splits into its parts. The section slider is a view of its own, neither moved by the
/// plane nor moving it.
pub fn ui(ui: &mut egui::Ui, window: &mut Window) {
    let mode = window.tools.cut.mode;
    let selected = window.doc.scene.selected();
    let Some((id, object)) = selected.and_then(|id| Some((id, window.doc.scene.get(id)?))) else {
        let title = match mode {
            CutMode::Plane => tr!("cut-plane"),
            CutMode::Line => tr!("cut-line"),
            CutMode::Parts => tr!("cut-parts"),
        };
        section(ui, &title, None, |ui| hint(ui, &tr!("cut-select-model")));
        return;
    };
    match mode {
        CutMode::Plane => {
            window.tools.cut.centre_on(id, object);
            section(ui, &tr!("cut-plane"), None, |ui| plane(ui, window, id));
        }
        CutMode::Line => {
            let cut = &mut window.tools.cut;
            section(ui, &tr!("cut-line"), None, |ui| {
                line::drawing(ui, cut, object)
            });
            if cut.line.is_on(object) && cut.line.is_closed() {
                let settings = &mut cut.state.line;
                section(ui, &tr!("cut-line-shape"), None, |ui| {
                    line::shape(ui, settings)
                });
            }
        }
        CutMode::Parts => {
            section(ui, &tr!("cut-parts"), None, |ui| {
                mark(ui, &mut window.tools.cut, Some(object));
                smallest(ui, &mut window.tools.cut.state.parts);
            });
            return;
        }
    }
    section(ui, &tr!("cut-afterwards"), None, |ui| {
        afterwards(ui, window)
    });
}

/// The axis the plane cuts across and where along it, measured from the plate or the centre.
fn plane(ui: &mut egui::Ui, window: &mut Window, id: ObjectId) {
    let axes: Vec<Segment<'_, Axis>> = Axis::ALL
        .iter()
        .map(|axis| Segment::new(*axis, axis.label()))
        .collect();
    let width = ui.available_width();
    let mut axis = window.tools.cut.state.axis;
    Segmented::new(&axes).width(width).show(ui, &mut axis);
    if axis != window.tools.cut.state.axis
        && let Some(object) = window.doc.scene.get(id)
    {
        window.tools.cut.set_axis(axis, object);
    }

    let plate = &window.doc.plate;
    let across = plate.x_mm.max(plate.y_mm);
    let (label, range) = match window.tools.cut.state.axis {
        Axis::Z => (tr!("cut-height"), 0.0..=plate.z_mm),
        Axis::X | Axis::Y => (tr!("cut-offset"), -across..=across),
    };
    number_row(
        ui,
        &label,
        &mut window.tools.cut.state.height_mm,
        &tr!("unit-mm"),
        OFFSET_STEP,
        range,
        2,
    );
    let from = match window.tools.cut.state.axis {
        Axis::Z => tr!("cut-measured-from-plate"),
        Axis::X | Axis::Y => tr!("cut-measured-from-centre"),
    };
    describe(ui, &from);
}

/// What is kept of the halves, whether they lie flat, and the joints between them.
fn afterwards(ui: &mut egui::Ui, window: &mut Window) {
    let along_line = window.tools.cut.mode == CutMode::Line;
    let keeps: Vec<Segment<'_, Keep>> = Keep::ALL
        .iter()
        .map(|keep| Segment::new(*keep, keep_label(*keep, along_line)))
        .collect();
    let width = ui.available_width();
    Segmented::new(&keeps)
        .width(width)
        .show(ui, &mut window.tools.cut.state.keep);
    switch(ui, &mut window.tools.cut.lay_flat, &tr!("cut-lay-flat"));
    describe(ui, &tr!("cut-lay-flat-note"));
    let both = window.tools.cut.state.keep == Keep::Both;
    joints(ui, &mut window.tools.cut.state.joints, both);
}

/// Where marking a part stands on the selected model.
#[derive(Clone, Copy)]
enum Marking {
    Waiting,
    Marked,
    Unmarked,
}

/// Mark a part, which waits for a click on the model; once one is marked, the same button
/// takes the mark away.
fn mark(ui: &mut egui::Ui, cut: &mut CutTool, object: Option<&SceneObject>) {
    let marking = match (
        cut.picking_part,
        object.and_then(|object| cut.marked_on(object)),
    ) {
        (true, _) => Marking::Waiting,
        (false, Some(_)) => Marking::Marked,
        (false, None) => Marking::Unmarked,
    };
    let label = match marking {
        Marking::Waiting => tr!("cut-parts-click"),
        Marking::Marked => tr!("cut-parts-unmark"),
        Marking::Unmarked => tr!("cut-parts-mark"),
    };
    if secondary_button(ui, icon::SELECT, &label).clicked() {
        match marking {
            Marking::Waiting => cut.picking_part = false,
            Marking::Marked => cut.unmark_part(),
            Marking::Unmarked => cut.picking_part = true,
        }
    }
    describe(ui, &tr!("cut-parts-mark-note"));
}

/// The size below which a piece Split into its parts finds is a scrap.
fn smallest(ui: &mut egui::Ui, parts: &mut PartSettings) {
    number_row(
        ui,
        &tr!("cut-parts-smallest"),
        &mut parts.smallest_mm3,
        &tr!("unit-mm3"),
        VOLUME_STEP,
        0.0..=1000.0,
        1,
    );
    describe(ui, &tr!("cut-parts-smallest-note"));
}

/// Which halves stay, as the segmented choice names it: a line's are the part it cuts off and
/// the rest.
fn keep_label(keep: Keep, along_line: bool) -> String {
    match (keep, along_line) {
        (Keep::Both, _) => tr!("cut-keep-both"),
        (Keep::Below, false) => tr!("cut-keep-lower"),
        (Keep::Above, false) => tr!("cut-keep-upper"),
        (Keep::Below, true) => tr!("cut-keep-rest"),
        (Keep::Above, true) => tr!("cut-keep-part"),
    }
}

/// How the halves are joined, and the numbers of the kind chosen. A half kept alone has
/// nothing to be joined to.
fn joints(ui: &mut egui::Ui, joints: &mut Joints, both: bool) {
    let mut on = joints.kind.is_some();
    let flipped = ui
        .add_enabled_ui(both, |ui| switch(ui, &mut on, &tr!("cut-joints")).changed())
        .inner;
    if flipped {
        joints.kind = on.then_some(JointKind::Dowels);
    }
    let Some(mut kind) = joints.kind.filter(|_| both) else {
        describe(ui, &tr!("cut-joints-note"));
        return;
    };
    nested(ui, |ui| {
        let kinds: Vec<Segment<'_, JointKind>> = JointKind::ALL
            .iter()
            .map(|kind| Segment::new(*kind, kind_label(*kind)))
            .collect();
        let width = ui.available_width();
        Segmented::new(&kinds).width(width).show(ui, &mut kind);
        joints.kind = Some(kind);
        describe(ui, &kind_note(kind));
        match kind {
            JointKind::Pins | JointKind::Dowels => pegs(ui, &mut joints.pegs),
            JointKind::Magnets => magnets(ui, &mut joints.magnets),
            JointKind::Key => key(ui, &mut joints.key),
        }
    });
}

fn kind_label(kind: JointKind) -> String {
    match kind {
        JointKind::Pins => tr!("cut-joint-pins"),
        JointKind::Dowels => tr!("cut-joint-dowels"),
        JointKind::Magnets => tr!("cut-joint-magnets"),
        JointKind::Key => tr!("cut-joint-key"),
    }
}

fn kind_note(kind: JointKind) -> String {
    match kind {
        JointKind::Pins => tr!("cut-joint-pins-note"),
        JointKind::Dowels => tr!("cut-joint-dowels-note"),
        JointKind::Magnets => tr!("cut-joint-magnets-note"),
        JointKind::Key => tr!("cut-joint-key-note"),
    }
}

fn per_piece(ui: &mut egui::Ui, count: &mut u32) {
    count_row(ui, &tr!("cut-per-piece"), count, "", 0.1, 1..=MAX_PER_PIECE);
}

fn millimetres(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) {
    number_row(ui, label, value, &tr!("unit-mm"), OFFSET_STEP, range, 1);
}

fn clearance(ui: &mut egui::Ui, value: &mut f32) {
    number_row(
        ui,
        &tr!("cut-clearance"),
        value,
        &tr!("unit-mm"),
        CLEARANCE_STEP,
        0.0..=1.0,
        2,
    );
}

fn pegs(ui: &mut egui::Ui, pegs: &mut Pegs) {
    per_piece(ui, &mut pegs.per_piece);
    switch(ui, &mut pegs.auto_size, &tr!("cut-auto-size"));
    if pegs.auto_size {
        describe(ui, &tr!("cut-auto-size-note"));
    } else {
        millimetres(ui, &tr!("cut-diameter"), &mut pegs.diameter_mm, 1.0..=20.0);
        millimetres(ui, &tr!("cut-length"), &mut pegs.length_mm, 1.0..=30.0);
    }
    clearance(ui, &mut pegs.clearance_mm);
    switch(ui, &mut pegs.keyed, &tr!("cut-keyed"));
    describe(ui, &tr!("cut-keyed-note"));
}

fn magnets(ui: &mut egui::Ui, magnets: &mut Magnets) {
    per_piece(ui, &mut magnets.per_piece);
    millimetres(
        ui,
        &tr!("cut-diameter"),
        &mut magnets.diameter_mm,
        1.0..=30.0,
    );
    millimetres(
        ui,
        &tr!("cut-thickness"),
        &mut magnets.thickness_mm,
        0.5..=20.0,
    );
    clearance(ui, &mut magnets.clearance_mm);
}

fn key(ui: &mut egui::Ui, key: &mut Key) {
    millimetres(ui, &tr!("cut-width"), &mut key.width_mm, 0.4..=10.0);
    millimetres(ui, &tr!("cut-height"), &mut key.height_mm, 0.5..=10.0);
    clearance(ui, &mut key.clearance_mm);
}

/// Cutting the selected model along the plane or the line, or splitting it into its parts.
pub fn action(ui: &mut egui::Ui, window: &mut Window) {
    if window.tools.cut.is_busy() {
        let step = window
            .tools
            .cut
            .counted()
            .map(|counted| (counted.label(), counted.share));
        let step = step.as_ref().map(|(label, share)| (label.as_str(), *share));
        if busy(ui, &tr!("cut-cutting"), step, true) {
            window.tools.cut.cancel(&mut window.machine.status);
        }
        return;
    }
    let picked = window.doc.scene.selected();
    let cut = &mut window.tools.cut;
    let (label, why_not) = match cut.mode {
        CutMode::Parts => (tr!("cut-split"), None),
        CutMode::Plane => (tr!("cut-cut"), None),
        CutMode::Line => {
            let object = picked.and_then(|id| window.doc.scene.get(id));
            let ready = object.and_then(|object| cut.line.cut_line(object, &cut.state.line));
            (
                tr!("cut-cut"),
                ready.is_none().then(|| tr!("cut-line-unfinished")),
            )
        }
    };
    let enabled = picked.is_some() && why_not.is_none();
    let pressed = primary_button(ui, &label, enabled);
    let pressed = match why_not {
        Some(why) => pressed.on_disabled_hover_text(why),
        None => pressed.on_hover_text(tr!("cut-replaces")),
    };
    let Some(id) = picked.filter(|_| pressed.clicked()) else {
        return;
    };
    let scene = &window.doc.scene;
    let started = match cut.mode {
        CutMode::Plane => cut.start(scene, id),
        CutMode::Line => cut.start_line(scene, id),
        CutMode::Parts => cut.start_split(scene, id),
    };
    if let Err(error) = started {
        window.machine.status = Status::Error(error.to_string());
    }
}
