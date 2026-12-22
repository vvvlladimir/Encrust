# 0514. A narrow window shows one card at a time over the stage

- **Status:** Proposed
- **Date:** 2026-12-22

## Context

The window was laid out for 900 points and more, and a desktop window was held at 900 × 560. A
browser on a tablet goes under: 834 points held upright, about 590 beside another application. So
do the zones a desktop snaps windows into: a third of a 1920 screen is 640 wide, a quarter of it
about 520 tall. There the inspector and the models card stand over more than half the stage, and the bar has no room
for the printer and the resin. What the window does must stay the same, for it is one program.

## Decision

- The window's size decides, not the device: under `theme::WIDE_W`, or with a stage lower than
  `phone::SHORT_H`, one card is out at a time, on every platform and whichever pointer it has.
- A desktop window may be made as small as `theme::WINDOW_MIN_W` × `_H`, 360 × 480, and is laid out
  as a browser's of that size is. The interface's scale is held by the same least size (ADR 0453).
- Where the system's window buttons leave the bar too little for the printer and the resin, the
  bar is a phone's, whatever the layout under it.
- The stage takes the whole window. The tools lie across its top with a Models button at the
  right end, the plate's figures, Prepare for print and Slice across its foot, the layer strip
  down its right.
- One card is out at a time. A tool pressed brings its card, pressed again or closed by the
  cross it goes and Select is in hand; the models card goes when a tool's comes, and the
  other way round.
- Becoming narrow puts the tool card away unless a tool is in use; becoming wide again brings
  back what was there.
- Under `theme::PHONE_W` the tools lie along the foot, in reach of a thumb, and the card out is a
  sheet over them, half the stage or drawn up. The stage ends at the sheet, so the model stays in
  sight. A stage too low for its cards one over another, a phone on its side, has them beside
  each other. A window of a list and a page fills the screen with one of the two.
- The cards, their contents and what they call are the wide window's. Only their places differ,
  in `panels/narrow.rs` and `panels/phone.rs`.
- Once a finger has touched the window, a press up to 8 points beside a control takes it.

## Consequences

Every tool works in a narrow window with no code of its own, and a change to a card reaches both
layouts. A new card has to be given a place in each.

## Alternatives considered

### A button that folds the side cards, the layout unchanged

Least code, but one more control to learn, and the plate's figures and Slice fold away with the
models.

### A sheet along the foot on a tablet too

Leaves a tablet's width unused and covers the plate's lower half.

### The option that won, and what it costs

Three places to keep for every card, and a model and a tool's settings never seen side by side in
a narrow window.
