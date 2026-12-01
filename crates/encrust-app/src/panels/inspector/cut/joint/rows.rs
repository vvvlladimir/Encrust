//! The numbers of the joint kind chosen.

use core_geometry::Scalar;
use core_joint::{
    FLANK_DEG, Fit, GRIP_PCT, JointKind, Joints, Magnets, Pegs, Profile, Rod, SWING_DEG, Size,
    TAPER_DEG,
};

use super::super::OFFSET_STEP;
use crate::cut::joint_notes::{size_label, value_mm};
use crate::i18n::tr;
use crate::ui::{
    DropdownRow, Segment, Segmented, count_row, describe, dropdown_menu, dropdown_row, field_label,
    icon, number_row, offered_row, picker_row, switch, theme,
};

/// The most fixings one piece of a cut face takes.
const MAX_PER_PIECE: u32 = 6;

/// Millimetres per point of drag on a clearance, and the most one is set to.
const CLEARANCE_STEP: f64 = 0.01;
const MOST_CLEARANCE_MM: Scalar = 1.0;

/// Degrees, and percents, per point of drag.
const ANGLE_STEP: f64 = 0.5;
const PERCENT_STEP: f64 = 0.25;

/// How near a size is to one sold to be it, mm.
const SOLD_MM: Scalar = 0.005;

/// Every number of the kind set, the sizes each offering what `fit` says would fit. How many
/// go on a piece is not asked of fixings placed `by_hand`.
pub(super) fn rows(ui: &mut egui::Ui, joints: &mut Joints, fit: &Fit, by_hand: bool) {
    let Some(kind) = joints.kind else {
        return;
    };
    if let Some(count) = count_of(joints, kind).filter(|_| !by_hand) {
        let range = 1..=MAX_PER_PIECE;
        count_row(ui, &tr!("cut-per-piece"), count, "", 0.1, range);
    }
    match kind {
        JointKind::Pins | JointKind::Dowels => shape(ui, &mut joints.pegs),
        JointKind::Frustum => shape(ui, &mut joints.frustum.pegs),
        JointKind::Magnets => sold_magnets(ui, &mut joints.magnets),
        JointKind::Rod => sold_rods(ui, &mut joints.rod),
        JointKind::Key | JointKind::Dovetail | JointKind::Ball => {}
    }
    sizes(ui, joints, fit);
    angles(ui, joints, kind);
    clearance(ui, joints, kind);
    if let Some(pegs) = pegs_of(joints, kind) {
        switch(ui, &mut pegs.keyed, &tr!("cut-keyed"));
        describe(ui, &tr!("cut-keyed-note"));
    }
    if kind.is_carried() {
        switch(ui, &mut joints.flipped, &tr!("cut-joint-flip"));
        describe(ui, &tr!("cut-joint-flip-note"));
    }
}

fn pegs_of(joints: &mut Joints, kind: JointKind) -> Option<&mut Pegs> {
    match kind {
        JointKind::Pins | JointKind::Dowels => Some(&mut joints.pegs),
        JointKind::Frustum => Some(&mut joints.frustum.pegs),
        _ => None,
    }
}

fn count_of(joints: &mut Joints, kind: JointKind) -> Option<&mut u32> {
    match kind {
        JointKind::Magnets => Some(&mut joints.magnets.per_piece),
        JointKind::Rod => Some(&mut joints.rod.per_piece),
        _ => pegs_of(joints, kind).map(|pegs| &mut pegs.per_piece),
    }
}

/// A peg's outline, how it is turned, and whether its sizes are the face's.
fn shape(ui: &mut egui::Ui, pegs: &mut Pegs) {
    let label = profile_label(pegs.profile);
    let response = picker_row(ui, &tr!("cut-profile"), icon::SHAPE, &label);
    dropdown_menu(&response, |ui| {
        for choice in Profile::ALL {
            let name = profile_label(choice);
            let row = DropdownRow::named(&name, choice == pegs.profile);
            if dropdown_row(ui, &row).clicked() {
                pegs.profile = choice;
                ui.close();
            }
        }
    });
    describe(ui, &tr!("cut-profile-note"));
    if pegs.profile != Profile::Round {
        degrees(
            ui,
            &tr!("cut-rotation"),
            &mut pegs.rotation_deg,
            -180.0..=180.0,
        );
    }
    switch(ui, &mut pegs.auto_size, &tr!("cut-auto-size"));
    if pegs.auto_size {
        describe(ui, &tr!("cut-auto-size-note"));
    }
}

fn profile_label(profile: Profile) -> String {
    match profile {
        Profile::Round => tr!("cut-profile-round"),
        Profile::D => tr!("cut-profile-d"),
        Profile::Hexagon => tr!("cut-profile-hexagon"),
        Profile::Square => tr!("cut-profile-square"),
        Profile::Triangle => tr!("cut-profile-triangle"),
    }
}

/// The magnets sold most; a size of its own stands in the rows under it.
fn sold_magnets(ui: &mut egui::Ui, magnets: &mut Magnets) {
    let named = |[diameter, thickness]: [Scalar; 2]| {
        tr!(
            "cut-magnet-size",
            diameter = format!("{diameter:.0}"),
            thickness = format!("{thickness:.0}")
        )
    };
    let is = |[diameter, thickness]: [Scalar; 2], magnets: &Magnets| {
        (magnets.diameter_mm - diameter).abs() < SOLD_MM
            && (magnets.thickness_mm - thickness).abs() < SOLD_MM
    };
    let sold = Magnets::SOLD_MM.into_iter().find(|size| is(*size, magnets));
    let label = sold.map_or_else(|| tr!("cut-magnet-own"), named);
    let response = picker_row(ui, &tr!("cut-magnet"), icon::PARTS, &label);
    dropdown_menu(&response, |ui| {
        for size in Magnets::SOLD_MM {
            let name = named(size);
            if dropdown_row(ui, &DropdownRow::named(&name, is(size, magnets))).clicked() {
                [magnets.diameter_mm, magnets.thickness_mm] = size;
                ui.close();
            }
        }
    });
}

/// The rods sold most; a size of its own stands in the row under it.
fn sold_rods(ui: &mut egui::Ui, rod: &mut Rod) {
    field_label(
        ui,
        &tr!("cut-rod"),
        theme::colors().text_mid,
        &tr!("unit-mm"),
    );
    let sold: Vec<Segment<'_, usize>> = (Rod::SOLD_MM.iter().enumerate())
        .map(|(index, mm)| Segment::new(index, format!("{mm:.1}")))
        .collect();
    let of =
        |rod: &Rod| (Rod::SOLD_MM.iter()).position(|mm| (mm - rod.diameter_mm).abs() < SOLD_MM);
    // None of them is lit for a size of its own.
    let mut chosen = of(rod).unwrap_or(sold.len());
    let width = ui.available_width();
    Segmented::new(&sold).width(width).show(ui, &mut chosen);
    if let Some(mm) = Rod::SOLD_MM.get(chosen) {
        rod.diameter_mm = *mm;
    }
}

/// The sizes the kind is set by, each offering what would fit where the one set does not.
fn sizes(ui: &mut egui::Ui, joints: &mut Joints, fit: &Fit) {
    let mut taken = None;
    for size in Size::set_by(joints).iter().copied() {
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
            2,
            offer.as_deref(),
        );
        if pressed {
            taken = Some(size);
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

/// How far the sides lean, the rail is turned, or the half leans over on its ball.
fn angles(ui: &mut egui::Ui, joints: &mut Joints, kind: JointKind) {
    match kind {
        JointKind::Frustum => {
            degrees(
                ui,
                &tr!("cut-taper"),
                &mut joints.frustum.taper_deg,
                TAPER_DEG,
            );
            describe(ui, &tr!("cut-taper-note"));
        }
        JointKind::Dovetail => {
            let dovetail = &mut joints.dovetail;
            degrees(ui, &tr!("cut-flank"), &mut dovetail.flank_deg, FLANK_DEG);
            let turn = &mut dovetail.direction_deg;
            degrees(ui, &tr!("cut-direction"), turn, -180.0..=180.0);
            describe(ui, &tr!("cut-direction-note"));
        }
        JointKind::Ball => {
            let ball = &mut joints.ball;
            degrees(ui, &tr!("cut-swing"), &mut ball.swing_deg, SWING_DEG);
            describe(ui, &tr!("cut-swing-note"));
            let (label, unit) = (tr!("cut-grip"), tr!("unit-percent"));
            let grip = &mut ball.grip_pct;
            number_row(ui, &label, grip, &unit, PERCENT_STEP, GRIP_PCT, 1);
            describe(ui, &tr!("cut-grip-note"));
        }
        _ => {}
    }
}

fn degrees(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Scalar,
    range: std::ops::RangeInclusive<Scalar>,
) {
    number_row(ui, label, value, &tr!("unit-deg"), ANGLE_STEP, range, 1);
}

/// The gap round what goes in and, where it goes into a blind socket, under it.
fn clearance(ui: &mut egui::Ui, joints: &mut Joints, kind: JointKind) {
    let unit = tr!("unit-mm");
    let mut row = |label: String, value: &mut Scalar| {
        let range = 0.0..=MOST_CLEARANCE_MM;
        number_row(ui, &label, value, &unit, CLEARANCE_STEP, range, 2);
    };
    let value = match kind {
        JointKind::Pins | JointKind::Dowels => &mut joints.pegs.clearance_mm,
        JointKind::Frustum => &mut joints.frustum.pegs.clearance_mm,
        JointKind::Magnets => &mut joints.magnets.clearance_mm,
        JointKind::Rod => &mut joints.rod.clearance_mm,
        JointKind::Key => &mut joints.key.clearance_mm,
        JointKind::Dovetail => &mut joints.dovetail.clearance_mm,
        JointKind::Ball => &mut joints.ball.clearance_mm,
    };
    row(tr!("cut-clearance"), value);
    if !matches!(kind, JointKind::Magnets | JointKind::Ball) {
        row(tr!("cut-glue"), &mut joints.glue_mm);
    }
    describe(ui, &tr!("cut-clearance-note"));
}
