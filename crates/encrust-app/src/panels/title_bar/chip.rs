use crate::i18n::tr;
use crate::panels::{Window, printer_card};
use crate::profiles;
use crate::shortcuts::{self};
use crate::state::Machine;
pub(super) use crate::ui::theme::layout::title_bar_chip::NAME_LEAST_W;
use crate::ui::theme::layout::title_bar_chip::{NAME_READABLE_W, SHORT_NAMES_W};
use crate::ui::{ChipPart, chooser_frame, icon, paint_chip, text_w, theme};
use crate::workspace::Tool;
use egui::{Align, Layout, Rect, Sense, UiBuilder, vec2};

/// The print chip in the middle of the window or as near as `room` allows, names cut short if
/// needed, the rings standing left of it without moving it. Placed by last frame's widths,
/// redrawn when they change.
pub(super) fn centred_chip(
    ui: &mut egui::Ui,
    window: &mut Window,
    bar: Rect,
    room: std::ops::RangeInclusive<f32>,
) {
    let short = bar.width() < SHORT_NAMES_W;
    let id = ui.id().with("print-chip-w");
    let [rings_w, chip_w] = ui
        .data(|data| data.get_temp::<[f32; 2]>(id))
        .unwrap_or_default();
    let (least, most) = (*room.start(), *room.end());
    let max_w = (most - least).max(0.0);
    let chip_x = (bar.center().x - chip_w / 2.0)
        .min(most - chip_w)
        .max(least + rings_w);
    let x = chip_x - rings_w;
    let rect = Rect::from_x_y_ranges(x..=x + max_w, bar.y_range());
    let drawn = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                let rings_w = printer_card::ring::ui(ui, window) + super::agents::ring(ui, window);
                let left = ui.cursor().left();
                print_chip(ui, window, max_w - rings_w, short);
                [rings_w, ui.min_rect().right() - left]
            },
        )
        .inner;
    let moved = drawn
        .iter()
        .zip([rings_w, chip_w])
        .any(|(now, before)| (now - before).abs() > 0.5);
    if moved {
        ui.data_mut(|data| data.insert_temp(id, drawn));
        ui.ctx().request_discard("the print chip changed width");
    }
}

/// The plate's machine, resin, layers and exposure within `max_w`, the maker dropped while
/// `short`, the figures under `NAME_READABLE_W` a name; left out below `NAME_LEAST_W` a name.
pub(super) fn print_chip(ui: &mut egui::Ui, window: &mut Window, max_w: f32, short: bool) {
    let slicing = &window.machine.slicing;
    let untuned = slicing.printer_id.is_some() && slicing.has_resin() && !slicing.resin_is_tuned();
    let Some(parts) = chip_parts(ui, window, max_w, (untuned, short)) else {
        return;
    };
    let width: f32 = parts.iter().map(|part| part.width).sum::<f32>();
    let (rect, _) = ui.allocate_exact_size(vec2(width, theme::CHIP_H), Sense::hover());
    let mut x = rect.left();
    let zones = std::array::from_fn(|index| {
        let zone = Rect::from_x_y_ranges(x..=x + parts[index].width, rect.y_range());
        x += parts[index].width;
        zone
    });
    let names = [
        tr!("chip-machine", name = window.doc.plate.display_name()),
        tr!("chip-resin", name = window.machine.slicing.resin_name()),
        tr!(
            "chip-settings",
            tool = Tool::PrintSettings.label(),
            summary = layers_and_exposure(window.machine)
        ),
    ];
    let responses = std::array::from_fn(|index: usize| {
        let response = ui.interact(
            zones[index],
            ui.id().with(("print-chip", index)),
            Sense::click(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &names[index])
        });
        response
    });
    let open = [
        egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&responses[0])),
        egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&responses[1])),
        *window.tool == Tool::PrintSettings,
    ];
    paint_chip(ui, parts, zones, rect, &responses, open);
    answer_chip(window, responses, untuned);
}

/// The chip's three parts sized to `max_w`, or `None` where the names have no room.
fn chip_parts(
    ui: &egui::Ui,
    window: &Window,
    max_w: f32,
    (untuned, short): (bool, bool),
) -> Option<[ChipPart; 3]> {
    let colors = theme::colors();
    let slicing = &window.machine.slicing;
    let layers = layers_and_exposure(window.machine);
    let printer = match (&slicing.printer, short) {
        (Some(profile), true) => profile.name.clone(),
        _ => window.doc.plate.display_name(),
    };
    let resin = slicing.resin_name();
    let part = |text: &str| {
        let ink = colors.text_high;
        ChipPart::new(ui, icon::PARAMETERS, text, ink, "", f32::INFINITY)
    };
    let beside =
        |settings: &ChipPart| max_w - settings.width - 2.0 * ChipPart::chrome_w(icon::CARET_DOWN);
    let mut settings = part(&layers);
    if beside(&settings) < 2.0 * NAME_READABLE_W {
        settings = part("");
    }
    let names_room = beside(&settings);
    if names_room < 2.0 * NAME_LEAST_W {
        return None;
    }
    let (printer_w, resin_w) = share_room(
        names_room,
        text_w(ui.painter(), &printer, theme::label()),
        text_w(ui.painter(), &resin, theme::label()),
    );
    let resin_tint = if untuned {
        colors.warn
    } else {
        colors.text_high
    };
    Some([
        ChipPart::new(
            ui,
            icon::PRINTER,
            &printer,
            colors.text_high,
            icon::CARET_DOWN,
            printer_w,
        ),
        ChipPart::new(
            ui,
            icon::RESIN,
            &resin,
            resin_tint,
            icon::CARET_DOWN,
            resin_w,
        )
        .glyph_tint(theme::resin_swatch(slicing.material.details.color)),
        settings,
    ])
}

/// Opens the machine or resin menu, or the print settings, for the part clicked.
fn answer_chip(window: &mut Window, responses: [egui::Response; 3], untuned: bool) {
    let [printer, resin, layers] = responses;
    let printer = printer.on_hover_text(tr!("chip-machine-tooltip"));
    chooser(&printer).show(|ui| profiles::printer_menu(ui, window));
    let resin = if untuned {
        resin.on_hover_text(tr!("chip-resin-untuned"))
    } else {
        resin.on_hover_text(tr!("chip-resin-tooltip"))
    };
    chooser(&resin).show(|ui| profiles::resin_menu(ui, window.machine));
    if layers.on_hover_text(Tool::PrintSettings.label()).clicked() {
        shortcuts::pick(window, Tool::PrintSettings);
    }
}

/// The list a part of the chip opens, hanging under it from its left edge.
fn chooser(part: &egui::Response) -> egui::Popup<'_> {
    crate::ui::popup_menu(part)
        .frame(chooser_frame())
        .width(theme::CHOOSER_W)
        .gap(theme::CHOOSER_GAP)
}

/// The layer height and the exposure a plate is cut with, as the chip and the print
/// settings' heading both read them.
pub fn layers_and_exposure(machine: &Machine) -> String {
    tr!(
        "chip-layers",
        layer = format!("{:.0}", machine.slicing.layer_height_mm() * 1000.0),
        exposure = format!("{:.2}", machine.slicing.material.exposure_s)
    )
}

/// Two names' widths cut down to share `room`: the shorter keeps all it needs when it fits
/// in half, the longer takes the rest.
pub(super) fn share_room(room: f32, first_w: f32, second_w: f32) -> (f32, f32) {
    let room = room.max(0.0);
    let half = room / 2.0;
    if first_w + second_w <= room {
        (first_w, second_w)
    } else if first_w <= half {
        (first_w, room - first_w)
    } else if second_w <= half {
        (room - second_w, second_w)
    } else {
        (half, half)
    }
}
