use std::ops::RangeInclusive;

use egui::emath::Numeric;
use egui::{Align, Layout, Ui, vec2};
use printer_profiles::{Limit, Stray};

use super::field::{Field, boxed_field, row};
use super::hint;
use crate::i18n::tr;
use crate::ui::theme;

/// What a machine holds one setting to, and why its maker advises the span it does.
#[derive(Clone, Copy)]
pub struct Held<'a> {
    limit: &'a Limit,
    why: Option<Why>,
}

/// The reasons a maker gives for its advice.
#[derive(Clone, Copy)]
enum Why {
    ThinLayer,
    FewBottomLayers,
}

/// No bound, no advice.
const FREE: Limit = Limit {
    min: None,
    max: None,
    warn_min: None,
    warn_max: None,
};

impl Held<'static> {
    /// A setting no machine states a limit for.
    pub fn free() -> Self {
        Self {
            limit: &FREE,
            why: None,
        }
    }
}

impl<'a> Held<'a> {
    /// A limit its maker gives no reason for.
    pub fn unexplained(limit: &'a Limit) -> Self {
        Self { limit, why: None }
    }

    /// A layer height's limit: a thinner layer prints longer.
    pub fn layer_height(limit: &'a Limit) -> Self {
        Self {
            limit,
            why: Some(Why::ThinLayer),
        }
    }

    /// A bottom-layer count's limit: fewer may let the print come off the plate.
    pub fn bottom_layers(limit: &'a Limit) -> Self {
        Self {
            limit,
            why: Some(Why::FewBottomLayers),
        }
    }
}

impl Why {
    fn text(self) -> String {
        match self {
            Self::ThinLayer => tr!("limit-why-thin-layer"),
            Self::FewBottomLayers => tr!("limit-why-few-bottom-layers"),
        }
    }
}

/// A `number_row` held to a machine's limit (ADR 0368): its box takes only what the machine
/// takes, and a value past that or past what the maker advises is boxed in `danger`, with
/// the span it strays from under it.
pub fn limited_row<N: Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    unit: &str,
    speed: f64,
    range: RangeInclusive<N>,
    decimals: Option<usize>,
    held: Held<'_>,
) -> bool {
    let changed = row(ui, label, |ui| {
        held_box(
            ui,
            label,
            theme::FIELD_W,
            value,
            unit,
            speed,
            range,
            decimals,
            held,
        )
    });
    limit_verdict(ui, held, value.to_f64() as f32, unit, decimals);
    changed
}

/// One side of a `limited_pair_row`: a box held to a machine's limit, or a figure the
/// printer or the other settings fix.
pub enum PairSide<'a> {
    Field {
        /// What a screen reader calls the box.
        name: String,
        value: &'a mut f32,
        unit: String,
        step: f64,
        range: RangeInclusive<f32>,
        decimals: usize,
        held: Held<'a>,
        /// Greyed out and left alone: the other side leaves it nothing to do.
        idle: bool,
    },
    Figure(String),
}

/// The names of a `limited_pair_row`'s two columns, once over its rows, each over its box.
pub fn pair_head(ui: &mut Ui, [first, second]: [&str; 2], box_w: f32) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            for name in [second, first] {
                pair_cell(ui, vec2(box_w, 0.0), |ui| hint(ui, name));
            }
        });
    });
}

/// Two quantities of one thing on one row under a `pair_head` — a distance and its speed —
/// each boxed `box_w` wide and held like a `limited_row`, the verdicts under the row.
pub fn limited_pair_row(
    ui: &mut Ui,
    label: &str,
    box_w: f32,
    [first, second]: [PairSide<'_>; 2],
) -> bool {
    let mut sides = [first, second];
    let changed = row(ui, label, |ui| {
        let size = vec2(2.0 * box_w + ui.spacing().item_spacing.x, theme::FIELD_H);
        // Laid left to right inside the right edge, so Tab goes distance then speed.
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            let [first, second] = &mut sides;
            let first = pair_side(ui, first, box_w);
            pair_side(ui, second, box_w) | first
        })
        .inner
    });
    for side in &sides {
        if let PairSide::Field {
            value,
            unit,
            decimals,
            held,
            idle: false,
            ..
        } = side
        {
            limit_verdict(ui, *held, **value, unit, Some(*decimals));
        }
    }
    changed
}

/// One side of a pair row; an idle box is held to nothing, as it sets nothing.
fn pair_side(ui: &mut Ui, side: &mut PairSide<'_>, box_w: f32) -> bool {
    match side {
        PairSide::Field {
            name,
            value,
            unit,
            step,
            range,
            decimals,
            held,
            idle,
        } => {
            ui.add_enabled_ui(!*idle, |ui| {
                held_box(
                    ui,
                    name,
                    box_w,
                    *value,
                    unit,
                    *step,
                    range.clone(),
                    Some(*decimals),
                    if *idle { Held::free() } else { *held },
                )
            })
            .inner
        }
        PairSide::Figure(text) => {
            pair_cell(ui, vec2(box_w, theme::FIELD_H), |ui| {
                ui.label(egui::RichText::new(text.as_str()).font(theme::figures(13.0)));
            });
            false
        }
    }
}

/// A column of a pair row `size.x` wide and at least `size.y` tall, `add` laid from its
/// left edge.
fn pair_cell(ui: &mut Ui, size: egui::Vec2, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(size.x);
        ui.set_min_height(size.y);
        add(ui);
    });
}

/// A box `width` wide taking only what `held` lets the machine take, bordered in `danger`
/// when its value strays.
#[allow(clippy::too_many_arguments)]
fn held_box<N: Numeric>(
    ui: &mut Ui,
    name: &str,
    width: f32,
    value: &mut N,
    unit: &str,
    speed: f64,
    range: RangeInclusive<N>,
    decimals: Option<usize>,
    held: Held<'_>,
) -> bool {
    let fallback = range.start().to_f64() as f32..=range.end().to_f64() as f32;
    let taken = held.limit.range(fallback);
    let range = N::from_f64(f64::from(*taken.start()))..=N::from_f64(f64::from(*taken.end()));
    let field = Field {
        name,
        unit,
        width,
        flagged: held.limit.stray(value.to_f64() as f32).is_some(),
    };
    boxed_field(ui, &field, value, speed, range, decimals)
}

/// Under a row drawn some other way, the span `value` strays from and why, if it strays.
pub fn limit_verdict(ui: &mut Ui, held: Held<'_>, value: f32, unit: &str, decimals: Option<usize>) {
    let Some(stray) = held.limit.stray(value) else {
        return;
    };
    if let Some(line) = verdict(held.limit.span(stray), stray, unit, decimals) {
        hint(ui, &line);
    }
    if let (Stray::Advised, Some(why)) = (stray, held.why) {
        hint(ui, &why.text());
    }
}

/// The one line saying which span a value strays from; none for a span with no bounds.
fn verdict(
    span: (Option<f32>, Option<f32>),
    stray: Stray,
    unit: &str,
    decimals: Option<usize>,
) -> Option<String> {
    let figure = |value: f32| format!("{value:.*}", decimals.unwrap_or(0));
    let line = match (stray, span) {
        (_, (None, None)) => return None,
        (Stray::Refused, (Some(low), Some(high))) => {
            tr!(
                "limit-takes-between",
                low = figure(low),
                high = figure(high),
                unit = unit
            )
        }
        (Stray::Refused, (Some(low), None)) => {
            tr!("limit-takes-from", low = figure(low), unit = unit)
        }
        (Stray::Refused, (None, Some(high))) => {
            tr!("limit-takes-up-to", high = figure(high), unit = unit)
        }
        (Stray::Advised, (Some(low), Some(high))) => {
            tr!(
                "limit-advised-between",
                low = figure(low),
                high = figure(high),
                unit = unit
            )
        }
        (Stray::Advised, (Some(low), None)) => {
            tr!("limit-advised-from", low = figure(low), unit = unit)
        }
        (Stray::Advised, (None, Some(high))) => {
            tr!("limit-advised-up-to", high = figure(high), unit = unit)
        }
    };
    Some(line)
}

#[cfg(test)]
mod tests {
    use crate::ui::fixtures::dressed;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;

    use super::*;

    /// A lift the machine takes from 5 to 15 mm, and whose maker advises 8 to 12.
    const LIFT: Limit = Limit {
        min: Some(5.0),
        max: Some(15.0),
        warn_min: Some(8.0),
        warn_max: Some(12.0),
    };

    const WHY: &str = "A thinner layer means more layers and a longer print.";

    /// The row on its own, holding `lift_mm`, after the theme has been put on.
    fn harness(lift_mm: f32) -> egui_kittest::Harness<'static, f32> {
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(320.0, 120.0));
        let mut harness = dressed(builder, lift_mm, |ui, lift_mm| {
            let held = Held::layer_height(&LIFT);
            limited_row(ui, "Lift", lift_mm, "mm", 0.1, 0.1..=100.0, Some(1), held);
        });
        harness.run_steps(3);
        harness
    }

    #[test]
    fn a_value_past_the_advice_states_the_advised_span_and_why() {
        let harness = harness(6.0);
        harness.get_by_label("Its maker advises 8.0–12.0 mm.");
        harness.get_by_label(WHY);
    }

    #[test]
    fn a_value_past_what_the_machine_takes_states_the_hard_span_alone() {
        let harness = harness(20.0);
        harness.get_by_label("This machine takes 5.0–15.0 mm.");
        assert!(
            harness.query_by_label(WHY).is_none(),
            "the maker's reason is for its advice, not for the machine's bound"
        );
    }

    #[test]
    fn a_typed_figure_is_held_to_what_the_machine_takes() {
        let mut harness = harness(10.0);
        harness
            .get_by_role_and_label(Role::SpinButton, "Lift")
            .click();
        harness.run_steps(3);
        harness
            .get_by_role_and_label(Role::SpinButton, "Lift")
            .type_text("40");
        harness.run_steps(3);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert_eq!(*harness.state(), 15.0, "the box goes no further than 15 mm");
    }

    #[test]
    fn a_value_inside_the_advice_says_nothing() {
        let harness = harness(10.0);
        assert!(harness.query_by_label_contains("advises").is_none());
    }

    #[test]
    fn a_pair_row_states_under_it_the_span_its_stray_side_leaves() {
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(420.0, 120.0));
        let mut harness = dressed(builder, 20.0_f32, |ui, lift_mm| {
            let sides = [
                PairSide::Field {
                    name: "Lift".to_owned(),
                    value: lift_mm,
                    unit: "mm".to_owned(),
                    step: 0.1,
                    range: 0.1..=100.0,
                    decimals: 1,
                    held: Held::unexplained(&LIFT),
                    idle: false,
                },
                PairSide::Figure("60.0 mm/min".to_owned()),
            ];
            limited_pair_row(ui, "Lift", 96.0, sides);
        });
        harness.run_steps(3);
        harness.get_by_role_and_label(Role::SpinButton, "Lift");
        harness.get_by_label("60.0 mm/min");
        harness.get_by_label("This machine takes 5.0–15.0 mm.");
    }

    #[test]
    fn an_idle_side_states_no_span_however_far_it_strays() {
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(420.0, 120.0));
        let mut harness = dressed(builder, 20.0_f32, |ui, lift_mm| {
            let sides = [
                PairSide::Figure("0.00 mm".to_owned()),
                PairSide::Field {
                    name: "Speed".to_owned(),
                    value: lift_mm,
                    unit: "mm".to_owned(),
                    step: 0.1,
                    range: 0.1..=100.0,
                    decimals: 1,
                    held: Held::unexplained(&LIFT),
                    idle: true,
                },
            ];
            limited_pair_row(ui, "Further up", 96.0, sides);
        });
        harness.run_steps(3);
        assert!(
            harness.query_by_label_contains("takes").is_none(),
            "a greyed-out box sets nothing, so it strays from nothing"
        );
    }
}
