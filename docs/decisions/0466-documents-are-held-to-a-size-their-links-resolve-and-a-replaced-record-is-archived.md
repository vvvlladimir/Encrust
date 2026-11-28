# 0466. Hold documents to a size, check their links, and archive a record replaced whole

- **Status:** Proposed
- **Date:** 2026-11-28

## Context

`docs/` holds 528 Markdown files and 45 000 lines, 466 of them decision records. An agent
pays for every line it opens, and a stale line misleads it more than a missing one. Code is
held to its sizes by `cargo xtask hygiene`; documents were held only by the sentence "well
under a page", which nine design pages (up to 801 lines) and twenty records (up to 139) had
outgrown. Splitting `cli.md` and `features.md` into pages showed that a split or a move can
leave a link dead with nothing to notice. A record superseded whole could only be deleted
once no other record named it, and every one of the fourteen is named by its successor.

## Decision

- `cargo xtask hygiene` holds a page under `docs/` to 300 lines and a decision record to
  100, by the same ratchet and baseline as code. The decisions' index and template and
  `docs/decisions/archive/` are not held. The entries over at the start were written into
  the baseline once, as the baseline itself first was.
- `cargo xtask links` checks that every relative link in the repository's Markdown names a
  path that exists and an anchor a heading of it, with code and links with a scheme apart;
  CI runs it beside `arch`. It needs no dependency and no network.
- A record superseded whole moves, unchanged, to `docs/decisions/archive/`; the index lists
  it under *Replaced outright*, and `.ignore` keeps the archive out of search. Its number is
  kept, so a reference to it by number still finds it.
- The current state is read in `docs/architecture.md` and `docs/design/`; a record is
  opened for why, never for what holds now (`AGENTS.md`).

## Consequences

A page that grows past its limit is split before it is extended, as a file of code is. A
dead link fails CI on the commit that made it. The archive stays readable by path and in
git, but an agent searching for a topic no longer lands on a decision that no longer holds.
A limit of 300 lines may prove too tight for a format's specification; that would show as
pages split at no named seam, and reopens this.

## Alternatives considered

### Delete a record replaced whole

What the index's rules allowed. It loses the argument the successor answers, and needs
every record naming it edited, which the rule that a committed record is frozen forbids.

### An external link checker

The usual way. It is a new dependency for CI, and its strength, the network, is what a
local check of a split does not need; the check here is some 230 lines with its tests.

### The option that won, and what it costs

Two more limits to bless after a split, and a slug rule written here that must follow the
forge's: a heading whose anchor the forge renders otherwise fails the check falsely until
`slug` is taught it.
