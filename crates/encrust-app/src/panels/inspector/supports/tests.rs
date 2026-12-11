use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use crate::i18n::tr;
use crate::panels::fixtures::Parts;
use crate::scene::{ObjectId, Scene};
use crate::state::Doc;
use crate::workspace::Tool;

/// The Supports panel's foot over `doc`, dressed in the theme and drawn.
fn drawn(doc: Doc) -> Harness<'static, Parts> {
    let mut dressed = false;
    let mut harness = Harness::builder()
        .with_size(egui::vec2(360.0, 400.0))
        .build_ui_state(
            move |ui, parts: &mut Parts| {
                // The fonts are bound a frame after they are handed over.
                if dressed {
                    super::action(ui, &mut parts.window());
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    ui.ctx()
                        .all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
                    dressed = true;
                }
            },
            Parts::of(doc, Tool::Supports),
        );
    harness.run_steps(3);
    harness
}

/// Two cubes, supports under the first alone, with `pick` making the selection.
fn second_cube_bare(pick: impl FnOnce(&mut Scene, [ObjectId; 2])) -> Doc {
    let (mut scene, ids) = crate::supports::tests::two_cubes_one_supported();
    pick(&mut scene, ids);
    Doc {
        scene,
        ..Doc::default()
    }
}

/// BUG: once nothing was written under Grow, a greyed-out Grow gave its reason nowhere: the
/// disabled tooltip never opens on a primary that greys itself out (ADR 0421).
#[test]
fn a_greyed_out_grow_says_why_on_hover() {
    let mut harness = drawn(Doc::default());
    harness.get_by_label(&tr!("supports-grow")).hover();
    harness.run_steps(3);
    let why = tr!("supports-nothing-visible");
    harness
        .query_by_label_contains(&why)
        .expect("an empty plate is why Grow cannot run, shown on hover");
}

/// BUG #287: the panel summed the plate, so a bare model read as supported.
#[test]
fn a_picked_bare_model_reads_as_unsupported_beside_a_supported_one() {
    let harness = drawn(second_cube_bare(|scene, [_, second]| {
        scene.select(Some(second));
    }));
    assert!(
        harness.query_by_label(&tr!("supports-grow")).is_some(),
        "the picked cube has no supports, so Grow reads as a first run"
    );
}

/// BUG #287: with nothing picked, Grow acted on every model on the plate.
#[test]
fn nothing_picked_greys_grow_out_and_says_pick_a_model() {
    let mut harness = drawn(second_cube_bare(|scene, _| scene.clear_selection()));
    let label = tr!("supports-grow");
    let grow = harness.get_by_label(&label);
    assert!(grow.accesskit_node().is_disabled(), "Grow waits for a pick");
    grow.hover();
    harness.run_steps(3);
    harness
        .query_by_label_contains(&tr!("supports-pick-a-model"))
        .expect("Grow says on hover that a model must be picked");
}
