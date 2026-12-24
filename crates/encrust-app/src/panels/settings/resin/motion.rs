use printer_profiles::{
    MaterialProfile, PrinterLimits, PrinterTuning, SecondStage, SecondStageLimits, ranges,
};

use super::COARSE_STEP;
use crate::i18n::tr;
use crate::ui::theme::layout::settings_resin::{MOTION_BOX_W, MOTION_GROUP_MIN_W};
use crate::ui::{Held, PairSide, describe, group_columns, limited_pair_row, pair_head, subheading};

/// Motion: how the plate peels the layer off the film and comes back, each move in the
/// stretch near the film and the one away from it. What the printer locks is not offered.
pub(super) fn rows(
    ui: &mut egui::Ui,
    values: &mut MaterialProfile,
    locked: &PrinterTuning,
    limits: &PrinterLimits,
) {
    let two_speeds = locked.second_stage.is_none();
    if two_speeds {
        let zero = tr!("value-mm", value = "0");
        describe(ui, &tr!("motion-two-speeds-help", zero = zero));
    }
    let open: Vec<Move> = Move::ALL
        .into_iter()
        .filter(|peel| two_speeds || peel.first_stretch_open(locked))
        .collect();
    let hold = Hold {
        locked,
        limits,
        two_speeds,
    };
    group_columns(ui, open.len(), MOTION_GROUP_MIN_W, |ui, index| {
        let peel = open[index];
        if two_speeds {
            subheading(ui, &peel.title());
        }
        pair_head(
            ui,
            [&tr!("motion-distance"), &tr!("motion-speed")],
            MOTION_BOX_W,
        );
        peel.show(ui, values, &hold);
    });
}

/// What a move's rows are held to: the printer's locks and limits, and whether a second
/// speed follows the first.
struct Hold<'a> {
    locked: &'a PrinterTuning,
    limits: &'a PrinterLimits,
    two_speeds: bool,
}

/// A move of the plate, each under its own heading.
#[derive(Clone, Copy, PartialEq)]
enum Move {
    Lift,
    Retract,
    BottomLift,
    BottomRetract,
}

impl Move {
    const ALL: [Self; 4] = [
        Self::Lift,
        Self::Retract,
        Self::BottomLift,
        Self::BottomRetract,
    ];

    /// Its heading, and its first row's name on a printer with one speed.
    fn title(self) -> String {
        match self {
            Self::Lift => tr!("motion-lift"),
            Self::Retract => tr!("motion-retract"),
            Self::BottomLift => tr!("motion-bottom-lift"),
            Self::BottomRetract => tr!("motion-bottom-retract"),
        }
    }

    /// Its speed box's name on a printer with one speed.
    fn one_speed_name(self) -> String {
        match self {
            Self::Lift => tr!("print-lift-speed"),
            Self::Retract => tr!("print-retract-speed"),
            Self::BottomLift => tr!("resin-bottom-lift-speed"),
            Self::BottomRetract => tr!("resin-bottom-retract-speed"),
        }
    }

    /// `[row, speed box]` names of the first stretch, then the second: a lift starts near
    /// the film and goes on up, a retract comes down and ends near the film.
    fn names(self, two_speeds: bool) -> [[String; 2]; 2] {
        let near = || [tr!("motion-near-film"), tr!("motion-near-film-speed")];
        let (first, second) = if matches!(self, Self::Lift | Self::BottomLift) {
            let further = [tr!("motion-further-up"), tr!("motion-further-up-speed")];
            (near(), further)
        } else {
            ([tr!("motion-down"), tr!("motion-down-speed")], near())
        };
        if two_speeds {
            [first, second]
        } else {
            [[self.title(), self.one_speed_name()], second]
        }
    }

    /// What the printer locks the first stretch's distance and speed at; a bottom
    /// retract's distance is derived, never locked (ADR 0363).
    fn first_locks(self, locked: &PrinterTuning) -> [Option<f32>; 2] {
        match self {
            Self::Lift => [locked.lift_distance_mm, locked.lift_speed_mm_min],
            Self::Retract => [locked.retract_distance_mm, locked.retract_speed_mm_min],
            Self::BottomLift => [
                locked.bottom_lift_distance_mm,
                locked.bottom_lift_speed_mm_min,
            ],
            Self::BottomRetract => [None, locked.bottom_retract_speed_mm_min],
        }
    }

    /// Whether the printer leaves any of the move's first stretch to the resin.
    fn first_stretch_open(self, locked: &PrinterTuning) -> bool {
        let [distance, speed] = self.first_locks(locked);
        speed.is_none() || (distance.is_none() && self != Self::BottomRetract)
    }

    /// The first stretch's distance and speed, each with its lock and limit.
    fn first<'a>(self, values: &'a mut MaterialProfile, hold: &Hold<'a>) -> First<'a> {
        let [distance_lock, speed_lock] = self.first_locks(hold.locked);
        let limits = hold.limits;
        let set = |value, held| Distance::Set(Setting::held(distance_lock, value, held));
        let (distance, speed_mm_min, speed_limit) = match self {
            Self::Lift => (
                set(
                    &mut values.lift_distance_mm,
                    Held::unexplained(&limits.lift_distance_mm),
                ),
                &mut values.lift_speed_mm_min,
                &limits.lift_speed_mm_min,
            ),
            Self::Retract => (
                set(&mut values.retract_distance_mm, Held::free()),
                &mut values.retract_speed_mm_min,
                &limits.retract_speed_mm_min,
            ),
            Self::BottomLift => (
                set(
                    &mut values.bottom_lift_distance_mm,
                    Held::unexplained(&limits.bottom_lift_distance_mm),
                ),
                &mut values.bottom_lift_speed_mm_min,
                &limits.bottom_lift_speed_mm_min,
            ),
            Self::BottomRetract => (
                Distance::Derived(
                    values
                        .clone()
                        .with_tuning(hold.locked)
                        .bottom_retract_distance_mm(),
                ),
                &mut values.bottom_retract_speed_mm_min,
                &limits.bottom_retract_speed_mm_min,
            ),
        };
        let speed = Setting::held(speed_lock, speed_mm_min, Held::unexplained(speed_limit));
        First { distance, speed }
    }

    /// The second stretch's distance and speed; a printer locks the second speed whole,
    /// never one value of it.
    fn second<'a>(
        self,
        stage: &'a mut SecondStage,
        limits: &'a SecondStageLimits,
    ) -> [Setting<'a>; 2] {
        let [distance, speed] = match self {
            Self::Lift => [
                (&mut stage.lift_distance_mm, &limits.lift_distance_mm),
                (&mut stage.lift_speed_mm_min, &limits.lift_speed_mm_min),
            ],
            Self::Retract => [
                (&mut stage.retract_distance_mm, &limits.retract_distance_mm),
                (
                    &mut stage.retract_speed_mm_min,
                    &limits.retract_speed_mm_min,
                ),
            ],
            Self::BottomLift => [
                (
                    &mut stage.bottom_lift_distance_mm,
                    &limits.bottom_lift_distance_mm,
                ),
                (
                    &mut stage.bottom_lift_speed_mm_min,
                    &limits.bottom_lift_speed_mm_min,
                ),
            ],
            Self::BottomRetract => [
                (
                    &mut stage.bottom_retract_distance_mm,
                    &limits.bottom_retract_distance_mm,
                ),
                (
                    &mut stage.bottom_retract_speed_mm_min,
                    &limits.bottom_retract_speed_mm_min,
                ),
            ],
        };
        [distance, speed].map(|(value, limit)| Setting::held(None, value, Held::unexplained(limit)))
    }

    /// The move's rows in the order the plate runs them; the second stretch only where the
    /// printer takes two speeds, its speed greyed out while it runs no distance.
    fn show(self, ui: &mut egui::Ui, values: &mut MaterialProfile, hold: &Hold<'_>) {
        let [[name, speed_name], [second_name, second_speed_name]] = self.names(hold.two_speeds);
        let first = self.first(values, hold);
        let first_distance = match first.distance {
            Distance::Set(setting) => distance(name.clone(), setting, FIRST_LEAST_MM),
            Distance::Derived(mm) => PairSide::Figure(mm_text(mm)),
        };
        Stretch {
            distance: first_distance,
            speed: speed(speed_name, first.speed, false),
            name,
        }
        .show(ui);
        if hold.two_speeds {
            let [second_distance, second_speed] =
                self.second(&mut values.second_stage, &hold.limits.second_stage);
            let idle = *second_distance.value <= 0.0;
            Stretch {
                distance: distance(second_name.clone(), second_distance, 0.0),
                speed: speed(second_speed_name, second_speed, idle),
                name: second_name,
            }
            .show(ui);
        }
    }
}

/// The least a first stretch runs; a second may be zero, which leaves one speed.
const FIRST_LEAST_MM: f32 = 0.1;

/// One value of the resin a box edits, the limit it is held to and what the printer locks
/// it at.
struct Setting<'a> {
    locked: Option<f32>,
    value: &'a mut f32,
    held: Held<'a>,
}

impl<'a> Setting<'a> {
    fn held(locked: Option<f32>, value: &'a mut f32, held: Held<'a>) -> Self {
        Self {
            locked,
            value,
            held,
        }
    }
}

/// A first stretch's distance: a box, or a figure derived from the other settings.
enum Distance<'a> {
    Set(Setting<'a>),
    Derived(f32),
}

/// What a move's first stretch edits.
struct First<'a> {
    distance: Distance<'a>,
    speed: Setting<'a>,
}

/// One stretch of a move: where it runs, how far and how fast.
struct Stretch<'a> {
    name: String,
    distance: PairSide<'a>,
    speed: PairSide<'a>,
}

impl Stretch<'_> {
    /// Its row, unless the printer fixes both its distance and its speed.
    fn show(self, ui: &mut egui::Ui) {
        let fixed = |side: &PairSide<'_>| matches!(side, PairSide::Figure(_));
        if fixed(&self.distance) && fixed(&self.speed) {
            return;
        }
        limited_pair_row(ui, &self.name, MOTION_BOX_W, [self.distance, self.speed]);
    }
}

/// A distance box called `name`, or the figure the printer locks it at.
fn distance(name: String, setting: Setting<'_>, least_mm: f32) -> PairSide<'_> {
    if let Some(locked_mm) = setting.locked {
        return PairSide::Figure(mm_text(locked_mm));
    }
    PairSide::Field {
        name,
        value: setting.value,
        unit: tr!("unit-mm"),
        step: COARSE_STEP,
        range: least_mm..=*ranges::LIFT_MM.end(),
        decimals: 2,
        held: setting.held,
        idle: false,
    }
}

/// A speed box called `name`, greyed out when `idle`, or the figure the printer locks it at.
fn speed(name: String, setting: Setting<'_>, idle: bool) -> PairSide<'_> {
    if let Some(locked_mm_min) = setting.locked {
        let figure = format!("{locked_mm_min:.1}");
        return PairSide::Figure(tr!("value-mm-min", value = figure));
    }
    PairSide::Field {
        name,
        value: setting.value,
        unit: tr!("unit-mm-min"),
        step: 1.0,
        range: ranges::SPEED_MM_MIN,
        decimals: 1,
        held: setting.held,
        idle,
    }
}

fn mm_text(mm: f32) -> String {
    tr!("value-mm", value = format!("{mm:.2}"))
}

#[cfg(test)]
mod tests {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};
    use printer_profiles::SecondStage;

    use super::*;
    use crate::ui::theme::dressed;

    /// The motion rows of a default resin under `locked`.
    fn harness(locked: PrinterTuning) -> egui_kittest::Harness<'static, MaterialProfile> {
        let limits = PrinterLimits::default();
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(480.0, 1100.0));
        let mut harness = builder.build_ui_state(
            dressed(move |ui, values| {
                rows(ui, values, &locked, &limits);
            }),
            MaterialProfile::default(),
        );
        harness.run_steps(3);
        harness
    }

    /// Whether a row of that name is drawn; its field carries the name too.
    fn shows(harness: &egui_kittest::Harness<'_, MaterialProfile>, label: &str) -> bool {
        harness.query_all_by_label(label).next().is_some()
    }

    #[test]
    fn a_move_with_two_speeds_names_its_stretches_by_where_the_plate_is() {
        let harness = harness(PrinterTuning::default());
        for label in ["Near the film", "Speed near the film", "Further up", "Down"] {
            assert!(
                shows(&harness, label),
                "{label} is a row of a two-speed peel"
            );
        }
        assert!(
            !shows(&harness, "Lift speed"),
            "a stretch is named by where it runs"
        );
    }

    #[test]
    fn a_printer_holding_one_speed_names_each_move_alone() {
        let locked = PrinterTuning {
            second_stage: Some(SecondStage::default()),
            ..PrinterTuning::default()
        };
        let harness = harness(locked);
        for label in ["Lift speed", "Bottom retract speed"] {
            assert!(shows(&harness, label), "{label} names a one-speed move");
        }
        for label in ["Near the film", "Further up"] {
            assert!(!shows(&harness, label), "no stretch without a second speed");
        }
    }

    #[test]
    fn a_move_the_printer_locks_whole_has_no_heading() {
        let locked = PrinterTuning {
            second_stage: Some(SecondStage::default()),
            bottom_lift_distance_mm: Some(6.0),
            bottom_lift_speed_mm_min: Some(60.0),
            bottom_retract_speed_mm_min: Some(60.0),
            ..PrinterTuning::default()
        };
        let harness = harness(locked);
        for label in ["Bottom layers' lift", "Bottom layers' retract"] {
            assert!(!shows(&harness, label), "{label} has no row left to head");
        }
        assert!(
            shows(&harness, "Lift speed"),
            "an unlocked move keeps its rows"
        );
    }

    #[test]
    fn the_bottom_retract_runs_down_a_derived_distance_with_no_box() {
        let harness = harness(PrinterTuning::default());
        let boxes = harness
            .query_all_by_role_and_label(Role::SpinButton, "Down")
            .count();
        assert_eq!(
            boxes, 1,
            "only the normal retract has a box for its way down"
        );
        let derived = MaterialProfile::default().bottom_retract_distance_mm();
        assert!(
            shows(&harness, &format!("{derived:.2} mm")),
            "the bottom retract shows its derived {derived:.2} mm"
        );
    }

    #[test]
    fn a_second_stretch_of_no_distance_greys_out_its_speed() {
        let harness = harness(PrinterTuning::default());
        let idle = |label| {
            harness
                .query_all_by_role_and_label(Role::SpinButton, label)
                .map(|node| node.accesskit_node().is_disabled())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            idle("Speed further up"),
            [true, true],
            "the default resin's second lifts run 0 mm, so their speeds set nothing"
        );
        let mut near_film = idle("Speed near the film");
        near_film.sort_unstable();
        assert_eq!(
            near_film,
            [false, false, true, true],
            "a lift's first stretch always runs; a retract's last runs 0 mm by default"
        );
    }
}
