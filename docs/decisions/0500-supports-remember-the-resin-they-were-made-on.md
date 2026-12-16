# 0500. Mark supports with the resin they were made on

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

Each plate prints on its own printer and resin (ADR 0498). A model moved to another plate
keeps its pose and supports, and #286 asks the check to say when the resin there is
different. Supports are not grown from the resin, so nothing on a model recorded what it was
prepared on: a check after the move had nothing to compare the plate's resin against. The
window, the command line and MCP must give the same answer (one logic for every door), and a
project saved in one must carry the answer to the others.

## Decision

- **The supports carry a mark.** `objects[].supports.made_on` is `{ resin, supports }`: the
  catalogue id of the resin of the plate the supports were made on, and a key of the supports
  it was taken for (`supports_key`, the first eight bytes of a SHA-256 of the points and
  frozen trees). It is written into format 9 with `#[serde(default)]`; supports read
  without it are marked, before any edit, with the resin their plate has as opened.
- **Supports changed since they were marked take the plate's resin.** Every project written
  marks them (`Manifest::mark_supports_made_on`): a mark whose key still matches the
  supports is kept, and supports made since take the resin of their plate. The window marks as
  it goes, by the supports' revision, so it does not hash on every frame (`Scene::
  mark_supports_made_on`).
- **The check names a mark that differs from the plate's resin.** `other_resin` is the one
  rule. The window's Check has a card for it, *Supports for another resin*; a row picks the
  model and opens Supports. The command line reports it as `supports.made_for_resin`. It is a
  warning: nothing stops a cut.
- A model without supports, or a plate without a resin, names nothing.

## Consequences

- A model moved onto a plate printing another resin, or a plate whose resin is changed, is
  named until its supports are made again.
- A mark is written whenever a project is saved, by any door, with no hook on every way
  supports change.
- A new key formula would leave earlier marks naming nothing; the hash is versioned only by
  this ADR.
- Reopen this if supports are grown from a resin's numbers, which would make the mark a
  reason to grow them again rather than a warning.

## Alternatives considered

### A mark only in the window's session

Set when a model moves across resins, and lost on save. The command line and MCP would never
see it, which breaks one logic for every door.

### Hook every change to supports

Mark at each edit in the window, the command line and core-document. There are too many
paths that change supports, and one missed would leave a wrong mark.

### The option that won, and what it costs

A hash of the supports is written with every project save, and the window keeps one more
field on each model. Supports made before this release are taken as made on the resin their
plate has when the project is first opened, which an older project had one of for every plate.
