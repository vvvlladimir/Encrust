mod jobs;
mod plain_joints;
mod ready;
mod recovered;
mod short_memory;
mod tool_jobs;

use egui::{Align2, Id, Rect, RichText, pos2, vec2};

use crate::i18n::tr;
use crate::panels::{Window, unreadable_profiles};
use crate::scene::ObjectId;
use crate::status::{Change, Status};
use crate::ui::theme::layout::stage_notice::{COME_IN, FOOT_RISE, GAP, HEIGHT};
use crate::ui::{NoticeReply, icon, message_notice, notice_card, theme, theme::motion};

/// How long a message that is not a failure stays up after it changed, or after the
/// pointer left it, seconds.
const INFO_LINGER_S: f64 = 4.0;
/// Where egui keeps when the message was last seen changing.
const SEEN: &str = "stage-notice-seen";

/// Every notice at the foot of `room`, centred on `middle` as far as the room allows, from
/// what is running to what happened last, nearest the edge. See `docs/decisions/0217`, `0263`.
pub fn ui(ui: &egui::Ui, window: &mut Window, room: Rect, middle: f32) {
    let ctx = ui.ctx().clone();
    // A job's card tells what runs, so no message beside it says the same; known a frame late.
    let running = ctx.data(|data| data.get_temp::<bool>(Id::new(JOBS_SHOWN)) == Some(true));
    let mut stack = Stack {
        ctx: ctx.clone(),
        room,
        middle,
        bottom: room.bottom() - FOOT_RISE,
        jobs: 0,
    };
    let made = crate::files::ready();
    if !ready::tells(&made, &window.machine.status) {
        message(&mut stack, &mut window.machine.status, running);
    }
    ready::ready(&mut stack, &made);
    unready(&mut stack, window);
    release(&mut stack, window);
    recovered::recovered(&mut stack, window);
    broken(&mut stack, window);
    unreadable(&mut stack, window);
    plain_joints::plain_joints(&mut stack, window);
    short_memory::short_memory(&mut stack, window);
    jobs::jobs(&mut stack, window);
    let shown = stack.jobs > 0;
    let height = room.bottom() - stack.bottom;
    ctx.data_mut(|data| {
        data.insert_temp(Id::new(JOBS_SHOWN), shown);
        data.insert_temp(Id::new(STACK_H), height);
    });
}

/// The room one notice takes over the stage's foot, points.
pub const ONE_H: f32 = FOOT_RISE + HEIGHT + GAP;

/// Where egui keeps how high the notices stood on the last frame.
const STACK_H: &str = "stage-notice-stack-h";

/// The room a card over the stage's foot leaves for the notices: one of them, or as many as
/// stood there on the last frame.
pub fn reserved(ctx: &egui::Context) -> f32 {
    stood(ctx).max(ONE_H)
}

/// How high the notices stood over the foot on the last frame, nothing with none there.
pub fn stood(ctx: &egui::Context) -> f32 {
    let stood = ctx.data(|data| data.get_temp::<f32>(Id::new(STACK_H)));
    stood.filter(|stood| *stood > FOOT_RISE).unwrap_or(0.0)
}

/// Where egui keeps whether a job's card stood on the last frame.
const JOBS_SHOWN: &str = "stage-notice-jobs-shown";

/// The notices stacked up from the foot of `room`, each in an area of its own centred on
/// `middle`, so cards of different widths share it; a card the room cuts is moved inside.
struct Stack {
    ctx: egui::Context,
    room: Rect,
    middle: f32,
    bottom: f32,
    /// The job cards stacked this frame.
    jobs: usize,
}

impl Stack {
    /// The card `name` on top of those already stacked, as `add` draws it, fading and
    /// sliding up as it comes in.
    fn card<R>(
        &mut self,
        name: &str,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        self.fading_card(name, 1.0, add)
    }

    /// The same, `left` of it still there as it goes away, 1 until it starts to.
    fn fading_card<R>(
        &mut self,
        name: &str,
        left: f32,
        add: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let id = Id::new("stage-notice").with(name);
        let came_in = motion::appear(&self.ctx, id) * left;
        let shown = egui::Area::new(id)
            .order(egui::Order::Middle)
            .fixed_pos(pos2(self.middle, self.bottom) + vec2(0.0, (1.0 - came_in) * COME_IN))
            .pivot(Align2::CENTER_BOTTOM)
            .constrain_to(self.room)
            .show(&self.ctx, |ui| {
                ui.set_opacity(came_in);
                add(ui)
            });
        self.bottom = shown.response.rect.top() - GAP;
        shown
    }
}

/// What card `name` shows: `now` while it stands, kept as it goes; once gone, what it last
/// showed for the `CLOSE` it fades out over. Answers it with how much of the card is left.
fn remembered<T: Clone + Send + Sync + 'static>(
    ctx: &egui::Context,
    name: &str,
    now: Option<T>,
) -> Option<(T, f32)> {
    let key = Id::new("stage-notice-last").with(name);
    let time = ctx.input(|input| input.time);
    if let Some(now) = now {
        ctx.data_mut(|data| data.insert_temp(key, (now.clone(), time)));
        return Some((now, 1.0));
    }
    let (last, at_s) = ctx.data(|data| data.get_temp::<(T, f64)>(key))?;
    let close_s = f64::from(motion::CLOSE.seconds(ctx));
    let gone_s = time - at_s;
    if gone_s >= close_s {
        ctx.data_mut(|data| data.remove::<(T, f64)>(key));
        return None;
    }
    ctx.request_repaint();
    Some((last, (1.0 - gone_s / close_s) as f32))
}

/// The user's profile files that would not read, and the way to reset them.
fn unreadable(stack: &mut Stack, window: &mut Window) {
    if !unreadable_profiles::any(&stack.ctx, window) {
        return;
    }
    stack.card("unreadable-profiles", |ui| {
        unreadable_profiles::notice(ui, window)
    });
}

/// A model that will not print as it stands, with the repair beside it. Nothing waits on
/// the answer, so it is offered here rather than in a dialog, until it is taken or put by.
fn broken(stack: &mut Stack, window: &mut Window) {
    let offered: Vec<(ObjectId, String, Vec<String>)> = window
        .doc
        .repairs
        .offered(&window.doc.scene)
        .map(|object| (object.id, object.name.title(), object.summary.defects()))
        .collect();
    let detail = crate::repair::removes_supports(window.doc.repairs.offered(&window.doc.scene));
    let words = match offered.as_slice() {
        [] => None,
        [(_, name, _)] => Some((
            tr!("notice-broken-one", name = name.clone()),
            detail,
            tr!("notice-repair"),
        )),
        several => Some((
            tr!("notice-broken-several", count = several.len()),
            detail,
            tr!("notice-repair-all"),
        )),
    };
    let Some(((label, detail, wording), left)) = remembered(&stack.ctx, "broken", words) else {
        return;
    };
    let lines: Vec<&str> = offered
        .iter()
        .flat_map(|(_, _, defects)| defects.iter().map(String::as_str))
        .collect();
    let colors = theme::colors();
    let shown = stack.fading_card("broken", left, |ui| {
        notice_card(
            ui,
            icon::WARNING,
            colors.warn,
            &label,
            detail.as_deref(),
            Some(&wording),
            Some(&tr!("notice-keep-as-is")),
        )
    });
    shown.response.on_hover_text(lines.join("\n"));
    let NoticeReply {
        acted: repair,
        closed: keep,
        ..
    } = shown.inner;
    let held = crate::prepare::holding(window.tools);
    if let (true, Some(why)) = (repair, &held) {
        window.machine.status = Status::Info(why.clone());
    }
    for (id, _, _) in &offered {
        if repair && held.is_none() {
            let (repairs, state) = (&mut window.doc.repairs, window.tools.repair.state.plain());
            repairs.start(&window.doc.scene, *id, state);
        } else if keep {
            window.doc.repairs.keep_as_it_is(*id);
        }
    }
}

/// A release found by the daily look, said once a version: What is new opens the sheet,
/// the cross leaves only the pill in the top bar.
fn release(stack: &mut Stack, window: &mut Window) {
    let updates = &mut window.machine.updates;
    let Some(offer) = updates.notice() else {
        return;
    };
    let label = tr!("notice-release-out", version = offer.version.to_string());
    let items = offer
        .notes
        .iter()
        .filter_map(|note| match note {
            crate::updates::Note::Item(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let detail = match items.as_slice() {
        [] => None,
        [first] => Some((*first).to_owned()),
        [first, rest @ ..] => Some(tr!(
            "notice-release-and-more",
            first = (*first).to_owned(),
            count = rest.len()
        )),
    };
    let colors = theme::colors();
    let reply = stack
        .card("release", |ui| {
            notice_card(
                ui,
                icon::UPDATE,
                colors.accent_soft,
                &label,
                detail.as_deref(),
                Some(&tr!("notice-what-is-new")),
                Some(&tr!("notice-release-later")),
            )
        })
        .inner;
    if reply.acted {
        updates.sheet = true;
        updates.put_notice_by();
    } else if reply.closed {
        updates.put_notice_by();
    }
}

/// A plate with no machine or no resin cannot slice, so it says which and offers the
/// window both are set up in, for as long as either is missing (ADR 0299).
fn unready(stack: &mut Stack, window: &mut Window) {
    let slicing = &window.machine.slicing;
    let (label, why) = match (slicing.printer_id.is_some(), slicing.resin_id.is_some()) {
        (true, true) => return,
        (false, false) => (tr!("notice-no-printer-resin"), tr!("notice-no-printer-why")),
        (false, true) => (tr!("notice-no-printer"), tr!("notice-no-printer-why")),
        (true, false) => (tr!("notice-no-resin"), tr!("notice-no-resin-why")),
    };
    let colors = theme::colors();
    let open = stack
        .card("unready", |ui| {
            notice_card(
                ui,
                icon::ERROR,
                colors.danger,
                &label,
                Some(&why),
                Some(&tr!("notice-set-up")),
                None,
            )
        })
        .inner
        .acted;
    if open {
        crate::panels::open_machines(window.machine);
    }
}

/// What happened last. A failure stays until it is put away; anything else waits while a
/// job is running, then stands for a moment.
fn message(stack: &mut Stack, status: &mut Status, running: bool) {
    let error = status.is_error();
    let now = stack.ctx.input(|input| input.time);
    let since_s = since_shown(&stack.ctx, status, now, !error && running);
    if !error && running {
        return;
    }
    if matches!(status, Status::Idle) || !error && since_s > INFO_LINGER_S {
        return;
    }
    // The last `CLOSE` of its moment, a message fades out rather than vanishing.
    let left_s = INFO_LINGER_S - since_s;
    let close_s = f64::from(motion::CLOSE.seconds(&stack.ctx));
    let left = match error || left_s >= close_s {
        true => 1.0,
        false => (left_s / close_s) as f32,
    };
    if left < 1.0 {
        stack.ctx.request_repaint();
    } else if !error {
        let until_fade = std::time::Duration::from_secs_f64(left_s - close_s);
        stack.ctx.request_repaint_after(until_fade);
    }

    let colors = theme::colors();
    let (glyph, tint, close) = match error {
        true => (icon::ERROR, colors.danger, Some(tr!("notice-put-away"))),
        false => (icon::INFO, colors.accent_soft, None),
    };
    let mut dismissed = false;
    let shown = stack.fading_card("message", left, |ui| {
        dismissed = message_notice(ui, glyph, tint, close.as_deref(), |ui| words(ui, status));
    });
    // A message being read stays: its moment starts again once the pointer leaves it.
    if shown.response.contains_pointer() {
        seen_now(&stack.ctx, status, now);
    }
    if dismissed {
        *status = Status::Idle;
    }
}

/// The message, and under it what it notes, or the figures a step changed coloured by
/// whether they got better.
pub(crate) fn words(ui: &mut egui::Ui, status: &Status) {
    let colors = theme::colors();
    crate::ui::paragraph(
        ui,
        RichText::new(status.text())
            .font(theme::label())
            .color(colors.text_high),
    );
    if let Status::Noted(_, notes) = status {
        for note in notes {
            crate::ui::paragraph(
                ui,
                RichText::new(note)
                    .font(theme::label())
                    .color(colors.text_mid),
            );
        }
    }
    let Status::Readings(_, readings) = status else {
        return;
    };
    ui.horizontal_wrapped(|ui| {
        for reading in readings {
            let tint = match reading.change {
                Change::Same => colors.text_mid,
                Change::Better => colors.ok,
                Change::Worse => colors.danger,
            };
            crate::ui::paragraph(
                ui,
                RichText::new(&reading.text)
                    .font(theme::label())
                    .color(tint),
            );
        }
    });
}

/// When the message last changed, on egui's clock, kept in egui's memory: the status is
/// replaced wholesale wherever something happens, and carries no time of its own.
fn changed_at(ctx: &egui::Context, status: &Status, now: f64) -> f64 {
    let seen = ctx.data(|data| data.get_temp::<(u64, f64)>(Id::new(SEEN)));
    match seen {
        Some((key, at)) if key == Id::new(status).value() => at,
        _ => {
            seen_now(ctx, status, now);
            now
        }
    }
}

/// Seconds since the message's moment began. While `held` by a job's card, a message whose
/// moment is not spent waits for it to go; a spent one is not brought back.
fn since_shown(ctx: &egui::Context, status: &Status, now: f64, held: bool) -> f64 {
    let since_s = now - changed_at(ctx, status, now);
    let key = Id::new(status).value();
    let waiting = ctx.data(|data| data.get_temp::<u64>(Id::new(HELD))) == Some(key);
    if !held {
        ctx.data_mut(|data| data.remove_temp::<u64>(Id::new(HELD)));
        return since_s;
    }
    if waiting || since_s <= INFO_LINGER_S {
        seen_now(ctx, status, now);
        ctx.data_mut(|data| data.insert_temp(Id::new(HELD), key));
        return 0.0;
    }
    since_s
}

/// Where egui keeps which message waits for a job's card to go.
const HELD: &str = "stage-notice-held";

/// Shows the message for its moment again, though it is the one shown before: a second
/// click that misses says so as the first did.
pub(super) fn show_again(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove_temp::<(u64, f64)>(Id::new(SEEN)));
}

/// Counts the message's moment from `now`.
fn seen_now(ctx: &egui::Context, status: &Status, now: f64) {
    let key = Id::new(status).value();
    ctx.data_mut(|data| data.insert_temp(Id::new(SEEN), (key, now)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_already_shown_out_is_not_brought_back_by_a_job() {
        let ctx = egui::Context::default();
        let opened = Status::Info("Opened model.stl".to_owned());
        assert_eq!(since_shown(&ctx, &opened, 0.0, false), 0.0);
        assert!(
            since_shown(&ctx, &opened, 10.0, true) > INFO_LINGER_S,
            "spent while cutting"
        );
        assert!(
            since_shown(&ctx, &opened, 12.0, false) > INFO_LINGER_S,
            "and still spent once the cut is done"
        );
    }

    #[test]
    fn a_fresh_message_waits_out_a_job_for_its_moment() {
        let ctx = egui::Context::default();
        let opened = Status::Info("Opened model.stl".to_owned());
        assert_eq!(since_shown(&ctx, &opened, 0.0, false), 0.0);
        assert_eq!(
            since_shown(&ctx, &opened, 2.0, true),
            0.0,
            "held by the job's card"
        );
        assert_eq!(
            since_shown(&ctx, &opened, 5.0, false),
            3.0,
            "its moment starts when the job goes"
        );
    }

    /// What `remembered` answers for a card in a frame at `time_s`.
    fn at(ctx: &egui::Context, time_s: f64, now: Option<&str>) -> Option<(String, f32)> {
        let input = egui::RawInput {
            time: Some(time_s),
            ..egui::RawInput::default()
        };
        let mut answer = None;
        let mut output = ctx.run_ui(input, |ui| {
            answer = remembered(ui.ctx(), "job", now.map(str::to_owned));
        });
        output.textures_delta.clear();
        answer
    }

    #[test]
    fn a_card_whose_job_ended_fades_out_as_it_last_stood() {
        let ctx = egui::Context::default();
        assert_eq!(
            at(&ctx, 0.0, Some("Slicing")),
            Some(("Slicing".into(), 1.0))
        );
        let close_s = f64::from(motion::CLOSE.seconds(&ctx));
        let (words, left) = at(&ctx, close_s / 2.0, None).expect("still fading");
        assert_eq!(words, "Slicing", "the words it last had");
        assert!((left - 0.5).abs() < 1e-3, "half of it is left, got {left}");
        assert_eq!(at(&ctx, close_s, None), None, "gone once the fade is over");
    }

    #[test]
    fn under_reduce_motion_a_card_goes_at_once() {
        let ctx = egui::Context::default();
        motion::reduce(&ctx, true);
        at(&ctx, 0.0, Some("Slicing"));
        assert_eq!(at(&ctx, 0.01, None), None);
    }

    /// Draws the message in a frame at `time_s`, a job's card standing or not.
    fn message_at(ctx: &egui::Context, status: &mut Status, time_s: f64, running: bool) {
        let input = egui::RawInput {
            time: Some(time_s),
            ..egui::RawInput::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let room = ui.max_rect();
            let mut stack = Stack {
                ctx: ui.ctx().clone(),
                room,
                middle: room.center().x,
                bottom: room.bottom(),
                jobs: 0,
            };
            message(&mut stack, status, running);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn a_message_held_back_by_a_job_gets_its_moment_once_the_job_ends() {
        let ctx = egui::Context::default();
        let mut status = Status::Info("Drain dug".to_owned());
        let long_job_s = INFO_LINGER_S * 3.0;
        message_at(&ctx, &mut status, 0.0, true);
        message_at(&ctx, &mut status, long_job_s, true);
        message_at(&ctx, &mut status, long_job_s + 0.1, false);
        let since_s = long_job_s + 0.1 - changed_at(&ctx, &status, long_job_s + 0.1);
        assert!(
            since_s < INFO_LINGER_S,
            "its {INFO_LINGER_S} s start when the card goes, got {since_s} s gone"
        );
    }
}
