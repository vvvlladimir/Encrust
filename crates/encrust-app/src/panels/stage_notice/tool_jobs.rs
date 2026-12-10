//! The cards of the jobs a tool panel starts: the panel greys its action while one runs,
//! and its progress and Cancel stand here alone (ADR 0482).

use super::Stack;
use super::jobs::{Running, counted_job, job_card};
use crate::i18n::tr;
use crate::panels::Window;

/// One card for each tool's job under way.
pub(super) fn tool_jobs(stack: &mut Stack, window: &mut Window) {
    let supports = window.tools.supports.job.as_ref();
    let shown =
        supports.map(|job| Running::of(job.label(), job.fraction()).stopping(job.is_cancelling()));
    if job_card(stack, "supports", shown) {
        supports.inspect(|job| job.cancel());
    }
    let hollow = window.tools.hollow.job.as_ref();
    let shown =
        hollow.map(|job| Running::of(job.label(), job.fraction()).stopping(job.is_cancelling()));
    if job_card(stack, "hollow", shown) {
        hollow.inspect(|job| job.cancel());
    }
    let trapped = window.tools.drain.job.as_ref();
    let shown = trapped.map(|job| Running::of(tr!("hollow-looking"), job.fraction()));
    if job_card(stack, "drain-check", shown) {
        window.tools.drain.cancel(&mut window.machine.status);
    }
    if job_card(stack, "orient", orient(window)) {
        window.tools.orient.cancel(&mut window.machine.status);
    }
    let auto = window.tools.drain.auto.as_ref();
    let shown = auto.map(|job| Running::of(tr!("drain-auto-looking"), Some(job.fraction())));
    if job_card(stack, "drain-auto", shown) {
        window.tools.drain.cancel_auto(&mut window.machine.status);
    }
    shape_jobs(stack, window);
    repair_jobs(stack, window);
}

/// Combining models, pressing a relief and stamping text.
fn shape_jobs(stack: &mut Stack, window: &mut Window) {
    let boolean = &window.tools.boolean;
    let shown = boolean
        .is_busy()
        .then(|| counted_job(boolean.counted(), tr!("boolean-combining")));
    if job_card(stack, "combine", shown) {
        window.tools.boolean.cancel(&mut window.machine.status);
    }
    let relief = &window.tools.relief;
    let shown = relief
        .is_busy()
        .then(|| counted_job(relief.counted(), tr!("relief-pressing-status")));
    if job_card(stack, "relief", shown) {
        window.tools.relief.cancel(&mut window.machine.status);
    }
    let shown = (window.tools.text.is_busy()).then(|| Running::of(tr!("text-stamping"), None));
    if job_card(stack, "text", shown) {
        window.tools.text.cancel(&mut window.machine.status);
    }
}

/// The repairs going, and a change to faces by hand, which cannot be stopped.
fn repair_jobs(stack: &mut Stack, window: &mut Window) {
    let repairs = &window.doc.repairs;
    let shown = repairs
        .is_busy()
        .then(|| counted_job(repairs.counted(), tr!("repair-repairing")));
    if job_card(stack, "repair", shown) {
        window.doc.repairs.cancel(&mut window.machine.status);
    }
    let editing = window.doc.repairs.hand.is_busy();
    let shown = editing.then(|| Running::of(tr!("repair-editing"), None).fixed());
    job_card(stack, "repair-faces", shown);
}

/// Auto-orient at its work.
fn orient(window: &Window) -> Option<Running> {
    let job = window.tools.orient.job.as_ref()?;
    Some(match job.counted() {
        Some((what, share)) => Running::of(what, Some(share)),
        None => Running::of(tr!("orient-looking"), None),
    })
}
