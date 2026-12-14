# 0493. Stand a plane cut at any angle, by its normal or through three points

- **Status:** Proposed
- **Date:** 2026-12-14

## Context

A plane cut could only stand square to X, Y or Z: `Edit::Cut` held `axis` and `at_mm`, the
project's `cut` state held `axis` and `height_mm`, `--cut` took `x|y|z:MM` and the server's
`Cut` an axis. Below that the work was already general: `core_joint::cut_and_join` takes any
`Plane`, and joints, pillars and lay-flat follow its normal. A slanted cut was reachable only
as a knife line, aimed by the camera and with no dovetail. Users asked for a plane at any
angle, and for one set through three points on the model (#303).

## Decision

- `Edit::Cut` holds `normal: Vec3` and `at_mm`, the plane's distance from the plate's origin
  along it. An edit written with `axis` reads as that axis's unit vector, so older edits,
  recipes and links still read; a normal with no direction is `ApplyError::NoDirection`.
- `core_geometry::Plane::through` stands a plane through three points, refusing points on
  one line, its normal turned to the positive side of the plate axis it is nearest, Z on a
  tie, so "upper" means what it means for that axis's square cut.
- The window keeps `axis` and `height_mm` and adds `tilt_deg`, two turns about the other two
  axes in turn (`Axis::others`), about the point where the plane crosses the line along its
  axis through the model's centre of mass. A project without it reads square.
  `CutState::stand_on` sets axis, tilt and height from a plane, which is how three points
  picked in the window become one.
- The command line takes `--cut DX,DY,DZ:MM` beside `--cut x|y|z:MM`, and
  `--cut-plane "X,Y,Z X,Y,Z X,Y,Z"`; the server's `Cut` takes `axis` or `normal` with `at_mm`,
  or `through_mm`, each its flag.

## Consequences

- One plane cut serves every door; the window's tilt and points are input over the same
  `Edit::Cut` the command line and the server send.
- A slanted plane cut gets every joint, dovetail included, and pillars over a hollow
  model's cavity, as a square one does.
- The window's tilt is measured from its axis, so a plane past 45° off one axis is still
  shown on it; three points picked choose the nearest axis, keeping both tilts under 55°.
- The offset is measured along the axis, not along the normal as #303 proposed: a tilt turns
  the plane about a point that stays put, where along the normal it would swing.
- Reopen if a tilt by dragging a handle in the view is wanted; it would set the same
  `tilt_deg`.

## Alternatives considered

### Keep `axis` in the edit and add a tilt beside it

It changes nothing for an edit already written, but two angles about named axes are the
window's input, not what a cut is; the command line and the server would each turn them
into a normal again.

### The normal in the window's state too

One field in place of three, but the panel shows an axis and a height measured along it;
recovering them from a bare normal on every frame would move the plane as the axis
changed under it.

### The option that won, and what it costs

`Edit::Cut` reads two shapes of the same field for good, and the window converts between
its tilt and a normal both ways, which a test holds to the identity.
