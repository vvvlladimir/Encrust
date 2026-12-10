# 0484. Export the models as a 3MF or an STL, as they print

- **Status:** Proposed
- **Date:** 2026-12-10

## Context

What Encrust does to a model — repair, cut, relief, hollow, drain holes, supports — reached
nothing but a sliced file and the `.encrust` project, which no other program opens. A print
service, a printer run by another program, a CAD package or a model site takes a mesh.
`core-mesh-io` read STL, OBJ and 3MF and wrote nothing; a binary STL writer lived in
`core-samples` for the test prints alone.

3MF (core specification 1.4) states its unit, keeps objects apart under their names and
deflates; it requires distinct indices in a triangle and at least four triangles in an
object of type `model`, and lets a reader ignore or replace objects of type `support`, which
it must not fill. STL states no unit, keeps no names and counts its triangles in 32 bits.

## Decision

- `core-mesh-io` writes both: `write_mesh`, `write_mesh_file`, `mesh_bytes` over
  `ExportPart`s, each a model's name, body and supports, the format picked by the
  extension (`MeshFormat`). The test prints' STL is written by it; `core_samples::stl` is
  gone.
- A 3MF holds each body and each model's supports as an object of type `model` (supports
  named `<model> supports`), each placed once in the build, in millimetres. A triangle
  naming a corner twice is dropped, an object left with fewer than four is left out. A
  binary STL holds every triangle in one list, with its unit normal, under a header that
  does not begin with `solid`.
- `core-engine` gives `export_models`: each model where it stands on the plate, its drain
  holes and channels taken out exactly, its trees and raft beside it or left out, and no
  shrinkage — that belongs to one printer and resin. A model whose holes cannot be cut is
  written whole and says so.
- The same run reaches every front end: `encrust export … -o plate.3mf
  [--without-supports] [--only ID]`, the window's File › Export models (the picked models,
  or the plate when none is), and the server's `write_file` with a `.3mf` or `.stl` output,
  which needs no printer named.

## Consequences

Another program opens what Encrust prepared, holes and supports in. Supports are separate
bodies touching the model, not one union with it: a reader that unites overlapping objects
(3MF requires it) prints them as one, an STL reader takes the triangles as they are. A
hollow's cavity is its inward-wound inner shell, which the positive fill rule of 3MF and
every resin slicer read as empty. A binary STL past 4 294 967 295 triangles is refused;
a 3MF part past 4 GB is written as Zip64. Reopen if a reader is found that needs supports as
`support` objects or one closed union.

## Alternatives considered

### Write supports as 3MF `support` objects

The type the specification has for them. Rejected: a reader may ignore them or swap in its
own, and must not fill them, so solid trees could vanish or print hollow.

### Unite each model and its supports into one closed mesh

One manifold body per model. Rejected: a boolean over millions of support triangles costs
seconds to minutes per model, and both formats' readers already unite what overlaps.

### The option that won, and what it costs

Two writers to keep beside the readers, a 3MF whose supports are bodies a reader cannot tell
from a model but by their name, and an STL that cannot say which triangles were supports.
