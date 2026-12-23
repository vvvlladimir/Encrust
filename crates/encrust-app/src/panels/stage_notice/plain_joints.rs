//! A cut into parts held back because some of its cuts would take no joint: which, and Cut
//! anyway.

use super::Stack;
use crate::i18n::tr;
use crate::panels::Window;
use crate::status::Status;
use crate::ui::{NoticeReply, icon, notice_card, theme};
use crate::workspace::Tool;

/// The cuts a cut into parts asked for would leave without their joint, while it waits.
pub(super) fn plain_joints(stack: &mut Stack, window: &mut Window) {
    let parts = &window.tools.cut.parts;
    let Some(cuts) = parts
        .plain_cuts()
        .filter(|_| window.tool.card() == Tool::Cut)
    else {
        return;
    };
    let count = cuts.len();
    let text = tr!("notice-cut-plain", count = count);
    let numbers: Vec<String> = cuts.iter().map(|at| (at + 1).to_string()).collect();
    let detail = tr!(
        "notice-cut-plain-which",
        count = count,
        cuts = numbers.join(", ")
    );
    let (anyway, close) = (tr!("notice-cut-anyway"), tr!("notice-put-away"));
    let shown = stack.card("cut-plain-joints", |ui| {
        let tint = theme::colors().warn;
        notice_card(
            ui,
            icon::WARNING,
            tint,
            &text,
            Some(&detail),
            Some(&anyway),
            Some(&close),
        )
    });
    let NoticeReply { acted, closed, .. } = shown.inner;
    let cut = &mut window.tools.cut;
    if acted {
        let joints = cut.joints();
        if let Err(error) = cut.parts.cut_anyway(&window.doc.scene, &joints) {
            window.machine.status = Status::failed(&error);
        }
    } else if closed {
        cut.parts.keep_whole();
    }
}
