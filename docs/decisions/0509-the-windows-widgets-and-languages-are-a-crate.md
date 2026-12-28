# 0509. The window's widgets and languages are a crate

- **Status:** Accepted; amended by 0535 (`core-text` among what it takes)
- **Date:** 2026-12-18

## Context

`encrust-app` is 133 000 lines in one crate. Cargo compiles a crate whole, so one line changed in a
panel compiles them all, twice when tests are built, and on CI nothing else is left to compile
beside it at the end. 56 of its 64 modules import one another in a ring, so most of them cannot be
taken out alone. Four can: the design layer (`ui`), the catalogues (`i18n`), the notice (`status`)
and the interface's scale import nothing else of the window.

## Decision

`encrust-ui` holds those four, 13 000 lines, with their tests. `encrust-app` takes them under their
old names, so no path in a panel changed. `encrust-ui` draws and may take `egui`; it knows no
scene, tool or job, and takes of the workspace only the types its fields show: `core-geometry`,
`core-thumbnail` and `printer-profiles`.

`cargo hakari` leaves it out, as it does `encrust-mcp`: with `egui` in two crates it would put
`egui`, `wgpu` and `winit` into `workspace-hack`, and so under every core.

## Consequences

A change in a panel no longer compiles the widgets. A change in a widget still compiles the window.

`cargo test -p encrust-ui` alone builds `egui` once more, at its own feature set.

The next cut is drawn: without `panels`, `app` and `launch` the ring is the window's state and
tools, about 73 000 lines, and some dozen imports reach up from it, most of them `panels::Window`.
It widens the visibility of what the panels read, so it is its own change.

## Alternatives considered

### A crate for each tool

The shape the cores have, but the tools import one another through the scene, the jobs and the
undo history; the ring has to be cut first.

### Leaving it whole and compiling it faster

Debug information is already line tables. The other compiler backend and the parallel front end
need a nightly compiler, and the toolchain is pinned.

### The option that won, and what it costs

A tenth of the crate, not half. The catalogues' test reads the sources of two crates to find the
keys in use.
