# 0504. A switch leaves the holes drilled while it is off without a plug

- **Status:** Proposed
- **Date:** 2026-12-17

## Context

Every drain hole got a plug as soon as it was cut (ADR 0313), and a hole whose plug was gone
got one again on the next cut of that model's plugs. Asked in discussion #321: a user wants to
drill some holes with no plug and keep the plugs already laid. Taking every plug away while a
switch is off was tried first and rejected: plugs placed by hand would be lost.

## Decision

- The Drain tool's Plugs heading carries a switch, `DrainState::plugs`, on at first and saved
  with the project and its presets. It decides only for the holes the tool drills while it
  stands: a click, a pocket's button, Drill all and Auto.
- `PlugsLaid` gains `unplugged`: the holes of `holes` that go without a plug. A hole drilled
  with the switch off joins it (`plug_last`); `PlugsLaid::unplugged_after` carries it to every
  later record while the hole stands, and drops it with the hole. A hole is the same at any
  depth, as a wall built or changed drills a drain on through it.
- `core_document::plugs_to_cut` cuts a plug only for a hole whose plug is not kept and that is
  not in `unplugged`, for the window's background cut and the document's `Plugs` edit alike.
- A recipe's drain step, an agent and Check's repairs drill as the command line does: with a
  plug, or none by their own `plugs` flag.

## Consequences

- Turning the switch on plugs the holes drilled from then on; the bare ones stay bare.
  Changing the gap or the wall cuts again only the plugs there are.
- A file without `unplugged` plugs every hole, as before. Format 9 is unreleased, so both
  new fields join it.
- A plug deleted by hand from a hole not in `unplugged` is still cut again on the next change
  to that model's plugs. Reopen if that is reported.

## Alternatives considered

### The switch takes every plug away while off

Simple, as a model asking for no plugs; but it threw away plugs placed by hand, and the user
wants the switch to filter what is added.

### A `plug` flag on each `DrainHole`

Every hole would carry it, from the window, the command line and a plate file. It touches
`HoleSize` and every place a hole is made, for what only the plugs read.

### The option that won, and what it costs

The decision lives in the plugs' record, not on the hole: `plug_last` has nothing to write to
on a model with no record, which a model has only from opening a project to the next frame.
