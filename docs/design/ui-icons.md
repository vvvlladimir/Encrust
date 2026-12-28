# Draw and update window icons

Use this guide when drawing a glyph, changing a command's symbol or regenerating the icon face.
Read [the window design system](ui-design-system.md#glyphs) for the controls' states and
[ADR 0534](../decisions/0534-draw-the-window-with-its-own-icon-face.md) for the font decision.

## Find the command

1. Find the command and its current `icon::NAME` where the widget is composed. Check the
   tooltip and the command's actual effect. For a toggle, check what the symbol denotes on
   each press. For a cycling button, read the whole cycle before changing one drawing.
2. Open the corresponding drawing in [`assets/icons/`](../../assets/icons). The file
   `support-contacts.svg`, for example, supplies `icon::SUPPORT_CONTACTS`. Check where the
   same name is reused. Read the other drawings that share its subject or appear beside it.
3. Identify the shape that distinguishes the operation. For a redraw, keep the filename
   and binding. For a new meaning, add a kebab-case SVG and bind its generated name where
   the command is used. Update the visible screen and feature documentation as required by
   [the UI rules](../../.claude/rules/ui.md).

This step ends with a filename, a binding, a meaning and a list of neighbours to compare.

## Draw the SVG

Use a `0 0 24 24` viewBox. Every outline is 1.5 units wide with round caps and joins.
Keep clear margins around the painted bounds, including the stroke. Align the drawing by
its perceived weight. A thin or asymmetric object may need a different optical inset from
a solid square to look centred in the same slot.

Make the primary plane the complete, recognisable silhouette and use `currentColor` for its
paint. It is all a glyph shows at rest; the quieter planes appear only while its control is on,
so two glyphs never differ by tone alone. For a face, material or other detail, use a top-level `<g>` with `fill="currentColor"`
and `fill-opacity="0.36"` before the primary group. If two details need separate tones, put
a group at `fill-opacity="0.18"` before the 0.36 group. A simple caret, arrow or key symbol can
use only the primary group. Focus, selection, progress and warnings get their ink from the control.

Use explicit geometry in the drawing. The generator expands paths and basic SVG shapes to
outlines. Flatten transforms into coordinates and use actual transparent openings. Compound
paths with `fill-rule="evenodd"` work for a cavity or cutout. Keep the paint groups separate.
Use an absolute `M` to begin an independent path segment when appending it after
a closed contour. The generator checks the true painted bounds after expanding strokes.

| Family | What must remain recognisable |
|---|---|
| [Hollow](../../assets/icons/hollow.svg) and [Drain](../../assets/icons/drain.svg) | A continuous wall around a cavity, versus a hole with resin leaving it. |
| [Cut](../../assets/icons/cut.svg) and [Slice](../../assets/icons/slice.svg) | A knife with a curved edge, and a stack of thin exposure layers. |
| [Supports](../../assets/icons/supports.svg), [Tips](../../assets/icons/support-tips.svg) and [Contacts](../../assets/icons/support-contacts.svg) | The same rectangular model edge over two slim cross-braced posts, tips alone, or dots with short direction strokes. Keep that edge aligned across the cycle. |
| [Model](../../assets/icons/model.svg), [X-ray](../../assets/icons/xray.svg) and [Mask](../../assets/icons/mask.svg) | A solid object, its internal edges, and the 2D exposure silhouette of one layer. |
| [Perspective](../../assets/icons/perspective.svg) and [Orthographic](../../assets/icons/orthographic.svg) | The same cube seen at the same angle. Its depth edges converge in perspective and run parallel in orthographic projection. |
| [Drop to plate](../../assets/icons/drop-to-plate.svg) and [Lay on face](../../assets/icons/lay-on-face.svg) | Downward movement to the platform, and the chosen face placed flat. |
| [Printer](../../assets/icons/printer.svg) and [Resin](../../assets/icons/resin.svg) | A suspended build platform over a vat, and a bottle with a visible liquid level. |

When thin gaps close at 14 pt, simplify the shape or open the gap. If a viewer reads a
different command, change the silhouette before adjusting the tone. Compare familiar
files, status signs and shortcut symbols to their conventions.

## Regenerate and wire

Run the authoring commands from the workspace root with Python that has `fonttools` and
`skia-pathops` available. The face was built with versions 4.55.3 and 0.9.2 respectively.
Use an isolated Python environment if the packages are missing.

```sh
python3 assets/icons/build-font.py
cargo fmt --all
```

The [generator](../../assets/icons/build-font.py) writes both
[`encrust-icons.ttf`](../../assets/icons/encrust-icons.ttf) and
[`glyphs.rs`](../../crates/encrust-ui/src/ui/icon/glyphs.rs). Keep both in the change with
the SVG. The generator assigns private-use codepoints in filename order, so adding a
filename may shift later codepoints. Application call sites use the named constants.

Use the existing widget and the size from
[`theme::glyph`](../../crates/encrust-ui/src/ui/theme/glyph.rs). In widget code,
a glyph is drawn as text and shows its primary plane. A control that can be on, such as a tool
of the row, an icon toggle or an open page, paints through
[`icon::paint_state`](../../crates/encrust-ui/src/ui/icon.rs), which lays the quieter planes
beneath the silhouette while it is on. Pass the control's theme ink through. Keep the accessible control name and tooltip on the
widget, independent of the drawing.

This step ends with the SVG, the generated face and bindings, and the correct command
rendering its own named glyph through the existing widget.

## Review and hand off

- Compare old and new side by side at 14, 16 and 21 pt on both Encrust themes. Draw each
  with the same renderer, scale, background and ink. For a standalone SVG review,
  inline the SVG in the preview so `currentColor` inherits from each card.
- Include neighbouring glyphs at actual size, especially for controls whose labels
  disappear in a narrow window. Use a separate 64 px view to see rough joins, overhangs
  and trapped gaps. The enlarged view helps diagnose defects visible at working size.
- Check every edited sibling that shares geometry. In the support cycle, the whole
  structure, tips and contacts must be distinguishable with the labels hidden. In Cut,
  Slice and X-ray, check that the knife, layer stack and internal edges read differently.
- For changes in the window, use the [snapshot workflow](../decisions/0215-the-panels-are-pictured-and-compared-by-hand.md)
  within the verification scope requested for the task. For a batch, provide a labelled
  comparison grouped by command. Mark stale or unavailable previews explicitly.

In the handoff, list the changed symbols, link the comparison, and record the sizes,
themes and checks actually completed.
