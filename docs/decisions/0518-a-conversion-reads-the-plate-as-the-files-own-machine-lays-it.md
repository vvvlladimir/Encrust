# 0518. A conversion reads the plate as the file's own machine lays it

- **Status:** Accepted
- **Date:** 2026-12-23

## Context

`convert` took every file as cut for the printer the new one is for (ADR 0366), so it undid
and redid that printer's mirror. Two machines may share a panel and take its picture
differently: a `.goo` of the Saturn 3 Ultra holds the plate as it stands and a `.pm5` of the
same panel holds it half turned. A file moved from one to the other printed a mirrored part,
and nothing said so. Of 175 pairs of shipped printers and containers sharing a panel, 23 did.

## Decision

`core_pipeline::cut_for` finds the machine a file was cut for, and `Converting::cut_for` carries
it, so the mirror taken out is that machine's and the one put in is the new printer's:

- the printer the new file is for, where the file names it;
- else the printers of the file's panel, those it names or, where it names none, those that
  take its container, when all of them lay that container out one way;
- else nobody: the file is taken as before, and `convert` warns that it comes out mirrored if
  it was cut for another.

A ramp above the bottom block is no band for a machine that reads the header alone, whatever
transition it holds itself (ADR 0301), so such a file converts as it slices.

## Consequences

A part keeps its hand between any two printers of one panel whose file names its machine. A
printer the catalogue does not know, or knows by a wrong mirror, is still taken by its panel.
Most containers name the machine; those that do not rest on their panel and container.

## Alternatives considered

### Ask for the source printer by a flag

It is never wrong, but nobody who does not know of mirrors would give it, and the file mostly
says it.

### Refuse where the machine is not known

Most of such files are cut for the printer named, and the refusal would leave them no way.

### The option that won, and what it costs

A wrong machine name in a file now mirrors a part that came out right before.
