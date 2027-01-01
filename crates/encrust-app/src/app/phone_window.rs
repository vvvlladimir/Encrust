//! Where the cards stand at a phone's width, and its sheet under a finger (ADR 0514).

use egui::{Event, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

use super::SlicerApp;
use super::states::{
    SETTLE_FRAMES, app, area, drawn, open_resin, panel, with_machines, with_nothing,
};
use crate::i18n::tr;
use crate::settings::Calculator;
use crate::shortcuts::{Action, act};
use crate::ui::window_frame::Pane;
use crate::workspace::Tool;

const UPRIGHT: egui::Vec2 = vec2(402.0, 780.0);
const ON_ITS_SIDE: egui::Vec2 = vec2(874.0, 402.0);

fn phone(size: egui::Vec2) -> Harness<'static, SlicerApp> {
    let mut app = app(true);
    app.view.options.started = true;
    drawn(Harness::builder().with_size(size), app)
}

fn pick(harness: &mut Harness<'_, SlicerApp>, tool: Tool) {
    act(&mut harness.state_mut().window(), Action::Pick(tool));
    harness.run_steps(SETTLE_FRAMES);
}

/// A finger down at `from`, slowly to `to`, held there and lifted.
fn drag(harness: &mut Harness<'_, SlicerApp>, from: Pos2, to: Pos2) {
    let press = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    harness.event(Event::PointerMoved(from));
    harness.event(press(from, true));
    harness.run_steps(1);
    for step in 1..=20 {
        harness.event(Event::PointerMoved(from.lerp(to, step as f32 / 20.0)));
        harness.run_steps(1);
    }
    harness.run_steps(20);
    harness.event(press(to, false));
    harness.run_steps(SETTLE_FRAMES);
}

fn grip(sheet: Rect) -> Pos2 {
    pos2(sheet.center().x, sheet.top() + crate::ui::GRIP_H / 2.0)
}

#[test]
fn a_tool_takes_the_foot_of_the_stage_and_leaves_its_upper_half() {
    let mut harness = phone(UPRIGHT);
    let tools = panel(&harness, "phone-tools").expect("the tools are drawn");
    pick(&mut harness, Tool::Supports);
    let sheet = panel(&harness, "phone-sheet").expect("the sheet is out");
    assert_eq!(
        panel(&harness, "phone-tools"),
        Some(tools),
        "the tools stay"
    );
    assert!((sheet.bottom() - tools.top()).abs() < 1.0, "{sheet:?}");
    let middle = tools.top() / 2.0;
    assert!(sheet.top() >= middle, "{sheet:?} over {middle}");
}

#[test]
fn a_sheet_is_drawn_up_by_its_grip_and_put_away_by_it() {
    let mut harness = phone(UPRIGHT);
    pick(&mut harness, Tool::Supports);
    let half = panel(&harness, "phone-sheet").expect("the sheet is out");
    drag(&mut harness, grip(half), pos2(half.center().x, 120.0));
    let tall = panel(&harness, "phone-sheet").expect("the sheet stays out");
    assert!(tall.height() > half.height() + 100.0, "{tall:?}");
    drag(&mut harness, grip(tall), pos2(tall.center().x, 690.0));
    let app = harness.state();
    assert!(!app.view.options.inspector, "put away");
    assert_eq!(app.tool, Tool::Position, "and its tool with it");
}

/// BUG: a sheet shorter than 0.6 of the half went away at a touch of its grip.
#[test]
fn a_short_sheet_stays_at_a_tap_or_a_nudge_of_its_grip() {
    let mut harness = phone(UPRIGHT);
    harness.state_mut().window().show_models(true);
    harness.run_steps(SETTLE_FRAMES);
    let sheet = panel(&harness, "phone-sheet").expect("the sheet is out");
    assert!(
        sheet.height() < 200.0,
        "one model is a short sheet: {sheet:?}"
    );
    let at = grip(sheet);
    for to in [at, at + vec2(0.0, 12.0), at - vec2(0.0, 30.0)] {
        drag(&mut harness, at, to);
        assert!(
            harness.state_mut().window().models_out(),
            "let go at {to:?}"
        );
    }
    drag(&mut harness, at, at + vec2(0.0, sheet.height() * 0.7));
    assert!(!harness.state_mut().window().models_out(), "put away");
}

/// BUG: the phone's bar had no sign of an update, which the wide one shows.
/// BUG: under the widest phones the foot was a tablet's, Prepare for print named in it.
#[test]
fn the_foot_is_a_phones_as_far_as_its_tools_are() {
    let harness = phone(vec2(crate::ui::theme::PHONE_W - 1.0, 780.0));
    assert!(panel(&harness, "phone-tools").is_some(), "a phone's layout");
    let foot = area(&harness, "narrow-foot").width();
    let slice = harness.get_by_label_contains("Slice to").rect().width();
    let share = slice / foot;
    assert!((0.34..=0.42).contains(&share), "40 % of a line, {share}");
}

#[test]
fn an_update_waiting_is_told_in_the_bar_of_a_phone() {
    let mut harness = phone(vec2(360.0, 780.0));
    let name = tr!("app-version", version = "9.0.0");
    assert!(harness.query_by_label(&name).is_none());
    let offer = crate::updates::feed::tests::an_offer("9.0.0");
    harness.state_mut().machine.updates.stage = crate::updates::Stage::Offered(offer);
    harness.run_steps(SETTLE_FRAMES);
    let badge = harness.get_by_label(&name).rect();
    let more = harness.get_by_label(&tr!("bar-more")).rect();
    assert!(
        badge.right() <= more.right() && badge.left() > 0.0,
        "{badge:?}"
    );
    assert!(!badge.intersects(more), "{badge:?} over {more:?}");
    harness.get_by_label(&name).click();
    harness.run_steps(SETTLE_FRAMES);
    assert!(harness.state().machine.updates.sheet, "a press opens it");
}

#[test]
fn the_models_sheet_goes_when_a_tool_comes() {
    let mut harness = phone(UPRIGHT);
    harness.state_mut().window().show_models(true);
    harness.run_steps(SETTLE_FRAMES);
    assert!(harness.state_mut().window().models_out());
    pick(&mut harness, Tool::Hollow);
    assert!(!harness.state_mut().window().models_out());
}

#[test]
fn a_phone_on_its_side_has_its_cards_beside_each_other() {
    let mut harness = phone(ON_ITS_SIDE);
    pick(&mut harness, Tool::Supports);
    let ids = ["layer-strip", "narrow-foot", "inspector", "tool-row"];
    let cards = ids.map(|id| (id, area(&harness, id)));
    for (index, (name, card)) in cards.iter().enumerate() {
        assert!(card.bottom() <= ON_ITS_SIDE.y, "{name} ends at {card:?}");
        for (other, beside) in &cards[index + 1..] {
            assert!(!card.intersects(*beside), "{name} over {other}");
        }
    }
}

/// BUG: the foot and the notices were squeezed into what the models' card left beside it.
#[test]
fn the_models_of_a_phone_on_its_side_leave_the_foot_its_whole_width() {
    let mut harness = phone(ON_ITS_SIDE);
    crate::profiles::clear_printer(&mut harness.state_mut().window());
    harness.run_steps(SETTLE_FRAMES);
    let foot = area(&harness, "narrow-foot");
    let notice = egui::Id::new("stage-notice").with("unready");
    harness.state_mut().window().show_models(true);
    harness.run_steps(SETTLE_FRAMES);
    let models = area(&harness, "models");
    assert_eq!(area(&harness, "narrow-foot"), foot, "the foot stays put");
    let told = (harness.ctx).memory(|memory| memory.area_rect(notice));
    let told = told.expect("the notice is drawn");
    assert!(told.left() < models.right(), "{told:?} beside {models:?}");
    assert!(models.bottom() <= told.top(), "{models:?} over {told:?}");
}

#[test]
fn a_notch_moves_the_cards_and_not_the_ground() {
    let (mut app, notch) = (app(true), 62.0);
    app.view.options.started = true;
    let mut harness = drawn(Harness::builder().with_size(ON_ITS_SIDE), app);
    let sides = egui::Margin::symmetric(62, 0);
    harness.input_mut().safe_area_insets = Some(egui::SafeAreaInsets(sides.into()));
    harness.run_steps(SETTLE_FRAMES);
    let clear = harness.ctx.content_rect();
    assert_eq!(clear.width(), ON_ITS_SIDE.x - 2.0 * notch);
    for id in ["layer-strip", "narrow-foot", "tool-row", "models-button"] {
        let card = area(&harness, id);
        assert!(clear.x_range().contains(card.left()), "{id} at {card:?}");
        assert!(clear.x_range().contains(card.right()), "{id} at {card:?}");
    }
    let bar = panel(&harness, "title").expect("the top bar is drawn");
    assert!(bar.width() > clear.width(), "{bar:?} runs under the notch");
}

/// BUG: a band of the page's own colour stood under the tools, which looked cut off by it.
#[test]
fn the_tools_ground_runs_on_under_the_home_indicator() {
    let mut harness = phone(UPRIGHT);
    let over = panel(&harness, "phone-tools").expect("the tools are drawn");
    let foot = egui::Margin {
        bottom: 14,
        ..egui::Margin::ZERO
    };
    harness.input_mut().safe_area_insets = Some(egui::SafeAreaInsets(foot.into()));
    harness.run_steps(SETTLE_FRAMES);
    let tools = panel(&harness, "phone-tools").expect("the tools are drawn");
    // A point either way is the panel's own rule.
    let (foot, risen) = (tools.bottom() - over.bottom(), over.top() - tools.top());
    assert!(foot.abs() <= 1.0, "{tools:?} was {over:?}");
    assert!((risen - 14.0).abs() <= 1.0, "{tools:?} was {over:?}");
}

/// BUG: the half laid out past the screen's edge widened the window, which then moved aside.
#[test]
fn a_window_shown_a_half_at_a_time_stays_on_the_screen() {
    let app = with_nothing(app(false), true);
    let mut harness = drawn(Harness::builder().with_size(UPRIGHT), app);
    for pane in [Pane::Page, Pane::List] {
        harness.state_mut().machine.settings.pane = pane;
        harness.run_steps(SETTLE_FRAMES);
        let window = area(&harness, "machine-and-resin");
        assert!(window.width() <= UPRIGHT.x, "{pane:?} at {window:?}");
    }
}

/// BUG: each box of the shrinkage calculator took three cells of its grid, so the card ran
/// off a phone, and on a desktop its heads and close cross stood short of the boxes.
#[test]
fn both_calculators_fit_their_card_with_heads_over_their_boxes() {
    let wide = vec2(1280.0, 800.0);
    let turned = vec2(320.0, 568.0);
    let ways = [
        vec![UPRIGHT],
        vec![vec2(320.0, 780.0)],
        vec![wide],
        vec![wide, turned],
        vec![vec2(568.0, 320.0), turned],
    ];
    for which in [Calculator::Shrinkage, Calculator::LayerTime] {
        for sizes in &ways {
            let mut app = with_machines(app(false), "calculator");
            open_resin(&mut app);
            app.machine.settings.calculators.open = Some(which);
            let mut harness = drawn(Harness::builder().with_size(sizes[0]), app);
            for size in sizes {
                harness.set_size(*size);
                harness.run_steps(SETTLE_FRAMES);
                calculator_fits(&harness, which, *size);
            }
        }
    }
}

/// BUG: with its unit moved to the head, a box lost the two decimals of every millimetre.
#[test]
fn the_shrinkage_calculator_shows_its_sizes_at_two_decimals() {
    let mut app = with_machines(app(false), "calculator-decimals");
    open_resin(&mut app);
    app.machine.settings.calculators.open = Some(Calculator::Shrinkage);
    let mut harness = drawn(Harness::builder().with_size(vec2(1280.0, 800.0)), app);
    harness.run_steps(SETTLE_FRAMES);
    for head in [tr!("comp-drawn"), tr!("comp-measured")] {
        let name = format!("{head} X");
        let field = harness.get_by_label(&name);
        assert_eq!(field.value().as_deref(), Some("20.00"), "{head}");
    }
}

/// BUG: on the narrowest phone the heads over the sizes were cut short, their unit first.
#[test]
fn the_heads_of_the_shrinkage_calculator_keep_their_unit_on_the_narrowest_phone() {
    use crate::ui::{text_w, theme};
    let mut app = with_machines(app(false), "calculator-heads");
    open_resin(&mut app);
    app.machine.settings.calculators.open = Some(Calculator::Shrinkage);
    let mut harness = drawn(Harness::builder().with_size(vec2(320.0, 780.0)), app);
    harness.run_steps(SETTLE_FRAMES);
    let card = area(&harness, "compensation-calculator");
    let painter = harness.ctx.debug_painter();
    let unit = format!("({})", tr!("unit-mm"));
    let labels = harness.query_all_by_role(egui::accesskit::Role::Label);
    let mut seen = 0;
    for head in labels.filter(|node| card.contains_rect(node.rect())) {
        let text = head.value().unwrap_or_default();
        let Some(name) = text.strip_suffix(&unit) else {
            continue;
        };
        let whole =
            text_w(&painter, name, theme::label()) + text_w(&painter, &unit, theme::small());
        let drawn = head.rect().width();
        assert!(drawn + 1.0 >= whole, "{text} is {drawn} wide of {whole}");
        seen += 1;
    }
    assert_eq!(seen, 2, "a unit for each column of sizes");
}

/// BUG: the seconds of a print's time ran out of their box and over the minutes beside it.
#[test]
fn the_seconds_of_a_print_stand_within_their_box() {
    let mut app = with_machines(app(false), "calculator-clock");
    open_resin(&mut app);
    let calculators = &mut app.machine.settings.calculators;
    calculators.open = Some(Calculator::LayerTime);
    calculators.actual = [99, 59, 59];
    let mut harness = drawn(Harness::builder().with_size(vec2(1280.0, 800.0)), app);
    harness.run_steps(SETTLE_FRAMES);
    let left = |part: String| {
        let name = format!("{} {part}", tr!("comp-actual"));
        harness.get_by_label(&name).rect().left()
    };
    let minutes = left(tr!("comp-minutes"));
    let pitch = minutes - left(tr!("comp-hours"));
    // A figure wider than its box starts left of it, short of an even step.
    let step = left(tr!("comp-seconds")) - minutes;
    assert!((step - pitch).abs() <= 1.0, "{step} after {pitch}");
}

fn calculator_fits(harness: &Harness<'_, SlicerApp>, which: Calculator, size: egui::Vec2) {
    use crate::ui::theme;
    use crate::ui::theme::layout::settings_compensation::CALCULATOR_W;
    let card = area(harness, "compensation-calculator");
    let frame = crate::ui::card()
        .inner_margin(theme::PANEL_MARGIN)
        .total_margin();
    let most = crate::ui::dialog_width(&harness.ctx, CALCULATOR_W) + frame.sum().x;
    let at = format!("{which:?} at {size:?}: {card:?}");
    assert!(card.width() <= most + 0.5, "{at}");
    assert!(card.left() >= 0.0 && card.right() <= size.x, "{at}");
    let close = crate::ui::close_tip();
    let crosses = harness.query_all_by_label(&close);
    let cross = crosses
        .map(|node| node.rect())
        .find(|it| card.contains_rect(*it));
    let cross = cross.expect("the card has its cross");
    let short = card.right() - frame.right - cross.right();
    assert!(short.abs() <= 1.0, "{at}: {cross:?}");
    if which == Calculator::Shrinkage {
        for head in [tr!("comp-drawn"), tr!("comp-measured")] {
            let over = harness.get_by(|node| {
                node.role() == egui::accesskit::Role::Label
                    && node.value().is_some_and(|text| text.starts_with(&head))
            });
            let over = over.rect();
            let field = harness.get_by_label(&format!("{head} X")).rect();
            let off = over.left() - field.left();
            assert!(off.abs() <= 1.0, "{at}: {head} {over:?} over {field:?}");
        }
    }
}
