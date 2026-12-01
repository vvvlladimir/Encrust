//! How the halves of a cut are joined: the kind, its sizes, and what of them fits on the cut the
//! tool is set to.

use core_joint::{Fit, JointKind, Joints};

use crate::cut::{CutTool, Keep};
use crate::i18n::tr;
use crate::job::FitRead;
use crate::scene::SceneObject;
use crate::ui::{
    DropdownFace, DropdownRow, describe, dropdown, dropdown_menu, dropdown_row, icon, nested,
    switch,
};

mod rows;
mod verdict;

/// How the halves are joined, the numbers of the kind chosen, and what of them fits. A half
/// kept alone has nothing to be joined to.
pub(super) fn joints(ui: &mut egui::Ui, cut: &mut CutTool, object: Option<&SceneObject>) {
    let both = cut.state.keep == Keep::Both;
    let read = cut.fit().cloned();
    let placed_by = cut.may_place().then_some(cut.placing.by_hand);
    let switched = joints_of(ui, &mut cut.state.joints, both, (read.as_ref(), placed_by));
    if let (Some(true), Some(object)) = (switched, object) {
        let fit = match &read {
            Some(FitRead::Fits(shown)) => Some(&shown.fit),
            _ => None,
        };
        cut.placing.start(object, fit);
    } else if switched == Some(false) {
        cut.placing.by_hand = false;
    }
}

/// How `joints` join the sides of a cut, where `both` are kept; what `read` says of them on the
/// cut, where it was read, and whether they are placed by hand, where they may be. Answers
/// what placing by hand was switched to.
pub(super) fn joints_of(
    ui: &mut egui::Ui,
    joints: &mut Joints,
    both: bool,
    (read, by_hand): (Option<&FitRead>, Option<bool>),
) -> Option<bool> {
    let mut switched = None;
    let mut on = joints.kind.is_some();
    let flipped = ui
        .add_enabled_ui(both, |ui| switch(ui, &mut on, &tr!("cut-joints")).changed())
        .inner;
    if flipped {
        joints.kind = on.then_some(JointKind::Dowels);
    }
    let Some(kind) = joints.kind.filter(|_| both) else {
        describe(ui, &tr!("cut-joints-note"));
        return switched;
    };
    nested(ui, |ui| {
        let chosen = pick_kind(ui, kind);
        joints.kind = Some(chosen);
        let read = read.filter(|_| chosen == kind);
        describe(ui, &kind_note(chosen));
        let fit = match read {
            Some(FitRead::Fits(shown)) => shown.fit.clone(),
            _ => Fit::default(),
        };
        rows::rows(ui, joints, &fit, by_hand == Some(true));
        if let Some(mut placed) = by_hand {
            if switch(ui, &mut placed, &tr!("cut-place-by-hand")).changed() {
                switched = Some(placed);
            }
            describe(ui, &tr!("cut-place-by-hand-note"));
        }
        verdict::read(ui, chosen, read);
    });
    switched
}

/// Whether what was read says the cut would be left without the joint set.
pub(super) fn is_plain(read: &FitRead) -> bool {
    match read {
        FitRead::Fits(shown) => shown.fit.asked > 0 && shown.fit.placed == 0,
        FitRead::Unjoined(_) => true,
        FitRead::Nothing => false,
    }
}

/// The kind the halves are joined by, picked from the list of them.
fn pick_kind(ui: &mut egui::Ui, kind: JointKind) -> JointKind {
    let mut chosen = kind;
    let label = kind_label(kind);
    let face = DropdownFace::plain(icon::PARTS, &label);
    let response = dropdown(ui, &face, ui.available_width());
    dropdown_menu(&response, |ui| {
        for choice in JointKind::ALL {
            let name = kind_label(choice);
            if dropdown_row(ui, &DropdownRow::named(&name, choice == kind)).clicked() {
                chosen = choice;
                ui.close();
            }
        }
    });
    chosen
}

fn kind_label(kind: JointKind) -> String {
    match kind {
        JointKind::Pins => tr!("cut-joint-pins"),
        JointKind::Dowels => tr!("cut-joint-dowels"),
        JointKind::Frustum => tr!("cut-joint-frustum"),
        JointKind::Magnets => tr!("cut-joint-magnets"),
        JointKind::Rod => tr!("cut-joint-rod"),
        JointKind::Key => tr!("cut-joint-key"),
        JointKind::Dovetail => tr!("cut-joint-dovetail"),
        JointKind::Ball => tr!("cut-joint-ball"),
    }
}

fn kind_note(kind: JointKind) -> String {
    match kind {
        JointKind::Pins => tr!("cut-joint-pins-note"),
        JointKind::Dowels => tr!("cut-joint-dowels-note"),
        JointKind::Frustum => tr!("cut-joint-frustum-note"),
        JointKind::Magnets => tr!("cut-joint-magnets-note"),
        JointKind::Rod => tr!("cut-joint-rod-note"),
        JointKind::Key => tr!("cut-joint-key-note"),
        JointKind::Dovetail => tr!("cut-joint-dovetail-note"),
        JointKind::Ball => tr!("cut-joint-ball-note"),
    }
}
