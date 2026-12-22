//! A slice held back because the memory left would not hold it: what it needs, and Slice anyway.

use super::Stack;
use crate::i18n::tr;
use crate::panels::Window;
use crate::ui::{NoticeReply, icon, notice_card, theme};

pub(super) fn short_memory(stack: &mut Stack, window: &mut Window) {
    let slicing = &mut window.machine.slicing;
    let Some(figures) = slicing.held_back().map(|held| held.figures()) else {
        return;
    };
    let shown = stack.card("slice-short-memory", |ui| {
        notice_card(
            ui,
            icon::WARNING,
            theme::colors().warn,
            &tr!("notice-slice-short"),
            Some(&figures),
            Some(&tr!("notice-slice-anyway")),
            Some(&tr!("notice-put-away")),
        )
    });
    let NoticeReply { acted, closed, .. } = shown.inner;
    if acted {
        slicing.slice_anyway(&window.doc.scene, &mut window.machine.status);
    } else if closed {
        slicing.put_held_back_away();
    }
}
