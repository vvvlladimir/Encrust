# 0494. Dim a step between layers where the surface faces the plate

- **Status:** Proposed
- **Date:** 2026-12-15

## Context

Edge grey works inside one layer: a pixel is lit by how much of it the middle plane covers.
On a shallow slope the step a layer leaves runs `h / tan θ` across the panel — 0.5 mm, ten
pixels, at 0.05 mm layers and a slope of 0.1 — and that step stays (#289).

A layer of an MSLA machine cures from the film towards the layer before it, the dose
falling as `exp(-d / Dp)`. A surface facing the plate (an underside, an overhang) puts its
material on the film side of the band, so a dimmer pixel cures a thinner slab exactly where the
material is: grey control of sub-layer cure depth was shown for such surfaces (Pan, Chen and
Zhou 2011). A surface facing the film (a top, a dome) wants material against the layer
before it, which a dim pixel cannot reach without curing the film side first; the same work
turns to a meniscus for those.

The light of every later layer reaches into this one too, `q = exp(-h / Dp)` of it a layer.

## Decision

`EdgeSmoothing::smooth_layer_steps` (`--smooth-layer-steps`, the window's Edge smoothing
switch, MCP `smooth_layer_steps`) turns it on; off by default, a switch of its own beside
anti-aliasing, and none on a `binary_only` machine. `PanelOverrides::of` carries it with the
resin's `Dp`, or the assumed 0.10 mm (ADR 0143), as `Grey::layer_steps`.

A panel that dims steps reads `STEP_SAMPLES`, five, planes a layer: `Cutting::sampled_for`
raises the cut to them for the file, the window's preview and the PNG stack alike. Odd, so
the middle plane is the one a single sample cuts.

Each plane is filled on its own as the edge asks, by exact coverage or binary, lowest first,
and the five merged pixel by pixel; with a binary edge the dimmed step is the only grey, and
`RasterSettings::writes_grey` has the file state grey for it:

- light on more of the upper planes than the lower: the surface faces the plate. With `m` the
  brightest plane's coverage and `f` the mean over `m`, the share of the layer filled, the
  pixel takes `m · (q^(1-f) - q) / (1 - q)`: the dose that, with the light of the full layers
  after it, cures that share from the film, measured against what a full layer cures. The
  cure threshold `Ec` cancels, so only `h` and `Dp` are needed.
- otherwise it keeps the middle plane's coverage, as one sample would.
- facing the plate within `HELD_MARGIN_MM`, 0.2 mm, of a support's section on any plane, it
  keeps the middle plane, so a contact holds as without this; the hold fades over
  `HELD_FADE_MM` either side of the margin, leaving no rim.
  `Solid::supports` holds the trees and the raft apart from the models, `bake` fills it, and
  each layer marks their contours in `Layer::supports` while keeping them in `contours`.

The result then takes the blur, the ladder and the grey range like any edge.

## Consequences

An underside fades over the run of its step in fifths of a layer instead of stepping, on
every format that carries grey. A top keeps its steps: that is the physics, not a gap.

Cutting and filling cost five planes a layer when it is on. A shallow underside writes a
ramp of greys tens of pixels wide each layer, which grows a run-length file. Planes asked
for thin features are united by brightness only while this is off; on, a pixel not facing
the film keeps the middle plane.

`q` is the layer's own: every layer after it is taken as thick and as exposed. Adaptive
heights and exposure bands break that only in the few layers under a change, as far as the
light of the layers past it still reaches, `q` falling a layer.

The dose assumes a grey's light is proportional to its value, as edge grey already does;
`Display::grey_min` and `grey_max` correct a panel that is not. Reopen on a print of a
shallow underside and a dome, with and without it, that shows the fade wrong in either.

## Alternatives considered

### Blend each layer with the layers next to it

A pass over neighbouring masks, which another open slicer built and has since emptied. It
needs a window of masks across layers and reads no geometry the planes do not already give.

### Linear grey, the share filled times 255

Simple and what a reader expects. It ignores the light later layers add, so it over-cures
the thin end of every fade.

### Grey the supports too, and shrink their tips to make up for it

What another open slicer offers. A support's tip narrows upward and so already keeps the
middle plane here; what a dimmed step would weaken is the ring of underside round a contact,
which the margin keeps as one plane draws it instead.

### Apply it to tops as well

A dim pixel over a top either cures through, changing nothing, or cures a skin on the film
side not joined to the layer before. Neither smooths a dome.

### The option that won, and what it costs

`Layer` grew `thickness_mm`, `supports` and an order for `extra`, lowest first, that only
this reads; supports are cut in a slicing call of their own. The margin is a typical
contact's radius, not a measured one.
The dose rests on an assumed `Dp` for every shipped resin and on a panel answering grey
linearly; neither is measured yet, and the first print may move both.
