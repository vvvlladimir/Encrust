use egui::{Id, Pos2, Rect, Vec2, pos2, vec2};

use super::ball::{Ball, Clump, gather};
use super::drift::Drift;
use super::hand::Hand;
use super::{STEP_S, Snow};

const PAGE: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 800.0));
/// A ledge in the middle of the page, its top at 400.
const LEDGE: Rect = Rect::from_min_max(pos2(200.0, 400.0), pos2(800.0, 500.0));

fn ledge() -> Id {
    Id::new("ledge")
}

/// A page with one ledge on it, `depth` deep in snow, and none falling.
fn page(depth: f32) -> Snow {
    let mut snow = Snow::default();
    snow.ledge(ledge(), LEDGE);
    snow.drifts[0].shown = true;
    snow.drifts[0].heights.fill(depth);
    snow
}

/// Puts a ball of `radius` at `at`, moving at `velocity`.
fn drop_ball(snow: &mut Snow, at: Pos2, velocity: Vec2, radius: f32) -> u64 {
    let id = snow.next_ball;
    snow.next_ball += 1;
    snow.balls.push(Ball {
        id,
        at,
        velocity,
        area: std::f32::consts::PI * radius * radius,
        angle: 0.0,
        on: None,
        still: false,
    });
    id
}

fn run(snow: &mut Snow, seconds: f32) {
    for _ in 0..(seconds / STEP_S) as usize {
        snow.step(PAGE);
    }
}

/// All the snow there is, points squared.
fn whole(snow: &Snow) -> f32 {
    snow.drifts.iter().map(Drift::area).sum::<f32>()
        + snow.balls.iter().map(|ball| ball.area).sum::<f32>()
        + snow.clumps.iter().map(|clump| clump.area).sum::<f32>()
}

fn assert_kept(snow: &Snow, before: f32) {
    let now = whole(snow);
    assert!(
        (now - before).abs() < before * 1e-2,
        "{before} of snow became {now}"
    );
}

#[test]
fn a_heap_slides_to_the_angle_snow_stands_at() {
    let mut snow = page(0.0);
    snow.drifts[0].add(500.0, 6.0, 3000.0);
    run(&mut snow, 20.0);
    assert_kept(&snow, 3000.0);
    let drift = &snow.drifts[0];
    // A triangle of slope 0.78 and area 3000 is sqrt(3000 * 0.78) = 48.4 high.
    let peak = drift.depth_at(500.0);
    assert!((peak - 48.4).abs() < 3.0, "a heap {peak} high, not 48.4");
}

#[test]
fn snow_too_deep_at_an_end_falls_off_it() {
    let mut snow = page(30.0);
    run(&mut snow, 10.0);
    let drift = &snow.drifts[0];
    assert!(drift.heights[0] < 3.0, "the end slid off");
    assert!(drift.depth_at(500.0) > 29.0, "the middle stayed");
    assert!(snow.clumps.is_empty(), "what fell past the page is gone");
}

#[test]
fn a_ledge_keeps_its_snow_through_a_new_width() {
    let mut snow = page(5.0);
    let before = whole(&snow);
    snow.ledge(ledge(), LEDGE.with_max_x(500.0));
    assert_kept(&snow, before);
    snow.ledge(ledge(), LEDGE);
    assert_kept(&snow, before);
}

#[test]
fn a_ledge_out_of_sight_drops_no_snow() {
    let mut snow = page(30.0);
    snow.drifts[0].shown = false;
    let before = snow.drifts[0].heights.clone();
    run(&mut snow, 10.0);
    assert!(snow.clumps.is_empty(), "nothing falls from nowhere");
    assert_eq!(snow.drifts[0].heights, before);
}

#[test]
fn a_ball_set_down_gently_lies_still_and_stays() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 340.0), Vec2::ZERO, 10.0);
    run(&mut snow, 120.0);
    let ball = snow.balls.first().expect("a gentle drop breaks nothing");
    assert!(ball.still, "it came to rest");
    assert!((ball.foot().y - 400.0).abs() < 0.1, "on the ledge's top");
}

#[test]
fn a_ball_dropped_from_high_breaks_into_as_much_snow() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 20.0), Vec2::ZERO, 10.0);
    let before = whole(&snow);
    run(&mut snow, 3.0);
    assert!(snow.balls.is_empty(), "a fall of 370 breaks it");
    assert_kept(&snow, before);
    assert!(snow.drifts[0].area() > before * 0.9, "back on the ledge");
}

#[test]
fn a_ball_thrown_at_the_side_breaks() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 300.0), vec2(2500.0, -200.0), 10.0);
    run(&mut snow, 0.5);
    assert!(snow.balls.is_empty());
}

#[test]
fn the_fastest_ball_does_not_fall_through_a_ledge() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 380.0), vec2(0.0, 3000.0), 4.0);
    let before = whole(&snow);
    run(&mut snow, 2.0);
    assert_kept(&snow, before);
}

#[test]
fn under_the_last_ledge_a_ball_is_gone() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(100.0, 500.0), Vec2::ZERO, 10.0);
    run(&mut snow, 3.0);
    assert!(snow.balls.is_empty() && snow.clumps.is_empty());
}

#[test]
fn a_rolled_ball_takes_its_snow_from_the_drift() {
    let mut snow = page(8.0);
    let before = whole(&snow);
    snow.scrape(pos2(300.0, 396.0));
    let id = snow.hand.held().expect("8 points of snow make a ball");
    let small = snow.balls[0].area;
    for x in 300..700 {
        snow.carry(id, pos2(x as f32, 396.0));
    }
    assert_kept(&snow, before);
    assert!(snow.balls[0].area > 4.0 * small, "it grew as it rolled");
}

#[test]
fn a_bigger_ball_takes_up_less_of_the_snow_it_rolls_over() {
    let taken = |radius: f32| {
        let mut snow = page(8.0);
        drop_ball(&mut snow, pos2(500.0, 400.0 - radius), Vec2::ZERO, radius);
        let was = snow.balls[0].area;
        gather(&mut snow.balls[0], &mut snow.drifts[0], 400.0);
        let swept = 100.0 + 2.0 * (radius * 0.7).max(5.0);
        (snow.balls[0].area - was) / swept
    };
    assert!(taken(10.0) > 1.5 * taken(60.0));
    assert!(taken(60.0) > 0.0, "and never stops growing");
}

#[test]
fn a_bare_ledge_gives_no_ball() {
    let mut snow = page(0.2);
    let before = whole(&snow);
    snow.scrape(pos2(300.0, 399.0));
    assert!(snow.balls.is_empty() && !snow.hand.is_holding());
    assert_kept(&snow, before);
}

#[test]
fn a_ball_let_go_flies_the_way_it_was_thrown() {
    let mut snow = page(0.0);
    let id = drop_ball(&mut snow, pos2(500.0, 200.0), Vec2::ZERO, 10.0);
    snow.hand = Hand::Holding(id);
    snow.let_go(vec2(300.0, -100.0));
    run(&mut snow, 0.1);
    assert!((snow.balls[0].at.x - 530.0).abs() < 4.0, "300 a second");
}

#[test]
fn balls_stack_into_a_snowman() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 379.0), Vec2::ZERO, 20.0);
    drop_ball(&mut snow, pos2(502.0, 340.0), Vec2::ZERO, 12.0);
    run(&mut snow, 5.0);
    assert_eq!(snow.balls.len(), 2);
    let (low, high) = (&snow.balls[0], &snow.balls[1]);
    let apart = low.at.distance(high.at);
    assert!((apart - 32.0).abs() < 1.0, "{apart} apart, not 32");
    assert!((low.at.x - high.at.x).abs() < 5.0, "one over the other");
    assert!(snow.balls.iter().all(|ball| ball.still), "both at rest");
}

#[test]
fn a_leaning_stack_of_three_comes_to_rest() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 379.0), Vec2::ZERO, 20.0);
    drop_ball(&mut snow, pos2(498.0, 344.0), Vec2::ZERO, 14.0);
    drop_ball(&mut snow, pos2(496.0, 320.0), Vec2::ZERO, 9.0);
    run(&mut snow, 5.0);
    assert_eq!(snow.balls.len(), 3);
    assert!(snow.balls.iter().all(|ball| ball.still), "all at rest");
    assert!(!snow.is_lively(), "so the window can sleep");
}

#[test]
fn a_big_ball_does_not_press_a_small_one_through_the_ledge() {
    let mut snow = page(0.0);
    let small = drop_ball(&mut snow, pos2(500.0, 395.0), Vec2::ZERO, 5.0);
    let big = drop_ball(&mut snow, pos2(420.0, 360.0), Vec2::ZERO, 40.0);
    snow.hand = Hand::Holding(big);
    for x in (420..=600).step_by(20) {
        snow.carry(big, pos2(x as f32, 360.0));
        snow.step(PAGE);
    }
    run(&mut snow, 0.2);
    let small = snow.balls.iter().find(|ball| ball.id == small);
    let foot = small.expect("it is still on the ledge").foot().y;
    assert!(foot < 400.5, "its foot is at {foot}, under the top at 400");
}

#[test]
fn a_fast_ball_leaving_over_the_end_still_lands_where_it_crossed() {
    let mut snow = page(0.0);
    let velocity = vec2(2400.0, 600.0);
    drop_ball(&mut snow, pos2(785.0, 394.0), velocity, 4.0);
    snow.step(PAGE);
    let ball = &snow.balls[0];
    assert_eq!(ball.on, Some(ledge()), "it crossed the top at 793");
}

#[test]
fn a_ball_rolls_off_the_end() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(780.0, 390.0), vec2(300.0, 0.0), 10.0);
    run(&mut snow, 0.3);
    assert!(snow.balls[0].at.x > 800.0 && snow.balls[0].on.is_none());
}

#[test]
fn a_ball_moves_with_the_ledge_it_lies_on() {
    let mut snow = page(0.0);
    drop_ball(&mut snow, pos2(500.0, 385.0), Vec2::ZERO, 10.0);
    run(&mut snow, 1.0);
    snow.ledge(ledge(), LEDGE.translate(vec2(0.0, -120.0)));
    run(&mut snow, 0.1);
    let foot = snow.balls[0].foot().y;
    assert!((foot - 280.0).abs() < 0.1, "scrolled along to {foot}");
}

#[test]
fn a_clump_lands_as_snow() {
    let mut snow = page(0.0);
    snow.clumps.push(Clump {
        at: pos2(500.0, 300.0),
        velocity: Vec2::ZERO,
        area: 40.0,
    });
    run(&mut snow, 1.0);
    assert!(snow.clumps.is_empty());
    assert_kept(&snow, 40.0);
}

#[test]
fn a_minute_of_snowfall_covers_a_ledge() {
    let mut snow = page(0.0);
    snow.flakes.falling = true;
    snow.flakes.fill(PAGE, &mut snow.rng);
    run(&mut snow, 60.0);
    let depth = snow.drifts[0].area() / LEDGE.width();
    assert!((2.0..14.0).contains(&depth), "{depth} deep after a minute");
}

/// A page drawn by egui: a button with snow on it, as a tile of the start page is.
fn shown(snow: Snow) -> egui_kittest::Harness<'static, (Snow, usize)> {
    egui_kittest::Harness::builder()
        .with_size(PAGE.size())
        .build_ui_state(
            |ui, (snow, clicks): &mut (Snow, usize)| {
                snow.show_behind(ui);
                let tile = ui.interact(LEDGE, Id::new("tile"), egui::Sense::click());
                *clicks += usize::from(tile.clicked());
                snow.ledge(ledge(), LEDGE);
                snow.show(ui, PAGE);
            },
            (snow, 0),
        )
}

/// Presses at `from` and lets go at `to`, in as many frames between as `moves` says.
fn press(
    harness: &mut egui_kittest::Harness<'static, (Snow, usize)>,
    (from, to): (Pos2, Pos2),
    moves: usize,
) {
    let button = |pos: Pos2, pressed: bool| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    harness.event(egui::Event::PointerMoved(from));
    harness.step();
    harness.event(button(from, true));
    harness.step();
    for step in 1..=moves {
        let at = from.lerp(to, step as f32 / moves as f32);
        harness.event(egui::Event::PointerMoved(at));
        harness.step();
    }
    harness.event(button(to, false));
    harness.step();
}

#[test]
fn a_click_through_the_snow_reaches_what_it_lies_on() {
    let mut harness = shown(page(8.0));
    let at = pos2(500.0, 401.0);
    press(&mut harness, (at, at), 0);
    assert_eq!(harness.state().1, 1, "the tile was clicked");
    assert!(harness.state().0.balls.is_empty(), "and no ball made");
}

#[test]
fn a_drag_along_the_snow_rolls_a_ball_and_clicks_nothing() {
    let mut harness = shown(page(8.0));
    press(&mut harness, (pos2(400.0, 401.0), pos2(600.0, 396.0)), 20);
    assert_eq!(harness.state().1, 0, "a drag is no click");
    assert_eq!(harness.state().0.balls.len(), 1);
}
