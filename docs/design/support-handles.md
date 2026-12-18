# The handles on picked supports

What is picked in Supports' Pick carries arrows along the plate's X, Y and Z and a square in each
plane. A drag on one is the carry of [`supports.md`](supports.md), held to a line or a plane.

## The carry

`viewport_panel/supports/handles.rs` starts a carry with `carry_at` and steps it with `aim`; a lone
tip is put by `put_tip` on the surface nearest where it stood plus the step. Every rule of a carry
holds: a joint carried aside drops to the height its branches allow, so the support may stand below
or short of the handles, and one that may not stand is drawn refused.

`core_supports::rises` says which parts a step up or down moves. A foot, the lowest run of a
small pillar, and a column a head hangs from with that head, keep their height; where nothing picked rises, only X, Y and the level square
are shown.

## What is drawn

- They stand on the middle of the parts picked, 80 points long against a model's 100, since
  supports stand close together, in the axis colours.
- During a drag they stand where the hand asks, not where the support was let stand, and keep the
  arrows they had at the press: a column may gain a knee on the way and so begin to rise.
- The amount stands by the cursor as for a model, and the reason of a refusal 22 points under it.
- Shift keeps 1 mm steps. They are away while a part itself is dragged, and while Shift is held
  over a part not picked yet, so it can be added from under them.

`gizmo/steps.rs` keeps them as a gizmo of their own beside the model's; whichever kind is shown
lets go of the other, or a handle no longer drawn would keep the pointer from the plate. The crate
names its XY and YZ squares crosswise, so the level one is its `TranslateYZ`.
