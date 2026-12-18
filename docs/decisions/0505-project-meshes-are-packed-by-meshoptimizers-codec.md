# 0505. Pack a project's meshes with meshoptimizer's codec

- **Status:** Accepted
- **Date:** 2026-12-17

## Context

A `.encrust` holds each mesh as raw little-endian numbers, 12 bytes a vertex and 12 a face,
deflated by the zip. Keeping the finished model beside its source, so a project with drain
holes opens without cutting them again, would double that. A painted patch is a set of face
indices (ADR 0092), so whatever stores a mesh must give back every face, in order, with its
corners in order, and every coordinate to the bit.

Measured on four models of 142 thousand to 1.5 million faces, zipped as the project zips
them, best of three reads:

| Faces | Raw | 3MF | Codec |
|---|---|---|---|
| 175 k | 1.7 MB · 9 ms | 2.5 MB · 80 ms | 1.1 MB · 7 ms |
| 142 k | 1.5 MB · 7 ms | 2.1 MB · 72 ms | 1.2 MB · 6 ms |
| 406 k | 5.0 MB · 25 ms | 7.4 MB · 216 ms | 4.3 MB · 25 ms |
| 1.5 M | 13.8 MB · 75 ms | 20.1 MB · 728 ms | 9.7 MB · 59 ms |

## Decision

- A mesh blob is `ENCP`: the counts, then the vertices by meshoptimizer's vertex codec and
  the indices by its index-sequence codec, both through `meshoptimizer-rs`, which the window
  already builds with (ADR 0259). `core-engine` gains it.
- The sequence codec, not the triangle one: the latter may start a face at another corner.
- A mesh whose unpacked vertices or indices pass half the codec's default workspace, 512 MB,
  is written raw, `ENCM`, as before; both are read.
- A reader unpacks nothing whose counts its bytes cannot hold: an index packs into one byte
  at least, and there are no more vertices than three a face and 128 a packed vertex byte, so
  a forged header costs no memory.
- Format 9 is not yet released and its `min_reader` already refuses v0.10.0, so the packed
  blob joins format 9 rather than raising it.

## Consequences

- A project is 14–35 % smaller and reads no slower; every coordinate and face comes back
  exactly, checked by a round trip.
- Every file written before reads as it did.
- A build of format 9 made before this change reads a packed blob as a bad mesh.
- Reopen if the crate's codec turns out to differ from meshoptimizer's on a file, or if a
  reader for another language must open projects.

## Alternatives considered

### 3MF inside the project

One writer for export and project, a published format, and a project other programs could
open. But XML: larger than raw even zipped, and about ten times slower to read.

### The `meshopt` crate, binding meshoptimizer's C++

The reference codec, but a C++ build in every target, the browser's included, for what the
pure-Rust port already in the tree does.

### The option that won, and what it costs

`meshoptimizer-rs` is young and has one author (ADR 0259); the project format now depends
on its codec staying byte-compatible with meshoptimizer's.
