# 0511. The browser module ships in parts under the host's limit for one file

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

The site's host serves no static file over 25 MiB (26 214 400 bytes), on any plan. The
window's module was 25 662 445 bytes in v0.10.0 and 26 766 661 in v0.11.0, whose `web` job
failed for it. The module grows with every release. The limit is on each file as stored; a
visitor downloads it compressed, 10.5 MB for v0.10.0.

## Decision

- After `wasm-opt`, `cargo xtask web` cuts the module into parts of at most 20 MiB. The first
  keeps the name `encrust_web_bg.wasm`; the others are `encrust_web_bg.1.wasm` and so on.
- `xtask` writes the list of parts into the page. The page fetches them together, joins them
  into one stream for the compiler and keeps each in the build's cache, as ADR 0399 has it.
- The release job checks every file of the build against the host's limit.

## Consequences

The module's size no longer blocks a release: a larger one is one more part. The download
and the running code are unchanged. A module under 20 MiB is one file, as before. What the
visitor downloads still grows with the module and nothing here bounds it. Reopen this if the
host's limit changes or the download itself becomes the problem.

## Alternatives considered

### Make the module smaller

`wasm-opt -Oz` took 1.2 % off v0.10.0's module, where v0.11.0 needed 2.1 %. Compiling for size
risks slower slicing, and either only puts the same failure off.

### Serve the module from object storage

No limit that matters, but a second store, a second deployment and code in front of a site
that is static files alone.

### The option that won, and what it costs

A part is not a module on its own, though its name ends in `.wasm` so that the host sends it
with the right type and compresses it. Whoever wants the module from a build joins the parts.
