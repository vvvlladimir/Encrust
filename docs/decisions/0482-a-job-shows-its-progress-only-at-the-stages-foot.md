# 0482. Show a job's progress and Cancel only in the notice stack at the stage's foot

- **Status:** Proposed
- **Date:** 2026-12-09

## Context

ADR 0263 put every notice in one stack at the foot of the stage, but tool panels kept bars of
their own. Supports, Hollow, Combine, Relief, Text, Repair and Check drew a bar in the panel
and none at the foot. Auto-orient and Drain's Auto drew one in the panel and moved it to the
foot only while their tool was not open. Slice and send drew one in the plate card and also
had a card at the foot, so one upload showed two bars with two Cancels. Starting a job also
wrote a message (*Hollowing*, *Reading x.3mf*) that stood under its own card. Prepare for print
told its run in the picker's box (ADR 0406, 0407), and at the foot only in Preview.

There were four looks for one thing (`step_bar`, `busy`, a hand-built bar in Supports and
Hollow, `run_box`), each with its own Cancel. A job started in a tool vanished when the tool
was left, and the status message was a card with its own margins and no glyph.

## Decision

- A running job's progress and its Cancel stand at the foot of the stage, in the notice stack,
  and nowhere else. A panel holds the action that started the job, with what runs as its
  tooltip, and draws no bar. This covers every window job, the printer's own upload included.
- Starting a job writes no message, only a failure to start (`Status::started`). Its card
  says what runs. While a job card stands, a message that is not a failure waits; a card
  fading out does not hold back the message saying how its job ended.
- Every job has a card, whatever tool is open. A job that cannot be stopped, such as a change
  to faces by hand, has a card with no Cancel (`JobLine`, `Stoppable`).
- The Prepare row holds its picker and run square while a run goes or waits. Its notice says
  the step and share, or why it waits, with Continue, or Retry after a failed step, and End.
  `run_box` is gone.
- A message is a notice card too (`message_notice`): `INFO` in `accent_soft` or `ERROR` in
  `danger`, its words wrapping from the top, its first line level with the glyph. The note
  about unreadable profiles is a `notice_card`.
- `notice_kinds.png` draws every kind side by side, each in an area as the stack stands it,
  so the family is tuned in one picture.
- Waits that are not jobs stay where they are: a section still being read says so in a
  `hint`, the printer card shows the print's own progress, and Settings and the update sheet
  show their downloads.

## Consequences

A user looks in one place to see what runs and to stop it, and never sees one job twice. A
job started in a tool and left behind can still be seen and cancelled. Adding a job means
adding a card in `stage_notice/jobs.rs` or `tool_jobs.rs`; a panel never draws a bar again.

The progress is no longer beside the button that started it. In a crowded stack it is one
card among several, newest nearest the foot. If users miss the link between a held button
and its card, the fix is a pointer from the panel to the card, not a second bar.

## Alternatives considered

### Show a job in its tool while the tool is open, at the foot otherwise

Keeps the progress next to the press, which is where 0406 and Auto-orient had it. It needs
an owner for every job and a rule for each mode, and it shows the same job in two places
across a tool switch. That is the inconsistency this record removes.

### One place, the foot, and what it costs

The panel loses its own feedback. A held button has to say why it is held, and a user's eye
has to travel from the inspector to the foot. A user who presses and looks only at the panel
sees the button go grey and no more.
