---
paths:
  - "crates/core-*/src/**"
---
# Project format rules

What `project.json` holds is a format older releases read (ADR 0496).

- Every change to what a manifest serialises — a type in `core_engine::project::Manifest`,
  or one it holds from another crate — raises `VERSION` in `project/header.rs`, once a
  release: while no release has written the current number, the change shares it.
- A field removed, renamed or given another meaning or unit, or a new enum value, raises
  `MIN_READER` to that `VERSION` too. A new field with `#[serde(default)]` does not.
- A field is never required in a newer format: it is added with a default.
