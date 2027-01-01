//! The corrections between what was sliced and what comes off the plate, and the two
//! calculators that work them out from a print. See `docs/design/compensation.md`.

use printer_profiles::{Compensation, layer_time_between, ranges, shrink_pct_between};

use crate::i18n::tr;
use crate::settings::{Calculator, Calculators};
use egui::collapsing_header::CollapsingState;
use egui::vec2;

use crate::ui::on_phone;
use crate::ui::theme::layout::settings_compensation::{CALCULATOR_W, CLOCK_W, SIZE_W};
use crate::ui::{
    axis_label, card, field_label, group_columns, hint, icon, icon_button, number_field,
    number_row, primary_button, secondary_button, subheading, subheading_with_switch, text_w,
    theme, unit_field,
};

mod diagram;

/// Millimetres, percent and seconds per point of drag on the fields here.
const PCT_STEP: f64 = 0.01;
const SECOND_STEP: f64 = 0.05;
const OFFSET_STEP: f64 = 0.001;

/// The rows of the Compensation card: each group under the switch that turns it on, and
/// the clock, side by side where the form is wide. See `docs/design/compensation.md`.
pub(super) fn rows(ui: &mut egui::Ui, values: &mut Compensation, calculators: &mut Calculators) {
    group_columns(ui, 4, theme::GROUP_MIN_W, |ui, index| match index {
        0 => shrinkage_group(ui, values, calculators),
        1 => tolerance_group(ui, values),
        2 => bottom_tolerance_group(ui, values),
        _ => print_time_group(ui, values, calculators),
    });
}

fn shrinkage_group(ui: &mut egui::Ui, values: &mut Compensation, calculators: &mut Calculators) {
    group(ui, &tr!("comp-shrinkage"), &mut values.shrinkage_on, |ui| {
        for (label, percent) in [
            ("X", &mut values.shrink_x_pct),
            ("Y", &mut values.shrink_y_pct),
            ("Z", &mut values.shrink_z_pct),
        ] {
            number_row(ui, label, percent, "%", PCT_STEP, ranges::SHRINK_PCT, 3);
        }
        if secondary_button(ui, "", &tr!("comp-from-measured")).clicked() {
            calculators.open = Some(Calculator::Shrinkage);
        }
    });
}

fn tolerance_group(ui: &mut egui::Ui, values: &mut Compensation) {
    let (hole_mm, outer_mm) = (&mut values.hole_offset_mm, &mut values.outer_offset_mm);
    group(ui, &tr!("comp-tolerance"), &mut values.tolerance_on, |ui| {
        offsets(ui, hole_mm, outer_mm);
        number_row(
            ui,
            &tr!("comp-every-second-layer"),
            &mut values.parity_offset_mm,
            &tr!("unit-mm"),
            OFFSET_STEP,
            ranges::OFFSET_MM,
            3,
        );
    });
}

fn bottom_tolerance_group(ui: &mut egui::Ui, values: &mut Compensation) {
    let (hole_mm, outer_mm) = (
        &mut values.bottom_hole_offset_mm,
        &mut values.bottom_outer_offset_mm,
    );
    group(
        ui,
        &tr!("comp-bottom-tolerance"),
        &mut values.bottom_tolerance_on,
        |ui| {
            offsets(ui, hole_mm, outer_mm);
        },
    );
}

fn print_time_group(ui: &mut egui::Ui, values: &mut Compensation, calculators: &mut Calculators) {
    subheading(ui, &tr!("comp-print-time"));
    number_row(
        ui,
        &tr!("comp-unaccounted"),
        &mut values.layer_time_s,
        &tr!("unit-s"),
        SECOND_STEP,
        ranges::LAYER_TIME_S,
        2,
    );
    if secondary_button(ui, "", &tr!("comp-from-print")).clicked() {
        calculators.open = Some(Calculator::LayerTime);
    }
}

/// A group of fields under the switch that turns it on, folded away while it is off.
fn group(ui: &mut egui::Ui, title: &str, on: &mut bool, add: impl FnOnce(&mut egui::Ui)) {
    subheading_with_switch(ui, title, on);
    let id = ui.make_persistent_id(("compensation-group", title));
    let mut fold = CollapsingState::load_with_default_open(ui.ctx(), id, *on);
    fold.set_open(*on);
    fold.show_body_unindented(ui, add);
}

/// The drawing of `a` and `b` beside their two fields.
fn offsets(ui: &mut egui::Ui, hole_mm: &mut f32, outer_mm: &mut f32) {
    ui.horizontal_top(|ui| {
        diagram::tolerance(ui, *hole_mm, *outer_mm);
        ui.add_space(theme::BLOCK_GAP);
        ui.vertical(|ui| {
            ui.add_space(diagram::SIZE / 2.0 - theme::ROW_H);
            let mm = tr!("unit-mm");
            number_row(ui, "a", hole_mm, &mm, OFFSET_STEP, ranges::OFFSET_MM, 3);
            number_row(ui, "b", outer_mm, &mm, OFFSET_STEP, ranges::OFFSET_MM, 3);
        });
    });
}

/// The calculator over the form, if one is open. Answers with what it worked out, once
/// the user takes it.
pub(super) fn calculator(
    ctx: &egui::Context,
    calculators: &mut Calculators,
    compensation: &mut Compensation,
) -> bool {
    let Some(which) = calculators.open else {
        return false;
    };
    let (mut taken, mut closed) = (false, false);
    let title = match which {
        Calculator::Shrinkage => tr!("comp-shrinkage-title"),
        Calculator::LayerTime => tr!("comp-layer-time-title"),
    };
    // A modal of its own, so it stands over the Machine and resin window.
    let modal = egui::Modal::new(egui::Id::new("compensation-calculator"))
        .frame(card().inner_margin(theme::PANEL_MARGIN))
        .show(ctx, |ui| {
            ui.set_width(crate::ui::dialog_width(ui.ctx(), CALCULATOR_W));
            ui.horizontal(|ui| {
                crate::ui::paragraph(
                    ui,
                    egui::RichText::new(title)
                        .font(theme::dialog_title())
                        .color(theme::colors().text_high),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    closed = icon_button(ui, icon::CANCEL, &crate::ui::close_tip()).clicked();
                });
            });
            ui.add_space(theme::ROW_GAP);
            taken = match which {
                Calculator::Shrinkage => shrinkage(ui, calculators, compensation),
                Calculator::LayerTime => layer_time(ui, calculators, compensation),
            };
        });
    if modal.should_close() || closed || taken {
        calculators.open = None;
    }
    taken
}

/// Drawn against measured, per axis. Answers whether the percentages were taken.
fn shrinkage(
    ui: &mut egui::Ui,
    calculators: &mut Calculators,
    compensation: &mut Compensation,
) -> bool {
    hint(ui, &tr!("comp-shrinkage-note"));
    ui.add_space(theme::LINE_GAP);
    sizes_grid(ui, calculators);

    let found = worked_out(calculators);
    let note = found.and_then(|found| {
        found
            .iter()
            .find_map(|percent| limit_note(*percent, &ranges::SHRINK_PCT, "%"))
    });
    let take = take_button(ui, &tr!("comp-use-these"), found.is_some(), note.as_deref());
    if let (true, Some([x, y, z])) = (take, found) {
        compensation.shrink_x_pct = held(x, &ranges::SHRINK_PCT);
        compensation.shrink_y_pct = held(y, &ranges::SHRINK_PCT);
        compensation.shrink_z_pct = held(z, &ranges::SHRINK_PCT);
        return true;
    }
    false
}

/// The drawn and the measured size of each axis, under their heads, and the scale they come to.
fn sizes_grid(ui: &mut egui::Ui, calculators: &mut Calculators) {
    let percents: [String; 3] = std::array::from_fn(|axis| {
        let percent =
            shrink_pct_between(calculators.nominal_mm[axis], calculators.printed_mm[axis]);
        percent.map_or_else(|| "—".to_owned(), |p| format!("{p:.3} %"))
    });
    let heads = [tr!("comp-drawn"), tr!("comp-measured")];
    let scale = tr!("comp-scale");
    let (box_w, last_w) = column_widths(ui, &scale, &percents);
    egui::Grid::new("shrinkage-calculator")
        .num_columns(4)
        .min_col_width(0.0)
        .spacing(vec2(theme::LINE_GAP, theme::ROW_GAP))
        .show(ui, |ui| {
            crate::ui::paragraph(ui, "");
            size_heads(ui, box_w, &heads);
            column_head(ui, last_w, |ui| {
                field_label(ui, &scale, theme::colors().text_low, "");
            });
            ui.end_row();
            for (axis, label) in ["X", "Y", "Z"].into_iter().enumerate() {
                axis_label(ui, axis, "");
                for (name, size_mm) in [
                    (&heads[0], &mut calculators.nominal_mm[axis]),
                    (&heads[1], &mut calculators.printed_mm[axis]),
                ] {
                    let name = format!("{name} {label}");
                    number_field(ui, &name, size_mm, 0.01, 0.1..=400.0, Some(2), box_w);
                }
                figure(ui, &percents[axis]);
                ui.end_row();
            }
        });
}

/// The width of a size box and of the scale's column: a box as wide as `SIZE_W`, or narrower
/// where the axis, both boxes and the scale would not fit the card otherwise (as on a phone).
fn column_widths(ui: &egui::Ui, scale: &str, percents: &[String]) -> (f32, f32) {
    let label_w = |text: &str| text_w(ui.painter(), text, theme::label());
    let axis = ["X", "Y", "Z"].map(label_w).into_iter().fold(0.0, f32::max);
    let last = percents
        .iter()
        .map(|percent| text_w(ui.painter(), percent, theme::figures(13.0)))
        .fold(label_w(scale), f32::max);
    let room = ui.available_width() - axis - last - 3.0 * theme::LINE_GAP;
    ((room / 2.0).min(SIZE_W), last)
}

/// The heads over the two columns of sizes, each `width` wide: the unit after the names, or
/// under both where either would be cut with it.
fn size_heads(ui: &mut egui::Ui, width: f32, heads: &[String; 2]) {
    let mm = tr!("unit-mm");
    let under = format!("({mm})");
    let unit_w = theme::NOTE_GAP + text_w(ui.painter(), &under, theme::small());
    let beside = heads
        .iter()
        .all(|head| text_w(ui.painter(), head, theme::label()) + unit_w <= width);
    let low = theme::colors().text_low;
    for head in heads {
        column_head(ui, width, |ui| {
            if beside {
                return field_label(ui, head, low, &mm);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                field_label(ui, head, low, "");
                hint(ui, &under);
            });
        });
    }
}

/// A head cut to its column's `width`, so a head laid out in a wider window does not keep
/// its column wide.
fn column_head(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui(vec2(width, theme::FIELD_H), |ui| {
        ui.set_max_width(width);
        add(ui);
    });
}

fn figure(ui: &mut egui::Ui, text: &str) {
    crate::ui::paragraph(
        ui,
        egui::RichText::new(text)
            .font(theme::figures(13.0))
            .color(theme::colors().text_high),
    );
}

/// The note on what the field will hold, if any, over the button that takes the result.
fn take_button(ui: &mut egui::Ui, text: &str, enabled: bool, note: Option<&str>) -> bool {
    ui.add_space(theme::LINE_GAP);
    if let Some(note) = note {
        hint(ui, note);
        ui.add_space(theme::NOTE_GAP);
    }
    primary_button(ui, text, enabled).clicked()
}

/// `value` as the field will hold it. A correction past the field's range is held at its
/// limit, and `limit_note` is what says so rather than letting it happen quietly.
fn held(value: f32, range: &std::ops::RangeInclusive<f32>) -> f32 {
    value.clamp(*range.start(), *range.end())
}

/// What a worked-out value loses to the field it is going into, if it loses anything.
fn limit_note(value: f32, range: &std::ops::RangeInclusive<f32>, unit: &str) -> Option<String> {
    let kept = held(value, range);
    (kept != value).then(|| {
        tr!(
            "comp-limit",
            least = range.start().to_string(),
            most = range.end().to_string(),
            unit = unit.to_owned(),
            kept = format!("{kept:.2}")
        )
    })
}

/// The three percentages, or `None` while a measurement is missing.
fn worked_out(calculators: &Calculators) -> Option<[f32; 3]> {
    let mut found = [0.0; 3];
    for (axis, percent) in found.iter_mut().enumerate() {
        *percent = shrink_pct_between(calculators.nominal_mm[axis], calculators.printed_mm[axis])?;
    }
    Some(found)
}

/// Predicted against the clock, over a known stack. Answers whether it was taken.
fn layer_time(
    ui: &mut egui::Ui,
    calculators: &mut Calculators,
    compensation: &mut Compensation,
) -> bool {
    hint(ui, &tr!("comp-same-print"));
    ui.add_space(theme::LINE_GAP);
    let rows = |ui: &mut egui::Ui| {
        clock_row(ui, &tr!("comp-predicted"), &mut calculators.predicted);
        clock_row(ui, &tr!("comp-actual"), &mut calculators.actual);
        let name = tr!("summary-layers");
        row_name(ui, &name);
        let (layers, range) = (&mut calculators.layers, 0.0..=100_000.0);
        unit_field(ui, &name, layers, "", 1.0, range, Some(0), CLOCK_W);
        ui.end_row();
    };
    let spacing = vec2(theme::LINE_GAP, theme::ROW_GAP);
    match on_phone(ui.ctx()) {
        true => {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = spacing;
                ui.horizontal_wrapped(rows);
            });
        }
        false => {
            egui::Grid::new("layer-time-calculator")
                .num_columns(4)
                .spacing(spacing)
                .show(ui, rows);
        }
    }

    let found = layer_time_between(
        Calculators::seconds(calculators.predicted),
        Calculators::seconds(calculators.actual),
        calculators.layers as u32,
    );
    ui.add_space(theme::LINE_GAP);
    egui::Frame::new()
        .fill(theme::colors().sunken)
        .corner_radius(theme::R_SURFACE)
        .inner_margin(theme::CARD_MARGIN)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                row_label(ui, &tr!("comp-per-layer"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    figure(
                        ui,
                        &found.map_or_else(
                            || "—".to_owned(),
                            |s| tr!("value-s", value = format!("{s:+.2}")),
                        ),
                    );
                });
            });
        });
    let note = found.and_then(|seconds| limit_note(seconds, &ranges::LAYER_TIME_S, &tr!("unit-s")));
    let take = take_button(ui, &tr!("comp-use-this"), found.is_some(), note.as_deref());
    if let (true, Some(seconds)) = (take, found) {
        // A print that beat its estimate gives a negative correction, and clamping it at
        // zero leaves the estimate wrong in the same direction for ever (BUG-47).
        compensation.layer_time_s = held(seconds, &ranges::LAYER_TIME_S);
        return true;
    }
    false
}

fn row_label(ui: &mut egui::Ui, text: &str) {
    crate::ui::paragraph(
        ui,
        egui::RichText::new(text)
            .font(theme::label())
            .color(theme::colors().text_mid),
    );
}

/// A row's name, on a phone on a line over its boxes.
fn row_name(ui: &mut egui::Ui, text: &str) {
    row_label(ui, text);
    if on_phone(ui.ctx()) {
        ui.end_row();
    }
}

/// Hours, minutes and seconds in three boxes on one grid row.
fn clock_row(ui: &mut egui::Ui, label: &str, clock: &mut [u32; 3]) {
    row_name(ui, label);
    for ((part, unit, most), value) in [
        (tr!("comp-hours"), tr!("unit-h"), 99),
        (tr!("comp-minutes"), tr!("unit-m"), 59),
        (tr!("comp-seconds"), tr!("unit-s"), 59),
    ]
    .into_iter()
    .zip(clock.iter_mut())
    {
        let name = format!("{label} {part}");
        unit_field(ui, &name, value, &unit, 1.0, 0..=most, None, CLOCK_W);
    }
    ui.end_row();
}
