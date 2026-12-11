use super::list::List;
use super::rows::{InHand, Offered, Presets};

/// BUG: with a hand preset in use and nothing Auto built standing, the automatic preset was
/// listed nowhere, so it could not be picked back.
#[test]
fn an_idle_automatic_preset_is_listed_among_the_profiles() {
    let presets = Presets {
        autos: vec![Offered {
            id: "auto".to_owned(),
            name: "Automatic".to_owned(),
            weight: 0.0,
        }],
        shapes: Vec::new(),
        by_hand: Vec::new(),
    };
    let hand = InHand {
        name: "By hand".to_owned(),
        edited: false,
        in_auto: false,
        matching: None,
        auto_source: None,
        source: None,
        behind: false,
    };
    let ctx = egui::Context::default();
    crate::ui::theme::apply(&ctx);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let list = List {
            rows: &[],
            presets: &presets,
            hand: &hand,
            shaping: false,
        };
        list.show(ui, &mut Vec::new());
    });
    output.textures_delta.clear();
    let painted = output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == "Automatic")
    });
    assert!(painted, "the automatic preset is offered under Profiles");
}

/// BUG #287: a group counted every model on the plate, so a bare model picked read as
/// holding the other's supports.
#[test]
fn a_group_counts_only_the_supports_of_the_picked_models() {
    let (mut scene, [first, second]) = crate::supports::tests::two_cubes_one_supported();
    scene.select(Some(second));
    let doc = crate::state::Doc {
        scene,
        ..crate::state::Doc::default()
    };
    let mut parts = crate::panels::fixtures::Parts::of(doc, crate::workspace::Tool::Supports);
    let holds = |window: &crate::panels::Window| -> usize {
        super::rows::rows(window).iter().map(|row| row.holds).sum()
    };
    assert_eq!(
        holds(&parts.window()),
        0,
        "the picked cube holds no support"
    );
    parts.window().doc.scene.select(Some(first));
    assert_eq!(
        holds(&parts.window()),
        1,
        "the first cube holds its one support"
    );
}

/// A group a model not picked also holds stays when the picked models' supports of it go.
#[test]
fn a_group_another_model_holds_is_emptied_on_the_picked_not_dropped() {
    let row = super::rows::Row {
        group: 1,
        name: "Light".to_owned(),
        weight: 0.3,
        holds: 4,
        elsewhere: true,
        hidden: false,
        active: true,
    };
    let (act, _) = super::list::removal(2, &row);
    assert!(matches!(act, super::rows::Act::Clear(1)), "the group stays");
}

/// BUG #287: with nothing picked, a group's bin emptied it on every model on the plate.
#[test]
fn a_group_is_emptied_on_no_model_while_nothing_is_picked() {
    let (scene, [first, _]) = crate::supports::tests::two_cubes_one_supported();
    let doc = crate::state::Doc {
        scene,
        ..crate::state::Doc::default()
    };
    let mut parts = crate::panels::fixtures::Parts::of(doc, crate::workspace::Tool::Supports);
    super::apply(&mut parts.window(), vec![super::rows::Act::Clear(0)]);
    let window = parts.window();
    let kept = window.doc.scene.get(first).expect("the first cube stays");
    assert_eq!(kept.supports.group_count(0), 1, "its one support stays");
}
