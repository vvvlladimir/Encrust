use core_volume::PartSettings;

use crate::cut::{CutMode, CutTool, Keep, THROUGH_POINTS};
use crate::i18n::tr;
use crate::job::FitRead;
use crate::panels::Window;
use crate::scene::{Axis, ObjectId, Scene, SceneObject};
use crate::status::Status;
use crate::ui::{
    FlowButton, Segment, Segmented, describe, flow_buttons, hint, icon, icon_toggle, number_row,
    primary_button, section, switch, toggle_button,
};

mod joint;
mod line;
mod parts;

/// Millimetres per point of drag on the position field.
const OFFSET_STEP: f64 = 0.1;

/// Degrees per point of drag on a tilt field.
const TILT_STEP: f64 = 0.5;

/// The furthest the plane tilts off square to its axis either way, degrees: at 90 it would
/// lie along the axis it is measured on.
const TILT_MAX_DEG: f32 = 89.0;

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
            let place = (&window.doc.scene, &window.doc.plate);
            let status = &mut window.machine.status;
            parts::ui(ui, &mut window.tools.cut, place, object, status);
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
    tilt(ui, &mut window.tools.cut);
}

/// The plane's tilt about the two other axes, and the button that picks a plane through
/// three points on the model instead.
fn tilt(ui: &mut egui::Ui, cut: &mut CutTool) {
    let others = cut.state.axis.others();
    for (about, tilt_deg) in others.iter().zip(&mut cut.state.tilt_deg) {
        number_row(
            ui,
            &tr!("cut-tilt", axis = about.label()),
            tilt_deg,
            &tr!("unit-deg"),
            TILT_STEP,
            -TILT_MAX_DEG..=TILT_MAX_DEG,
            1,
        );
    }
    describe(ui, &tr!("cut-tilt-note"));
    let label = match &cut.through {
        Some(points) => tr!("cut-through-picking", left = THROUGH_POINTS - points.len()),
        None => tr!("cut-through"),
    };
    if toggle_button(ui, icon::SELECT, &label, cut.through.is_some()).clicked() {
        cut.toggle_through();
    }
    describe(ui, &tr!("cut-through-note"));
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
    let scene = &window.doc.scene;
    let object = scene.selected().and_then(|id| scene.get(id));
    joint::joints(ui, &mut window.tools.cut, object);
}

/// Where marking a part stands on the selected model.
#[derive(Clone, Copy)]
enum Marking {
    Waiting,
    Marked,
    Unmarked,
}

/// Mark a part and Split side by side. Marking waits for a click on the model; once a part
/// is marked, the same button takes the mark away.
fn mark_and_split(
    ui: &mut egui::Ui,
    cut: &mut CutTool,
    (scene, object): (&Scene, &SceneObject),
    status: &mut Status,
) {
    let marking = match (cut.picking_part, cut.marked_on(object)) {
        (true, _) => Marking::Waiting,
        (false, Some(_)) => Marking::Marked,
        (false, None) => Marking::Unmarked,
    };
    let label = match marking {
        Marking::Waiting => tr!("cut-parts-click"),
        Marking::Marked => tr!("cut-parts-unmark"),
        Marking::Unmarked => tr!("cut-parts-mark"),
    };
    let split = tr!("cut-split");
    let buttons = [
        FlowButton {
            glyph: icon::SELECT,
            text: &label,
            tip: &label,
            lead: false,
        },
        FlowButton {
            glyph: icon::PARTS,
            text: &split,
            tip: &split,
            lead: false,
        },
    ];
    match flow_buttons(ui, true, &buttons) {
        Some(0) => match marking {
            Marking::Waiting => cut.picking_part = false,
            Marking::Marked => cut.unmark_part(),
            Marking::Unmarked => cut.picking_part = true,
        },
        Some(_) => {
            if let Err(error) = cut.start_split(scene, object.id) {
                *status = Status::Error(error.to_string());
            }
        }
        None => {}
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

/// Cutting the selected model along the plane or the line, or splitting it into its parts.
pub fn action(ui: &mut egui::Ui, window: &mut Window) {
    let picked = window.doc.scene.selected();
    let object = picked.and_then(|id| window.doc.scene.get(id));
    let cut = &mut window.tools.cut;
    let (label, why_not) = match cut.mode {
        CutMode::Parts if paints(cut, object) => {
            paint(ui, window);
            return;
        }
        CutMode::Parts => parts_label(cut, object),
        CutMode::Plane => (tr!("cut-cut"), None),
        CutMode::Line => {
            let ready = object.and_then(|object| cut.line.cut_line(object, &cut.state.line));
            (
                tr!("cut-cut"),
                ready.is_none().then(|| tr!("cut-line-unfinished")),
            )
        }
    };
    let why_not = match cut.is_busy() {
        true => Some(tr!("cut-cutting")),
        false => why_not,
    };
    let enabled = picked.is_some() && why_not.is_none();
    let plain = cut.fit().is_some_and(FitRead::is_plain);
    let pressed = primary_button(ui, &label, enabled);
    let pressed = match why_not {
        Some(why) => pressed.on_disabled_hover_text(why),
        None if plain => pressed.on_hover_text(tr!("cut-without-joint")),
        None => pressed.on_hover_text(tr!("cut-replaces")),
    };
    let Some(id) = picked.filter(|_| pressed.clicked()) else {
        return;
    };
    if let Err(error) = start(cut, &window.doc.scene, id) {
        window.machine.status = Status::Error(error.to_string());
    }
}

/// The Parts mode's button: how many parts it cuts into, and why it cannot yet.
fn parts_label(cut: &CutTool, object: Option<&SceneObject>) -> (String, Option<String>) {
    let levelling = object.is_some_and(|object| cut.parts.is_painting(object));
    let painted = object.and_then(|object| cut.parts.painting(object));
    let count = painted.map_or(0, |painting| {
        painting.count() + cut.parts.cuts.drawn_count()
    });
    let why = match painted.filter(|_| !levelling) {
        None => Some(tr!("cut-parts-unpainted")),
        Some(_) if cut.parts.cuts.is_empty() => Some(tr!("cut-parts-no-cuts")),
        Some(painting) if cut.parts.cuts.is_settling(painting.painted()) => {
            Some(tr!("cut-parts-settling"))
        }
        Some(_) => None,
    };
    (tr!("cut-parts-cut-all", count = count), why)
}

/// Starts the cut of the mode set on `id`.
fn start(cut: &mut CutTool, scene: &Scene, id: ObjectId) -> anyhow::Result<()> {
    match cut.mode {
        CutMode::Plane => cut.start(scene, id),
        CutMode::Line => cut.start_line(scene, id),
        CutMode::Parts => {
            let joints = cut.joints();
            cut.parts.ask_start(scene, id, joints)
        }
    }
}

/// Whether the foot paints the model rather than cuts it: no painting of it stands.
fn paints(cut: &CutTool, object: Option<&SceneObject>) -> bool {
    object.is_some_and(|object| cut.parts.painting(object).is_none())
}

/// Painting the selected model into parts at the precision set.
fn paint(ui: &mut egui::Ui, window: &mut Window) {
    let scene = &window.doc.scene;
    let Some(object) = scene.selected().and_then(|id| scene.get(id)) else {
        return;
    };
    let cut = &mut window.tools.cut;
    let why_not = match cut.parts.refused(object) {
        _ if cut.is_busy() => Some(tr!("cut-cutting")),
        Some(why) => Some(why.to_owned()),
        None => (cut.parts.is_painting(object)).then(|| tr!("cut-parts-unpainted")),
    };
    let pressed = primary_button(ui, &tr!("cut-parts-paint"), why_not.is_none());
    if pressed.clicked() {
        cut.parts.start_painting(object, cut.state.precision);
    }
    if let Some(why) = why_not {
        pressed.on_disabled_hover_text(why);
    }
}
