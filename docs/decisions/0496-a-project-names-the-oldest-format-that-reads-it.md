# 0496. A project names the oldest format that reads it

- **Status:** Proposed
- **Date:** 2026-12-15

## Context

`project.json` carried one number, `version`, and a reader opened only the numbers it
knew. Any new number shut out every older release, even for a change it could have read
past. Keeping the number did not help either: 0.11 dropped `array.gap_mm`, a field 0.10
requires, so 0.10 refused a file 0.11 wrote as "damaged" although nothing in it was.

Few people use Encrust yet, so the format can be redone once. Losing 0.10 is the price.

## Decision

From format 8, the header of `project.json` is three keys, read before the rest:

- `version`: the format written;
- `min_reader`: the oldest format whose reader opens it, `core_engine::project::MIN_READER`;
- `written_by`: the Encrust release that wrote it.

A reader refuses a file whose `min_reader` is newer than its own format, naming the release
that wrote it (`ProjectError::TooNew`). It opens any other, reading past the keys it does not
know. A manifest of an older format is brought up by a chain of steps on its JSON, one for
each format that needs one; serde's defaults and aliases cover the rest.

`min_reader` rises only when an older reader would misread a file: a field removed,
renamed or given a new meaning, or a new variant of an enum. A new field with a default
leaves it alone.

A project from a newer format is never written over: `save` refuses with
`ProjectError::NewerOnDisk`. The window warns on opening one and its Save asks for a new
name. The command line warns on stderr, and `--project-out` gets the same refusal. CI opens
a project written by the tree with the latest release, which must open it or refuse it by
its format.

## Consequences

A release opens projects from later releases until a change raises `min_reader`. When it
cannot, it says which release to update to instead of calling the file damaged. Nothing a
later release wrote is lost to an older one, because the older one saves under a new name.

Encrust 0.10 and earlier refuse every project from 0.11 on, by its format number. Each
change to the manifest now has to decide whether `min_reader` rises; a wrong "no" opens a
file wrongly without any error. The CI check catches the parse failures, not every
misreading. Reopen this if keeping `min_reader` right by review turns out to fail.

## Alternatives considered

### Keep unknown keys and write them back on save

An older release would then pass a newer one's data through. Rejected because that data
can stop matching the plate: a model moved or deleted in the older release keeps settings
made for where it was, and keys held by object index move to a neighbour.

### Read past an unknown enum value

Possible with an `Unknown` variant on every enum, or by dropping the failing value by its
path with a new dependency, `serde_path_to_error`. Rejected because the first puts a
variant into every domain enum across crates. The second still fails on a required field,
and the file opens silently different. Raising `min_reader` refuses the file plainly instead.

### Keep format 7 and write `array.gap_mm` again for 0.10

That would have kept 0.10 reading, but not fixed the cause: the next such change would
break the same way.

### The option that won, and what it costs

`min_reader` is only as right as the review that sets it, and an older release refuses a
file whose new enum value it would have met nowhere that mattered.
