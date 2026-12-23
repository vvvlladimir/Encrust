use core_geometry::Scalar;
use core_slicer::SliceSettings;
use egui::{Align, Layout};

use crate::i18n::tr;
use crate::panels::Window;
use crate::pick::Shown;
use crate::preview::Preview;
use crate::shortcuts::{self, Action};
use crate::ui::{icon, icon_button, icon_toggle, is_short, mode_column, small_screen, theme};
use crate::workspace::{Mode, Section};

mod playback;
mod reading;
mod track;
use crate::ui::theme::layout::section::GAP;
pub use playback::{animate, animate_section};
pub(crate) use playback::{height_range, play, step};
use reading::Reading;
use track::track;

/// How many layers a second the play button steps through. Fast enough to read the shape
/// of a print, slow enough to see a layer.
const PLAY_LAYERS_PER_S: f32 = 30.0;

/// Where the viewport cuts the plate's contents, plate millimetres, or `None` for the whole
/// model. Preview always cuts at its layer; Prepare only once the strip leaves the top.
pub fn cut_height(mode: Mode, section: &Section, preview: &Preview) -> Option<Scalar> {
    match mode {
        Mode::Preview => preview.section_z(),
        Mode::Prepare => section.height_mm,
    }
}

/// Where the viewport cuts away what stands below, plate millimetres, or `None`. The floor
/// never passes the top cut: Preview keeps at least the layer shown.
pub fn floor_height(mode: Mode, section: &Section, preview: &Preview) -> Option<Scalar> {
    let floor = section.floor_mm?;
    match mode {
        Mode::Preview if preview.layer_count() == 0 => None,
        Mode::Preview => Some(floor.min(preview.bottom_of(preview.layer())?)),
        Mode::Prepare => Some(section.height_mm.map_or(floor, |top| floor.min(top))),
    }
}

/// The heights the viewport leaves drawn this frame, which is all a click can land on.
pub fn shown(window: &Window) -> Shown {
    let (mode, section, preview) = (*window.mode, &window.view.section, &window.machine.preview);
    Shown {
        floor_mm: floor_height(mode, section, preview),
        top_mm: cut_height(mode, section, preview),
    }
}

/// The strip down the stage's right edge, in every view: view, cut, layer steps, the track
/// and play. See `docs/decisions/0217`, `0221`.
pub fn ui(ui: &mut egui::Ui, window: &mut Window) {
    let brief = is_short(ui.available_height()) || small_screen(ui.ctx());
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.y = theme::ICON_GAP;
        ui.add_space(theme::TOOLBAR_PAD);
        views(ui, window);
        ui.add_space(GAP);
        let readout = Reading::of(window);
        if let Some(layer) = readout.show(ui, brief) {
            go_to_layer(window, layer);
        }
        ui.add_space(GAP);
        let movable = readout.at.is_some();
        ui.add_enabled_ui(movable, |ui| step_button(ui, window, 1));
        let below = 2.0 * theme::ICON_SIZE + GAP + 3.0 * ui.spacing().item_spacing.y;
        let below = below + theme::TOOLBAR_PAD;
        let track_h = (ui.available_height() - below).max(0.0);
        track(ui, window, track_h, &readout);
        ui.add_enabled_ui(movable, |ui| {
            step_button(ui, window, -1);
            ui.add_space(GAP);
            play_button(ui, window);
        });
    });
}

/// The three ways of looking at the plate: the model, the model and its layer side by
/// side, and the layer alone. The two that read the layers are the Preview mode.
fn views(ui: &mut egui::Ui, window: &mut Window) {
    let showing = showing(window);
    let keys = shortcuts::text(Action::View(1));
    let views = [
        (icon::MODEL, tr!("view-model")),
        (icon::SIDE_BY_SIDE, tr!("view-side-by-side")),
        (icon::MASK, tr!("view-mask")),
    ];
    let mut picked = None;
    mode_column(ui, |ui| {
        for (index, (glyph, name)) in views.iter().enumerate() {
            let tooltip = format!("{name}  {keys}");
            if icon_toggle(ui, glyph, &tooltip, index == showing).clicked() {
                picked = Some(index);
            }
        }
    });
    if let Some(index) = picked {
        show_view(window, index);
    }
}

/// Which of the three views is up: the model, the two side by side, or the layer alone.
fn showing(window: &Window) -> usize {
    match (*window.mode, window.view.options.mask_only) {
        (Mode::Prepare, _) => 0,
        (Mode::Preview, false) => 1,
        (Mode::Preview, true) => 2,
    }
}

fn show_view(window: &mut Window, index: usize) {
    *window.mode = if index == 0 {
        Mode::Prepare
    } else {
        Mode::Preview
    };
    window.view.options.mask_only = index == 2;
}

/// Moves `step` views along the three, wrapping round at either end.
pub(crate) fn turn_view(window: &mut Window, step: i8) {
    let index = (showing(window) as i64 + i64::from(step)).rem_euclid(3);
    show_view(window, index as usize);
}

/// A layer up over the track, or a layer down under it.
fn step_button(ui: &mut egui::Ui, window: &mut Window, layers: i64) {
    let glyph = if layers > 0 {
        icon::LAYER_UP
    } else {
        icon::LAYER_DOWN
    };
    if icon_button(ui, glyph, &shortcuts::tooltip(Action::Step(layers))).clicked() {
        step(window, layers);
    }
}

/// Runs the cut up the print, or stops it. Moving the cut back to the top shows the whole
/// model.
fn play_button(ui: &mut egui::Ui, window: &mut Window) {
    let playing = match *window.mode {
        Mode::Preview => window.machine.preview.is_playing(),
        Mode::Prepare => window.view.section.playing,
    };
    let (glyph, tooltip) = if playing {
        (icon::PAUSE, tr!("section-pause"))
    } else {
        (icon::PLAY, shortcuts::tooltip(Action::Play))
    };
    if icon_button(ui, glyph, &tooltip).clicked() {
        play(window);
    }
}

/// Moves the cut to `layer`, counted from one at the plate as the readout counts it.
fn go_to_layer(window: &mut Window, layer: usize) {
    match *window.mode {
        Mode::Preview => {
            let preview = &mut window.machine.preview;
            preview.set_layer(layer.saturating_sub(1));
            preview.set_playing(false);
        }
        Mode::Prepare => {
            let Some(range) = height_range(window.doc) else {
                return;
            };
            let layer_height_mm = window.machine.slicing.layer_height_mm();
            window.view.section.height_mm = height_of_layer(layer, range, layer_height_mm);
            window.view.section.playing = false;
        }
    }
}

/// Where a cut at `layer` stands, `layer` layer heights over the bottom of the range, or
/// `None` from the last layer up, where the whole model is shown.
fn height_of_layer(
    layer: usize,
    (bottom, top): (Scalar, Scalar),
    layer_height_mm: Scalar,
) -> Option<Scalar> {
    if layer >= layers_in((bottom, top), layer_height_mm) {
        return None;
    }
    let height = bottom + layer as Scalar * layer_height_mm;
    (height < top).then_some(height)
}

/// Where a cut at `height` stands `layers` layers on, or `None` at the top.
fn stepped(
    height: Scalar,
    range: (Scalar, Scalar),
    layer_height_mm: Scalar,
    layers: i64,
) -> Option<Scalar> {
    let (layer, _) = layer_at(height, range, layer_height_mm);
    let to = (layer as i64).saturating_add(layers).max(0);
    height_of_layer(to as usize, range, layer_height_mm)
}

/// Which layer from the plate up a cut at `height` is, counted in layers of
/// `layer_height_mm` from the bottom of the range, and how many layers the range holds.
fn layer_at(
    height: Scalar,
    (bottom, top): (Scalar, Scalar),
    layer_height_mm: Scalar,
) -> (usize, usize) {
    let layers = layers_in((bottom, top), layer_height_mm);
    // The top layer may be a sliver, so the top is the last layer rather than the nearest.
    if layers == 0 || height >= top {
        return (layers, layers);
    }
    let layer = ((height - bottom) / layer_height_mm).round().max(0.0) as usize;
    (layer.min(layers), layers)
}

/// How many layers the range holds, counted as the slicer counts them.
fn layers_in((bottom, top): (Scalar, Scalar), layer_height_mm: Scalar) -> usize {
    let settings = SliceSettings {
        layer_height: layer_height_mm,
        ..SliceSettings::default()
    };
    settings.layer_count(bottom, top)
}

#[cfg(test)]
mod tests;
