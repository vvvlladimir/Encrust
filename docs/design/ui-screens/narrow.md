# A narrow window

Part of [the screens](../ui-screens.md): the window under 900 points wide (`WINDOW_MIN_W`), which
only a browser's is. Why: [ADR 0514](../../decisions/0514-a-narrow-window-shows-one-card-at-a-time.md).
Cards, rows and tokens are the wide window's; what stands elsewhere is here.

- **Top bar:** glyphs only at the right end — bug report, Find, Settings. Keyboard shortcuts is
  in View, and so is Source in a browser.
  The chip's layer height and exposure are their glyph alone where a name would have under 48.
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
