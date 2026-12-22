//! Where the cards of a narrow window stand as a tool's or the models' card opens (ADR 0514).

use egui_kittest::Harness;

use super::SlicerApp;
use super::states::{SETTLE_FRAMES, app, drawn};
use crate::shortcuts::{Action, act};
use crate::status::Status;
use crate::ui::theme;
use crate::workspace::Tool;

fn upright() -> Harness<'static, SlicerApp> {
    narrow(820.0)
}

fn narrow(width: f32) -> Harness<'static, SlicerApp> {
    let mut app = app(true);
    app.view.options.started = true;
    drawn(Harness::builder().with_size(egui::vec2(width, 1180.0)), app)
}

fn area(harness: &Harness<'_, SlicerApp>, id: &str) -> egui::Rect {
    let area = (harness.ctx).memory(|memory| memory.area_rect(egui::Id::new(id)));
    area.unwrap_or_else(|| panic!("{id} is drawn"))
}

/// BUG: the view tools stood beside the models card, so they jumped aside as it opened.
#[test]
fn the_view_tools_stay_put_while_the_models_card_opens() {
    let mut harness = upright();
    let before = area(&harness, "view-tools");
    harness.state_mut().window().show_models(true);
    harness.run_steps(SETTLE_FRAMES);
    assert_eq!(area(&harness, "view-tools"), before);
    assert!(area(&harness, "models").bottom() <= before.top());
}

/// BUG: with a tool's card out the hint bar was drawn under it.
#[test]
fn the_hint_bar_stands_against_the_left_edge_or_the_tool_card() {
    let mut harness = upright();
    let (hints, row) = (area(&harness, "hint-bar"), area(&harness, "tool-row"));
    let off = hints.left() - row.left();
    assert!(off.abs() < 1.0, "{off} from the row's left");
    act(
        &mut harness.state_mut().window(),
        Action::Pick(Tool::Supports),
    );
    harness.run_steps(SETTLE_FRAMES);
    let (hints, card) = (area(&harness, "hint-bar"), area(&harness, "inspector"));
    let gap = hints.left() - card.right();
    assert!(
        (gap - theme::FLOAT_GAP).abs() < 1.0,
        "{gap} beside {card:?}"
    );
}

#[test]
fn the_models_card_stands_level_with_the_tools_where_it_clears_them() {
    for (width, level) in [(820.0, true), (590.0, false)] {
        let mut harness = narrow(width);
        harness.state_mut().window().show_models(true);
        harness.run_steps(SETTLE_FRAMES);
        let (card, row) = (area(&harness, "models"), area(&harness, "tool-row"));
        assert_eq!(card.top() == row.top(), level, "{card:?} by {row:?}");
        assert!(!card.intersects(row), "{card:?} over {row:?}");
    }
}

/// BUG: a notice was squeezed between the tool's card and the view tools to a few letters.
#[test]
fn a_notice_keeps_its_width_under_a_tool_card() {
    let mut harness = narrow(590.0);
    let told = |harness: &mut Harness<'_, SlicerApp>| {
        harness.state_mut().machine.status = Status::Error("The file would not open".into());
        harness.run_steps(SETTLE_FRAMES);
        let id = egui::Id::new("stage-notice").with("message");
        harness.ctx.memory(|memory| memory.area_rect(id))
    };
    let before = told(&mut harness).expect("the message is shown");
    act(
        &mut harness.state_mut().window(),
        Action::Pick(Tool::Position),
    );
    let under = told(&mut harness).expect("the message still stands");
    let card = area(&harness, "inspector");
    assert!((under.width() - before.width()).abs() < 1.0, "{under:?}");
    assert!(card.bottom() <= under.top(), "{card:?} over {under:?}");
}
