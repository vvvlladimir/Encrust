//! Every kind of card the stage's foot stacks, side by side, to tune them as one family.

use egui_kittest::Harness;

use crate::i18n::tr;
use crate::panels::message_words;
use crate::status::{Change, Reading, Status};
use crate::ui::{
    JobLine, Stoppable, icon, job_notice, message_notice, notice_card, notice_card_beside, theme,
};

/// A job counting, one that cannot, one stopping and one with no Cancel; a warning, a
/// failure and an offer; a message, its readings, and a failure put away by hand.
#[test]
fn every_kind_of_notice() {
    let mut themed = false;
    let mut harness = Harness::builder()
        .with_size(egui::vec2(980.0, 470.0))
        .wgpu()
        .build_ui(move |ui| {
            if !themed {
                theme::apply(ui.ctx());
                themed = true;
            }
            jobs(&mut Column::at(ui.ctx(), 10.0));
            notices(&mut Column::at(ui.ctx(), 490.0));
        });
    harness.run_steps(3);
    harness.snapshot("notice_kinds");
}

/// Cards stood one under another, each in an area of its own as the stage's foot stands them.
struct Column {
    ctx: egui::Context,
    left: f32,
    top: f32,
    count: usize,
}

impl Column {
    fn at(ctx: &egui::Context, left: f32) -> Self {
        let ctx = ctx.clone();
        Self {
            ctx,
            left,
            top: 10.0,
            count: 0,
        }
    }

    fn card<R>(&mut self, add: impl FnOnce(&mut egui::Ui) -> R) {
        let id = egui::Id::new("notice-kind").with((self.left as u32, self.count));
        let shown = egui::Area::new(id)
            .fixed_pos(egui::pos2(self.left, self.top))
            .show(&self.ctx, add);
        self.top = shown.response.rect.bottom() + 6.0;
        self.count += 1;
    }
}

fn jobs(column: &mut Column) {
    let (placing, orienting, hollowing, editing) = (
        tr!("supports-placing"),
        tr!("orient-looking"),
        tr!("job-hollow-stopping"),
        tr!("repair-editing"),
    );
    for (label, fraction, cancel) in [
        (placing.as_str(), Some(0.42), Some(Stoppable::Yes)),
        (orienting.as_str(), None, Some(Stoppable::Yes)),
        (hollowing.as_str(), Some(0.8), Some(Stoppable::Stopping)),
        (editing.as_str(), None, None),
    ] {
        let job = JobLine {
            label,
            fraction,
            cancel,
        };
        column.card(|ui| job_notice(ui, &job));
    }
}

/// The card of a file made in a browser on a touch screen.
fn ready_to_share(column: &mut Column) {
    column.card(|ui| {
        notice_card_beside(
            ui,
            (icon::EXPORT, theme::colors().ok),
            (
                &tr!("notice-ready-one", name = "Dragon bust.goo"),
                Some(&tr!("notice-ready-how")),
            ),
            Some(&tr!("notice-ready-share")),
            Some((icon::SLICE_TO_FILE, &tr!("notice-ready-download"))),
            Some(&tr!("notice-ready-put-away")),
        )
    });
}

/// The card of a slice the memory left would not hold.
fn short_of_memory(column: &mut Column) {
    column.card(|ui| {
        notice_card(
            ui,
            icon::WARNING,
            theme::colors().warn,
            &tr!("notice-slice-short"),
            Some(&tr!("notice-slice-short-by", needs = 1240, free = 612)),
            Some(&tr!("notice-slice-anyway")),
            Some(&tr!("notice-put-away")),
        )
    });
}

fn notices(column: &mut Column) {
    let colors = theme::colors();
    column.card(|ui| {
        notice_card(
            ui,
            icon::WARNING,
            colors.warn,
            &tr!("notice-broken-one", name = "Dragon bust"),
            Some(&tr!("repair-may-remove-supports")),
            Some(&tr!("notice-repair")),
            Some(&tr!("notice-keep-as-is")),
        )
    });
    short_of_memory(column);
    column.card(|ui| {
        notice_card(
            ui,
            icon::ERROR,
            colors.danger,
            &tr!("notice-no-printer-resin"),
            Some(&tr!("notice-no-printer-why")),
            Some(&tr!("notice-set-up")),
            None,
        )
    });
    column.card(|ui| {
        notice_card(
            ui,
            icon::PAUSE,
            colors.accent_soft,
            &tr!(
                "notice-prepare-waits-at",
                number = 2,
                why = "Look at the wall"
            ),
            None,
            Some(&tr!("notice-prepare-continue")),
            Some(&tr!("notice-prepare-end")),
        )
    });
    ready_to_share(column);
    let readings =
        [("12.4 ml", Change::Better), ("1 h 02 m", Change::Worse)].map(|(text, change)| Reading {
            text: text.to_owned(),
            change,
        });
    for (glyph, tint, close, status) in [
        (
            icon::INFO,
            colors.accent_soft,
            None,
            Status::Info("Dragon bust.goo is on Workshop".into()),
        ),
        (
            icon::INFO,
            colors.accent_soft,
            None,
            Status::Readings("Hollowed Dragon bust".into(), readings.to_vec()),
        ),
        (
            icon::ERROR,
            colors.danger,
            Some(tr!("notice-put-away")),
            Status::Error("Could not write Dragon bust.goo: the disk is full".into()),
        ),
    ] {
        column.card(|ui| {
            message_notice(ui, glyph, tint, close.as_deref(), |ui| {
                message_words(ui, &status);
            })
        });
    }
}
