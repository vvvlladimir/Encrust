# 0535. One crate carries the text face

- **Status:** Accepted
- **Date:** 2026-12-28

## Context

IBM Plex Sans Regular is both the window's text face and the one a label is written in unless
another is named. `encrust-ui` and `core-document` each compiled the file in as a `const`, which
the compiler lays down again in every crate that uses it: the released window held the same
200 KB three times. The command line writes labels too and has no `encrust-ui`.

## Decision

`core-text` owns the file as one `static`, `BUNDLED_FONT`. `core-document`, `encrust-app` and
`encrust-ui` read it there, so `encrust-ui` takes `core-text` beside the three crates ADR 0509
allows it. The other faces only the window uses, and they stay in `encrust-ui`.

## Consequences

The window holds the face once. A label and the panels cannot drift to different files.

`encrust-ui` now compiles after `core-text`, a small crate the window needed anyway. A face a
second crate comes to need moves to `core-text` the same way.

## Alternatives considered

### A `static` in each of the two crates

No new edge, but still two copies and two paths to keep the same.

### Handing the face to `encrust-ui` from the window

No new edge either, but `theme::apply` would take a font at every call, and the widgets' own
tests would need the file from elsewhere.

### The option that won, and what it costs

A drawing crate depends on a crate that builds meshes, for the sake of one file's bytes.
