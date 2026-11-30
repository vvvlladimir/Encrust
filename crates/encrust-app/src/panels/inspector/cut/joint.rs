//! How the halves of a cut are joined: the kind, its sizes, and what of them fits on the cut the
//! tool is set to.

use core_joint::{Fit, JointKind, Joints, Pegs, Size};

use super::OFFSET_STEP;
use crate::cut::joint_notes::{change_notes, size_label, some_fit, unjoined, value_mm};
use crate::cut::{CutTool, Keep};
use crate::i18n::tr;
use crate::job::FitRead;
use crate::ui::{
    Segment, Segmented, count_row, describe, hint, icon, nested, notice, number_row, offered_row,
    switch, theme,
};

/// The most fixings one piece of a cut face takes.
const MAX_PER_PIECE: u32 = 6;

/// Millimetres per point of drag on a clearance.
const CLEARANCE_STEP: f64 = 0.01;

/// How the halves are joined, the numbers of the kind chosen, and what of them fits. A half
/// kept alone has nothing to be joined to.
pub(super) fn joints(ui: &mut egui::Ui, cut: &mut CutTool) {
    let both = cut.state.keep == Keep::Both;
    let read = cut.fit().cloned();
    let joints = &mut cut.state.joints;
    let mut on = joints.kind.is_some();
    let flipped = ui
        .add_enabled_ui(both, |ui| switch(ui, &mut on, &tr!("cut-joints")).changed())
        .inner;
    if flipped {
        joints.kind = on.then_some(JointKind::Dowels);
    }
    let Some(mut kind) = joints.kind.filter(|_| both) else {
        describe(ui, &tr!("cut-joints-note"));
        return;
    };
    nested(ui, |ui| {
        let kinds: Vec<Segment<'_, JointKind>> = JointKind::ALL
            .iter()
            .map(|kind| Segment::new(*kind, kind_label(*kind)))
            .collect();
        let width = ui.available_width();
        Segmented::new(&kinds).width(width).show(ui, &mut kind);
        let read = read.filter(|_| joints.kind == Some(kind));
        joints.kind = Some(kind);
        describe(ui, &kind_note(kind));
        let fit = match &read {
            Some(FitRead::Fits(shown)) => shown.fit.clone(),
            _ => Fit::default(),
        };
        match kind {
            JointKind::Pins | JointKind::Dowels => pegs(ui, &mut joints.pegs),
            JointKind::Magnets => per_piece(ui, &mut joints.magnets.per_piece),
            JointKind::Key => {}
        }
        sizes(ui, joints, &fit);
        match kind {
            JointKind::Pins | JointKind::Dowels => keyed(ui, &mut joints.pegs),
            JointKind::Magnets => clearance(ui, &mut joints.magnets.clearance_mm),
            JointKind::Key => clearance(ui, &mut joints.key.clearance_mm),
        }
        match read {
            Some(FitRead::Fits(shown)) => verdict(ui, kind, &shown.fit),
            Some(FitRead::Unjoined(why)) => notice(
                ui,
                icon::ERROR,
                theme::colors().danger,
                &tr!("cut-fit-unjoined"),
                &unjoined(&why),
            ),
            Some(FitRead::Nothing) | None => {}
        }
    });
}

/// Whether what was read says the cut would be left without the joint set.
pub(super) fn is_plain(read: &FitRead) -> bool {
    match read {
        FitRead::Fits(shown) => shown.fit.asked > 0 && shown.fit.placed == 0,
        FitRead::Unjoined(_) => true,
        FitRead::Nothing => false,
    }
}

/// The sizes the kind is set by, each with what would fit beside it where the one set does not.
fn sizes(ui: &mut egui::Ui, joints: &mut Joints, fit: &Fit) {
    let mut taken = None;
    for size in Size::set_by(joints).into_iter().flatten() {
        let most = fit.most.iter().find(|most| most.size == size);
        let offer = most.map(|most| match fit.together {
            true => tr!("cut-fit-take-all"),
            false => tr!("cut-fit-take", value = value_mm(most.mm)),
        });
        let pressed = offered_row(
            ui,
            &size_label(size),
            size.held(joints),
            &tr!("unit-mm"),
            OFFSET_STEP,
            size.range_mm(),
            1,
            offer.as_deref(),
        );
        if pressed {
            taken = Some(size);
        }
        if let Some(most) = most {
            let value = value_mm(most.mm);
            let fits = match fit.together {
                true => tr!("cut-fit-up-to-together", value = value),
                false => tr!("cut-fit-up-to", value = value),
            };
            hint(ui, &fits);
        }
    }
    let Some(taken) = taken else {
        return;
    };
    for most in &fit.most {
        if fit.together || most.size == taken {
            *most.size.held(joints) = most.mm;
        }
    }
}

/// What goes in, what is built otherwise than set, and what would fit.
fn verdict(ui: &mut egui::Ui, kind: JointKind, fit: &Fit) {
    if fit.asked == 0 {
        return;
    }
    let colors = theme::colors();
    if fit.placed == 0 {
        let mut why = vec![tr!("cut-fit-none-why")];
        if fit.most.is_empty() && kind != JointKind::Key {
            why.push(tr!("cut-fit-try-key"));
        }
        let title = tr!("cut-fit-none");
        notice(ui, icon::ERROR, colors.danger, &title, &lines(why));
        return;
    }
    let changes: Vec<String> = change_notes(fit).collect();
    let fewer = fit.placed < fit.asked;
    if !fewer && changes.is_empty() {
        let fits = match kind {
            JointKind::Key => tr!("cut-fit-key"),
            _ => tr!("cut-fit-all", count = fit.placed),
        };
        hint(ui, &fits);
        return;
    }
    let title = match fewer {
        true => some_fit(fit),
        false => tr!("cut-fit-changed"),
    };
    let mut why = changes;
    if why.is_empty() {
        why.push(tr!("cut-fit-fewer-why"));
    }
    notice(ui, icon::WARNING, colors.warn, &title, &lines(why));
}

fn lines(lines: Vec<String>) -> String {
    lines.join("\n")
}

fn kind_label(kind: JointKind) -> String {
    match kind {
        JointKind::Pins => tr!("cut-joint-pins"),
        JointKind::Dowels => tr!("cut-joint-dowels"),
        JointKind::Magnets => tr!("cut-joint-magnets"),
        JointKind::Key => tr!("cut-joint-key"),
    }
}

fn kind_note(kind: JointKind) -> String {
    match kind {
        JointKind::Pins => tr!("cut-joint-pins-note"),
        JointKind::Dowels => tr!("cut-joint-dowels-note"),
        JointKind::Magnets => tr!("cut-joint-magnets-note"),
        JointKind::Key => tr!("cut-joint-key-note"),
    }
}

fn per_piece(ui: &mut egui::Ui, count: &mut u32) {
    count_row(ui, &tr!("cut-per-piece"), count, "", 0.1, 1..=MAX_PER_PIECE);
}

fn clearance(ui: &mut egui::Ui, value: &mut f32) {
    number_row(
        ui,
        &tr!("cut-clearance"),
        value,
        &tr!("unit-mm"),
        CLEARANCE_STEP,
        0.0..=1.0,
        2,
    );
}

fn pegs(ui: &mut egui::Ui, pegs: &mut Pegs) {
    per_piece(ui, &mut pegs.per_piece);
    switch(ui, &mut pegs.auto_size, &tr!("cut-auto-size"));
    if pegs.auto_size {
        describe(ui, &tr!("cut-auto-size-note"));
    }
}

fn keyed(ui: &mut egui::Ui, pegs: &mut Pegs) {
    clearance(ui, &mut pegs.clearance_mm);
    switch(ui, &mut pegs.keyed, &tr!("cut-keyed"));
    describe(ui, &tr!("cut-keyed-note"));
}
