---
paths:
  - "crates/encrust-app/**"
  - "crates/encrust-ui/**"
  - "crates/encrust-web/**"
  - "assets/i18n/**"
  - "assets/icons/**"
---

# UI rules

Read `docs/design/ui-standards.md` (how), `docs/design/ui-design-system.md` (what exists) and
`docs/design/ui-screens.md` (where, how big) before changing a panel.

- A visible change updates its screen in `ui-screens.md` in the same commit, a new part or
  state written there first; every state of the matrix drawn.
- Read `docs/design/ui-icons.md` before drawing, remapping or regenerating window glyphs.
- Panels compose `ui::widgets` only: no stock egui control, no painting, no styled label, no
  token outside `ui::theme`. A missing widget is added there, with its catalogue row.
- A tool panel is heading (modes as icons), preset, sections, foot — in that order.
- Explanation is a `describe` behind the question mark; printed text is only why something
  cannot be used (a primary's is its tooltip), a verdict, or a one-line empty state;
  viewport how-to is the `hint_bar`.
- Units and decimals come from the standard's table, the same everywhere.
- A new value lives in `ToolSettings`, `Preferences` or `ui::kept`, so it is remembered and
  undone; the irreversible asks by a second press. Nothing longer than a frame on the drawing
  thread; motion only from `theme::motion`.
