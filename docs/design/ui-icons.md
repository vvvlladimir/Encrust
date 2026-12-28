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

## The rules

One drawing hand for the whole set. The [generator](../../assets/icons/build-font.py) refuses a
source that breaks a rule marked ✓, as [`icon_rules.py`](../../assets/icons/icon_rules.py) states it.

| What | Rule |
|---|---|
| Canvas ✓ | `viewBox="0 0 24 24"`, nothing painted in the outer 2 units |
| Grid ✓ | every number of the geometry is a multiple of 0.5 |
| Line ✓ | 1.5 wide, round caps and joins, `currentColor` |
| Corner ✓ | radius 2 on a shape 8 or more across, 1 on a smaller one; a pill is half its side. Points of an arrow, a cube or a blade stay points, rounded by the join alone |
| Solid ✓ | only a dot, radius 1 as a detail or 1.5 standing alone, and the automatic star |
| Star ✓ | means *automatic* and nothing else: every `auto-` icon has it, no other does |
| Shapes ✓ | `path`, `rect` and `circle`, each inside a `<g>` |
| Meaning ✓ | stated in `<title>`; one drawing, one name, but for the pairs of `icon_rules.SHARED` |
| Tone ✓ | at most one, `fill-opacity="0.36"`, before the outline |
| Body | circle 18 across, square 16, wide 18 × 14, tall 14 × 18, whichever the object is nearest |
| Gap | 3 between the middles of two lines; what cannot keep it is left out |
| Angle | 90° and 45°; a solid seen from above falls 1 in 2, as in Model, Slice and Empty plate |
| Arrow | a 45° head: arms 5 when the arrow is the icon, 4 beside an object, 3 inside one |
| View | front on, no shadow; depth only where the third dimension is the meaning |

**A sign on an icon** keeps to its corner, and the base is the plain icon with that corner left open:

- top right, *how it is done*: the star, centred on (19, 5), its path copied from `icon_rules.STAR`;
- bottom right, *how it ended*: a tick, as on Test print;
- inside a file or a frame, *what is done to it*: a plus or an arrow, as on New project.

**The same thing is drawn the same way.** Copy the part from the icon that has it:

| Part | Take it from |
|---|---|
| File with a folded corner | `new-project` |
| Tray | `import`, `export` |
| Selection frame | `select-all`, `invert`, `drop-here` |
| Cube | `model`, `test-print` |
| Platform line, 16 wide at y 20 | `drop-to-plate`, `lay-on-face`, `arrange` |
| Model edge over supports | `supports`, `support-tips`, `support-contacts` |
| Ringed sign | `info`, `armed`, `clear`, `update` |
| Magnifier, mouse, sliders | `find`, `pointer`, `parameters`, `shape` |

## Draw the SVG

Start from a copy of the nearest icon in the tables above. Pick the body, set the object on it,
then take lines away until the meaning would go with the next one.

The outline is the last top-level `<g>` and the complete, recognisable silhouette: it is all a glyph
shows at rest. The tone, a `<g>` before it, appears only while the control is on, so two glyphs never
differ by tone alone. It fills the object, or the part the command works on. A caret, an arrow or a
key has none. Focus, selection, progress and warnings get their ink from the control.

`<title>` says what the glyph stands for in the window, not what is drawn: the generator makes it the
rustdoc of the name. `<desc>` says what is drawn.

Flatten transforms into coordinates. A hole in a tone is a compound path with `fill-rule="evenodd"`.
Begin an independent segment after a closed contour with an absolute `M`.

| Family | What must remain recognisable |
|---|---|
| [Hollow](../../assets/icons/hollow.svg) and [Drain](../../assets/icons/drain.svg) | A continuous wall around a cavity, versus a hole with resin leaving it. |
| [Cut](../../assets/icons/cut.svg) and [Slice](../../assets/icons/slice.svg) | A knife with a curved edge, and a stack of thin exposure layers. |
| [Supports](../../assets/icons/supports.svg), [Tips](../../assets/icons/support-tips.svg) and [Contacts](../../assets/icons/support-contacts.svg) | The same rectangular model edge over two slim cross-braced posts, tips alone, or dots with short direction strokes. Keep that edge aligned across the cycle. |
| [Model](../../assets/icons/model.svg), [X-ray](../../assets/icons/xray.svg) and [Mask](../../assets/icons/mask.svg) | A solid object, all its edges seen through it, and the 2D exposure silhouette of one layer. |
| [As printed](../../assets/icons/render.svg) and [Slice](../../assets/icons/slice.svg) | A sphere with a highlight, for material and light, and a stack of layers. |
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
of the row, an icon or text toggle or an open page, paints through
[`icon::paint_state`](../../crates/encrust-ui/src/ui/icon.rs), which lays the tone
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
