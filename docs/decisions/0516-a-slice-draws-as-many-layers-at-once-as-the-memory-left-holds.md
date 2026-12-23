# 0516. A slice draws as many layers at once as the memory left holds

- **Status:** Proposed
- **Date:** 2026-12-23

## Context

The browser window starts on the memory it is granted, from 4 GiB down to 512 MiB (ADR 0512),
and did not know how much that was. It drew one layer for each worker thread at once whatever
the plate, and a plate too large for the memory left ended in a trap: the job lost, its memory
held until a reload. Drawing 9000 pillars on a 16K panel takes 180 MB a layer at a time and
740 MB with seven at once, so the same plate fits or not by that number alone.

A browser tells neither what is free nor, once granted, what the limit was, and the size of a
wasm memory says only the most it has ever held.

## Decision

- `core-engine` tells what a run will hold from its geometry: `Plate::fits_to_bake` before
  baking, `Run::fit` after, which lowers the layers drawn at once to what fits. The figures are
  in `docs/design/slice-memory.md`. A core is handed the bytes free and never asks for them.
- The page hands the window the size its heap may grow to, and the window's allocator counts
  the bytes in use. An eighth of the heap is left out for the gaps between allocations.
- Where not even one layer at a time fits, the slice is held back and a notice says what it
  needs and what is free. *Slice anyway* goes on a layer at a time; the close drops the slice
  and the rest of its run.
- The check run in the background and the measurement Preview and Check read hold up to eight
  layers a thread, more than a slice, and start on their own. They keep to the same room: a
  background check that does not fit is left out, a measurement asked for says why it is not
  made, and neither is tried again until the plate changes.
- Only the layers drawn at once are lowered. The pool keeps its threads: an idle one costs its
  2 MiB stack, and cutting and coding still use them all.
- The desktop window and the command line are granted no fixed amount, so nothing is held back
  there; `--raster-window` sets the number by hand.

## Consequences

A dense plate slices slower on a small device instead of ending the job. Two atomic additions
are paid on every allocation in the browser, beside a lock its allocator takes anyway. The
estimate has to follow changes to the runs, the contours or the fold: the example shows it
drifting. A file written in memory, where the browser keeps no private storage, is not
counted. A system may still close a page for the memory it uses.

## Alternatives considered

### Fewer worker threads for a smaller limit

A fixed table from limit to threads needs no estimate, but it slows every plate on a small
device, nearly all of which fit, and still traps on the few that do not.

### Read the free memory from the size of the wasm memory

Nothing to count, but memory once grown is never handed back: after one large plate the
window would hold back every other.

### The option that won, and what it costs

A model fitted to measurements, which errs towards holding a plate back; *Slice anyway* is
there for when it is wrong.
