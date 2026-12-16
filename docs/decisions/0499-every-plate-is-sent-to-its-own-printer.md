# 0499. Send every plate to its own printer

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

ADR 0498 put each plate on its own printer and resin, for a farm printing one large print on
several machines. Sending was still made for one plate. The window remembered one network
printer per profile, so two plates on two printers of the same model went to one of them.
The bound printer was looked up when the file was written, not when Send was pressed, so a
plate brought to the front while another was cut sent that file to the new plate's printer.
A new slice cleared every printer's waiting file (ADR 0497), so sending the second plate took
Start print away from the first. Slice all was only in the File menu.

## Decision

- **A plate names the printer it is sent to.** `PlateEntry::send_to` is the address of one of
  the machines its printer profile lists, `None` for the one last chosen for that profile.
  A new field with a default in format 9 (ADR 0498). Picking a printer on
  the card writes it on the plate in front, a plate brought to the front binds it, and a
  plate moved to another printer drops it. Like a plate's printer it is one undo step
  (ADR 0498).
- **Where a file goes is fixed when it is asked for.** Slice and send, Prepare's save step
  and Send all keep a `network::Destination` (name, key, wire) with the stack being cut. The
  window sends the written file there, whichever plate is in front then.
- **A waiting file belongs to its plate.** `Network::sent` holds each file with its
  `PlateKey`. A new slice clears only that plate's files, and Start print shows only on the
  card of the plate whose file waits on the bound printer. Each plate keeps its own file for
  Send (ADR 0497).
- **Uploads wait their turn.** One errand runs at a time; files asked for meanwhile queue,
  each with its destination. Failures are reported together once the queue is empty.
- **Send all, from the card and the File menu, through a sheet.** From two plates holding a
  model, a caret on the card's primary opens *Slice all N plates* and, where some plate prints
  on a networked printer, *Send all N plates…*, which opens the Send plates sheet: a row a
  plate, where its printer, resin and machine are changed in place and a plate is switched
  off for the run. A plate on a printer that takes no files over the network is listed off
  and held, never holding the rest back. Send cuts each plate switched on on its own machine
  into the temporary directory and sends it to its own printer. A plate not bound takes, by
  `PrinterProfile::machine_for`, the machine last chosen, else the first its profile lists that
  no other plate of the run takes, and past one that is silent or printing the next that is
  free. It starts only when every plate switched on can go: each printer is the user's,
  found, answering, speaking its protocol and not printing. Otherwise its row says why, and
  nothing is cut.
- **Every-plate runs check all plates first.** Slice all refuses before cutting anything
  when a plate's printer or resin is not here, its supports still grow, or its own machine
  refuses its panel (no resin, bands or adaptive layers it cannot read). Each file is
  named with its own plate's printer, resin and layer height. It is written in the container
  picked for that plate while it was in front, where its printer reads that container.
- **The command line.** `slice --all-plates --send [--start]` picks each plate's machine by
  the same rule, writes and does not send a plate on a printer with no network,
  `--skip-plate N` leaves a plate out as one switched off, or `--send-to ADDRESS` where one plate goes, and like the window cuts nothing unless every
  printer answers and is free. An upload that fails is named at the end and the run exits 1.
  `--send-to` with `--project-out` records the address on the plate. MCP jobs are one plate
  each and take nothing new.

## Consequences

- A farm of identical printers takes one Send all: each plate goes to its own machine, as
  long as the profile lists one for each plate.
- A project opened on another computer may name an address that machine does not list; its
  plates then go to the printer last chosen there.
- The plate card has a third control from two plates on. Its primary is narrower by one square.
- Reopen this if printers need to be told apart by something steadier than the address a
  profile lists, or if uploads to different printers should run at once.

## Alternatives considered

### The plate's printer in the session only

No format change. But the binding would be lost on quit, and the command line could not
read it.

### Uploads in parallel

Uploads to different printers would end sooner. But a send errand owns the card's progress
notice and its Cancel, which assume one errand. A queue keeps both.

### The option that won, and what it costs

The address in the project is the user's network layout written into a shared file. A board
whose DHCP address changes is matched only by the profile's own list, as Slice and send
already matches it. Send all waits for every plate to be sendable, so a single silent
printer holds back the rest until it is fixed or its plate is moved.
