//! Why a carried support may not stand where the cursor puts it, beside the cursor or over the
//! finger (ADR 0437).

use core_supports::Refused;

use crate::i18n::tr;
use crate::panels::Window;
use crate::ui::theme;

use super::held::held_plate;

/// The reason the support in hand is refused, if it is.
pub(super) fn draw_refusal(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some(why) = window
        .tools
        .supports
        .carry
        .as_ref()
        .and_then(|carry| carry.refused)
    else {
        return;
    };
    // A handle's drag writes its amount on the first line.
    let line = u8::from(window.view.gizmo.drag().is_some());
    let told = (refusal_reason(why), theme::colors().danger);
    held_plate(ui, viewport, line, told);
}

/// What `why` says to the hand.
fn refusal_reason(why: Refused) -> String {
    match why {
        Refused::Collides => tr!("supports-refused-collides"),
        Refused::Leans => tr!("supports-refused-leans"),
        Refused::NoFooting => tr!("supports-refused-no-footing"),
        Refused::NoHold => tr!("supports-refused-no-hold"),
        Refused::TooLong => tr!("supports-refused-too-long"),
    }
}
