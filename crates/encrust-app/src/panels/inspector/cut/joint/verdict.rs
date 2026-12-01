//! What of the joint goes in, what is built otherwise than set, and what would fit.

use core_joint::{Fit, JointKind};

use crate::cut::joint_notes::{change_notes, refused_notes, rod_note, some_fit, unjoined};
use crate::i18n::tr;
use crate::job::FitRead;
use crate::ui::{icon, notice, theme};

/// The verdict on what was read of the joint on the cut, and what its kind asks of the resin.
pub(super) fn read(ui: &mut egui::Ui, kind: JointKind, read: Option<&FitRead>) {
    match read {
        Some(FitRead::Fits(shown)) => fits(ui, kind, &shown.fit),
        Some(FitRead::Unjoined(why)) => notice(
            ui,
            icon::ERROR,
            theme::colors().danger,
            &tr!("cut-fit-unjoined"),
            &unjoined(why),
        ),
        Some(FitRead::Nothing) | None => {}
    }
    if kind == JointKind::Ball {
        let (title, why) = (tr!("cut-ball-brittle"), tr!("cut-ball-brittle-why"));
        notice(ui, icon::WARNING, theme::colors().warn, &title, &why);
    }
}

fn fits(ui: &mut egui::Ui, kind: JointKind, fit: &Fit) {
    if fit.asked == 0 {
        return;
    }
    let colors = theme::colors();
    if fit.placed == 0 {
        let mut why = vec![tr!("cut-fit-none-why")];
        why.extend(refused_notes(fit));
        if fit.most.is_empty() && kind != JointKind::Key {
            why.push(tr!("cut-fit-try-key"));
        }
        let title = tr!("cut-fit-none");
        notice(ui, icon::ERROR, colors.danger, &title, &why.join("\n"));
        return;
    }
    if let Some(length) = rod_note(fit) {
        notice(
            ui,
            icon::MEASURE,
            colors.text_mid,
            &tr!("cut-rod-cut"),
            &length,
        );
    }
    let mut why: Vec<String> = refused_notes(fit).chain(change_notes(fit)).collect();
    let fewer = fit.placed < fit.asked;
    if !fewer && why.is_empty() {
        return;
    }
    let title = match fewer {
        true => some_fit(fit),
        false => tr!("cut-fit-changed"),
    };
    if why.is_empty() {
        why.push(tr!("cut-fit-fewer-why"));
    }
    notice(ui, icon::WARNING, colors.warn, &title, &why.join("\n"));
}
