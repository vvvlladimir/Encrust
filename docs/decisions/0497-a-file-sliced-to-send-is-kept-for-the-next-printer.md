# 0497. Keep a file sliced to send for the next printer

- **Status:** Proposed; amended by 0499 (a waiting file belongs to its plate)
- **Date:** 2026-12-15

## Context

The plate card's primary slices into the temporary directory, sends the file to the bound
printer and deletes it once the upload ends (ADR 0348). The window held one landed file for
every printer, so after a switch to a second printer the card still offered Start print. That
press started a file the second printer had never received, and Send did not come back (#313).

A user with several printers of one model wants the same plate on each. Each send sliced the
plate again: a minute or more of work, repeated to make the same bytes.

## Decision

- The window remembers each landed file by the key of the printer it landed on
  (`Target::key`). Start print is offered, and starts a file, only on the printer holding it.
  A plate sliced anew forgets every landed file, which holds an older plate.
- A file written to be sent is kept with what it was written from, `slicing::SliceInputs`:
  the stack fingerprint (plate and cutting) plus the printer, resin, edges, exposure bands,
  islands and format. The inputs also hold the plate's models, so a mesh the fingerprint
  names by address is not freed and its address reused. While those inputs still hold, the
  card offers **Send**. Send uploads
  the kept file unchanged. A change to any input sends Slice and send back.
- The kept file is deleted when another file replaces it, or when the window closes, if the
  window wrote it to the temporary directory (`network::is_temporary`). A file the user
  named elsewhere is never deleted. A Prepare run that sends waits out an upload under way,
  whose file the new one would replace.
- The command line and the agent server already write once and send the file as often as
  they are asked (`printer send`, `write_file` then `send_to_printer`). Nothing moves into
  a core.

## Consequences

- Sending to a second printer of the same profile takes one upload and no slice.
- A failed upload keeps its file, so Send tries the same bytes again.
- `SliceInputs` must list every input of `Slicing::start` that changes the file. A new
  print setting left out of it would send a stale file; a test changes each input it has now.
- One sliced file is kept at a time. Its size is that of one sliced plate in the temporary
  directory, and the meshes it was cut from stay in memory until it goes.
- Only a file written to be sent is kept: after Slice to a file, the card still offers
  Slice and send.
- The file keeps the name it was sliced under; after a model is renamed or the file name
  template changes, it goes under the old one.

## Alternatives considered

### Re-slice on every send

This is the old behaviour. It is the simplest, but every extra printer pays a full slice for
the same bytes, and the issue asks for Send without one.

### Key the kept file by a hash of the whole request

A hash would need `Hash` on the printer and resin profiles, which hold floats. The window
compares the kept inputs with its own state on every frame, and a field-by-field comparison
costs no clone and no serialisation.

### Keep a file per printer

This would let a different printer profile reuse an older file, but a file written for one
profile is wrong for another. One file, invalidated by any input, is enough for the case asked.

### The option that won, and what it costs

A list of inputs that must stay complete as print settings grow, and one sliced file held in
the temporary directory while the window is open.
