# A narrow window

Part of [the screens](../ui-screens.md): the window under 900 points wide (`WIDE_W`), a browser's
or a desktop's. Why: [ADR 0514](../../decisions/0514-a-narrow-window-shows-one-card-at-a-time.md).
Cards, rows and tokens are the wide window's; what stands elsewhere is here.

- **Top bar:** glyphs only at the right end — bug report, Find, Settings. Keyboard shortcuts is
  in View, and so is Source in a browser.
  The chip's layer height and exposure are their glyph alone where a name would have under 48.
  With under 560 (`FULL_LEAST_W`) beside the system's window buttons it is a phone's bar, below.
- **Tool row:** 8 from the stage's top left, always glyphs in squares of 36, the least window's.
  No tool is lit while no card is out.
- **Models button:** the same height over the layer strip and as wide, lit while the models card
  is out; in Prepare alone. Its tooltip counts the project's models.
- **Tool card:** from the left under the row, down to the room kept for the notices at most, a
  cross at the end of its heading. The view cube stays in what is left of the stage.
- **Models card:** from the right, beside the layer strip, level with the tool row where it stands
  8 clear of it, else under it; no lower than 8 above the view tools,
  which stay put at the strip's foot whichever card is out.
- **Notices:** the foot from the left edge to the view tools, one notice's room always kept free
  of the tool card, more while more stand there.
- **Hint bar:** from the left edge, or 8 right of the tool card while one is out, up to the view
  cube: in words where they fit, else the keys alone, the last of them left off if need be.
- **Foot:** the width of the stage. The printer a file goes to where there is one, and under it
  a line 40 tall: the plate's name over its figures, cut with an ellipsis, a press opening the
  plate card's body; Prepare for print, 36 % and at most 240; Slice, 31 % and at most 200. In
  Preview the figures are the layer's and Prepare for print is away.

## A phone, under 500 wide (`PHONE_W`)

- **Top bar:** Menu (not on macOS, ADR 0522), a popup of File, Edit and View under a switch 6 over their rows; one chip
  of the machine and the resin, cut with an ellipsis, a press listing both and the way to Print
  settings, at most 320; Undo; the update's glyph while one waits; More, with Redo, Find, Settings and Report a problem. The printers'
  and the agents' rings stand left of the chip while it keeps 120. On a desktop the system's window
  buttons keep their end, and 28 right of the chip stay bare to drag the window by.
- **Tools:** a row across the window's foot, named, the tool out alone lit. A tool is 60 wide or as
  much more as leaves the last one in view cut in half, so the row shows it is swiped; the mouse drags it, its wheel turns it. Its ground
  runs on under the home indicator. It never moves.
- **Layer strip:** 44 wide, its readout the layer's box alone, a figure too wide for it at `small`.
- **Sheet:** the tool's card or the models', over the tools, the stage ending at its top. A grip
  20 tall across its head. As tall as what it holds, up to half the room; drawn up by the grip, up
  to 64 short of it. Let go of it rests at the nearer height, a flick takes it a step its way, and
  under 0.6 of the half, or of its own height where that is less, it goes away; a tap on the grip
  moves nothing. The stage keeps the hint bar
  ([at its foot](../touch-bar.md) under fingers), the view cube and the notices,
  centred; the layer strip, the view tools and the foot come back with the sheet gone.
- **Models chip:** 8 from the stage's top left with the models counted; in Prepare alone, away
  while the sheet is out. The models card has a cross in its heading.
- **Foot:** 8 over the tools. Prepare for print is a glyph with its caret, and the run, 92; Slice
  40 %. Where there is a printer to send to, the figures have a line of their own over the two.
- **Start page:** 12 either side.
- **Settings, Machine and resin, Keyboard shortcuts** fill the screen a half at a time: the list,
  or the page, a row of the list pressed turning to it. The arrow in the page's title row goes a
  step back, out of an open form or a brand first. Settings opens on its list, the other two on
  their page. Beside a page's name Import and Reset are glyphs, a machine's tabs stand under its
  name in a header 88 tall, and a table under 520 wide leaves out what its `Table::on_phone` does not name.
- **Other windows** (Find, Report a problem, Send plates, Update, a printer's, the questions and
  calculators) are as wide as they ask or 30 short of either side. Their columns stand one under
  the other, but the shrinkage calculator's, whose boxes narrow to fit, the unit going under
  their heads where it has no room beside them, and the printer's scrolls as one. Find has no key
  strip.

Under 900 wide the actions of a window's bar are glyphs, their words in the tooltip.

## A low stage, under 516 (`SHORT_H`): a phone on its side, a quarter of a desktop's screen

At any width, 900 and more too. Under 500 wide it is the phone's, the layer strip the stage's
whole height with the foot beside it.

The top bar's ground, the model, the mask and the scrim under a window run to the screen's edges;
everything read or pressed stands clear of the notch, and 16 off the side without it for the
screen's round corners (`clear_of_notch`, `notch.rs`).

The layer strip has the stage's whole height and a phone's width. The models
button follows the tools. A tool's card stands down the left to the stage's foot, the foot's card
between it and the strip. The models' card, from the left under the tools, ends over the foot's,
which keeps its whole width, and over a notice's room while that leaves it 150; more notices than
fit under it stand right of it. A notice is 8 over the foot. The view tools are away while a card is out, else the view cube
stands left of them.
