//! The cards of the jobs that report their progress at the stage's foot, the only place a
//! job shows its progress and Cancel (ADR 0263, 0482).

use core_volume::Step;

use super::{Stack, remembered};
use crate::i18n::tr;
use crate::job::Counted;
use crate::panels::Window;
use crate::status::Status;
use crate::ui::{JobLine, NoticeReply, Stoppable, icon, job_notice, notice_card, theme};
use crate::workspace::Tool;

/// A job as its card tells it, kept to fade out as it last stood.
#[derive(Clone)]
pub(super) struct Running {
    label: String,
    fraction: Option<f32>,
    cancel: Option<Stoppable>,
}

impl Running {
    /// A job doing `label`, `fraction` of it done where it counts, that Cancel stops.
    pub(super) fn of(label: String, fraction: Option<f32>) -> Self {
        Self {
            label,
            fraction,
            cancel: Some(Stoppable::Yes),
        }
    }

    /// The same, its Cancel greyed out once `stopping`.
    pub(super) fn stopping(self, stopping: bool) -> Self {
        let cancel = self.cancel.map(|free| match stopping {
            true => Stoppable::Stopping,
            false => free,
        });
        Self { cancel, ..self }
    }

    /// The same with no Cancel: a job that cannot be stopped.
    pub(super) fn fixed(self) -> Self {
        Self {
            cancel: None,
            ..self
        }
    }
}

/// One card per job, the window's own first and the printer's nearest the foot; a job that
/// ended fades out by `CLOSE` as it last stood.
pub(super) fn jobs(stack: &mut Stack, window: &mut Window) {
    // Prepare's check and save steps cut and slice through these jobs; its own card tells them.
    let own = !window.tools.prepare.is_holding();
    let preview = (own && window.machine.preview.is_cutting_in_view())
        .then(|| Running::of(tr!("notice-cutting-preview"), None));
    if job_card(stack, "preview", preview) {
        window.machine.preview.cancel();
    }
    let imports = &window.doc.imports;
    let shown = imports
        .label()
        .map(|label| Running::of(label, imports.fraction()));
    if job_card(stack, "import", shown) {
        window.doc.imports.cancel(&mut window.machine.status);
    }
    let slicing = window.machine.slicing.job.as_ref().filter(|_| own);
    let shown =
        slicing.map(|job| Running::of(job.label(), job.fraction()).stopping(job.is_cancelling()));
    if job_card(stack, "slicing", shown) {
        slicing.inspect(|job| job.cancel());
    }
    if job_card(stack, "drain-cuts", drain_cuts(window)) {
        window.doc.drilling.give_up(&mut window.doc.scene);
        window.tools.drain.give_up_plugs(&mut window.doc.scene);
        window.machine.status = Status::Info(tr!("notice-drain-stopped"));
    }
    let walk = window.tools.measure_walk.notice();
    let shown = walk.map(|share| Running::of(tr!("notice-finding-walk"), Some(share)));
    if job_card(stack, "measure-walk", shown) {
        window.tools.measure_walk.cancel(&mut window.tools.measure);
    }
    cut_jobs(stack, window);
    super::tool_jobs::tool_jobs(stack, window);
    prepare(stack, window);
    export(stack, window);
    saving(stack, window);
    let network = window.machine.network.job.as_ref();
    let shown =
        network.map(|job| Running::of(job.label(), job.fraction()).stopping(job.is_cancelling()));
    if job_card(stack, "network", shown) {
        network.inspect(|job| job.cancel());
    }
}

/// The models being written as a 3MF or STL.
fn export(stack: &mut Stack, window: &mut Window) {
    let exporting = &window.machine.exporting;
    let shown = (exporting.is_running())
        .then(|| Running::of(tr!("notice-exporting"), None).stopping(exporting.is_stopping()));
    if job_card(stack, "export", shown) {
        window.machine.exporting.give_up();
    }
}

/// A project being written, which has no Cancel: a file half written is no file.
fn saving(stack: &mut Stack, window: &Window) {
    let shown = (window.doc.project.writing())
        .map(|name| Running::of(tr!("notice-saving-project", name = name), None).fixed());
    job_card(stack, "project-saving", shown);
}

/// Prepare for print going, or waiting for Continue.
fn prepare(stack: &mut Stack, window: &mut Window) {
    let waiting = window.tools.prepare.waiting().is_some();
    let going = window.tools.prepare.progress().filter(|_| !waiting);
    let going = going.map(|(step, share)| {
        Running::of(tr!("notice-preparing", step = step.label()), Some(share))
    });
    if job_card(stack, "prepare", going) {
        crate::prepare::cancel(window.doc, window.tools, window.machine);
    }
    waiting_card(stack, window);
}

/// The Cut tool's cards: painting a model into parts, reading its joints and cutting.
fn cut_jobs(stack: &mut Stack, window: &mut Window) {
    if job_card(stack, "cut-painting", painting(window)) {
        window.tools.cut.cancel_painting(&mut window.machine.status);
    }
    let joints = (window.tool.card() == Tool::Cut && window.tools.cut.parts.reads_fits())
        .then(|| Running::of(tr!("cut-parts-joints-reading"), None));
    if job_card(stack, "cut-joints", joints) {
        window.tools.cut.parts.give_up_fits();
    }
    if job_card(stack, "cut", cutting(window)) {
        window.tools.cut.cancel(&mut window.machine.status);
    }
}

/// The Cut tool painting a model into parts.
fn painting(window: &Window) -> Option<Running> {
    let counted = window.tools.cut.parts.painting_counted()?;
    Some(counted_job(counted, tr!("cut-parts-reading")))
}

/// The Cut tool's cut or split going; a cut in two counts nothing.
fn cutting(window: &Window) -> Option<Running> {
    let cut = &window.tools.cut;
    cut.is_busy()
        .then(|| counted_job(cut.counted(), tr!("cut-cutting")))
}

/// A job's counted step and share, or `what` it does while it has counted nothing.
pub(super) fn counted_job(counted: Option<Counted>, what: String) -> Running {
    match counted {
        Some(counted) => Running::of(counted.label(), Some(counted.share)),
        None => Running::of(what, None),
    }
}

/// The holes being taken out and the plugs being cut, as the one least far along stands.
fn drain_cuts(window: &Window) -> Option<Running> {
    let drill = window.doc.drilling.progress();
    let plugs = window.tools.drain.plugs_progress();
    let share = [
        drill.map(|(_, share)| share),
        plugs.map(|(_, _, share)| share),
    ]
    .into_iter()
    .flatten()
    .min_by(f32::total_cmp)?;
    let reading = drill.is_some_and(|(step, _)| step == Step::Reading)
        || plugs.is_some_and(|(_, step, _)| step == Step::Reading);
    let label = match plugs {
        _ if reading => tr!("notice-drain-reading"),
        Some((count, _, _)) => tr!("notice-drain-plugs", count = count),
        None => tr!("notice-drain-drilling"),
    };
    Some(Running::of(label, Some(share)))
}

/// A run waiting for Continue: why, Continue or Retry, and End as its close.
fn waiting_card(stack: &mut Stack, window: &mut Window) {
    let Some(wait) = window.tools.prepare.waiting().cloned() else {
        return;
    };
    let colors = theme::colors();
    let (glyph, tint) = match wait.failed {
        true => (icon::WARNING, colors.danger),
        false => (icon::PAUSE, colors.accent_soft),
    };
    let go_on = match wait.failed {
        true => tr!("notice-prepare-retry"),
        false => tr!("notice-prepare-continue"),
    };
    let end = tr!("notice-prepare-end");
    let shown = stack.card("prepare-waiting", |ui| {
        let what = tr!(
            "notice-prepare-waits-at",
            number = wait.step,
            why = wait.why.as_str()
        );
        notice_card(ui, glyph, tint, &what, None, Some(&go_on), Some(&end))
    });
    let NoticeReply { acted, closed, .. } = shown.inner;
    let (doc, tools, machine) = (&mut *window.doc, &mut *window.tools, &mut *window.machine);
    if acted {
        if let Err(error) = crate::prepare::resume(doc, tools, machine) {
            machine.status = crate::status::Status::failed(&error);
        }
        stack.ctx.request_repaint();
    } else if closed {
        crate::prepare::end_waiting(tools, &mut machine.status);
    }
}

/// A job's card, or the card it last stood as while that fades. Answers whether to stop.
pub(super) fn job_card(stack: &mut Stack, name: &str, job: Option<Running>) -> bool {
    let Some((job, left)) = remembered(&stack.ctx, name, job) else {
        return false;
    };
    let going = left < 1.0;
    // A card fading out holds no message back: the one saying how its job ended is news.
    stack.jobs += usize::from(!going);
    let job = job.stopping(going);
    let line = JobLine {
        label: &job.label,
        fraction: job.fraction,
        cancel: job.cancel,
    };
    let stop = stack
        .fading_card(name, left, |ui| job_notice(ui, &line))
        .inner;
    stop && !going
}
