use std::cell::Cell;

use super::ends_typing;

#[test]
fn an_item_waits_one_frame_for_the_field_being_typed_in() {
    let ctx = egui::Context::default();
    let field = egui::Id::new("field");
    let waited = Cell::new(false);
    assert!(!ends_typing(&ctx, &waited), "nothing is typed in");
    ctx.memory_mut(|memory| memory.request_focus(field));
    assert!(
        ends_typing(&ctx, &waited),
        "the field keeps its value first"
    );
    assert_eq!(ctx.memory(egui::Memory::focused), None, "it lost the focus");
    ctx.memory_mut(|memory| memory.request_focus(field));
    assert!(!ends_typing(&ctx, &waited), "a field asking for it back");
}
