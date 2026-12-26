# 0524. SIGTERM stops a run as Ctrl-C does

- **Status:** Accepted
- **Date:** 2026-12-25

## Context

A run writes beside its output, into `encrust-*.part`, and removes that file when it is dropped.
ADR 0176 has the first Ctrl-C ask the run to stop so that it is dropped, and left open whether
other signals should. SIGTERM, which `kill`, `timeout`, a service manager and a container send,
still ended the process on the spot: the output stood, but the `.part` stayed, tens of megabytes
of a large stack, under a name no later run takes again or removes.

## Decision

**On Unix the commands that watch Ctrl-C take SIGTERM as its first press:** it sets the flag the
run reads, and the code is 130. `signal-hook` sets the flag, beside `ctrlc`, which keeps Ctrl-C on
every system.

A second SIGTERM forces nothing, where a second Ctrl-C does: `timeout` signals the run and then its
process group, so two come at once and the second would cut the cleaning up short.

`printer send` is left to the system's own SIGTERM. It writes nothing to take back, and a file going
up to `PrusaLink` has no point at which to read the flag.

SIGHUP is left alone.

## Consequences

- A run stopped by a script or a supervisor cleans up after itself, but only as soon as it reads
  the flag: a supervisor that follows with SIGKILL first still leaves the `.part`. To force a run
  that is slow to read it takes SIGKILL, or Ctrl-C after the SIGTERM.
- A closed terminal still leaves one too, and SIGKILL always will.
- `encrust-cli` takes one more dependency, on Unix alone. Its registry was in the lockfile
  already, under `tokio`.

Reopen if stale `.part` files keep being reported: the next step is to remove those of processes
that are gone.

## Alternatives considered

### The `termination` feature of `ctrlc`

One word in the manifest and no new crate, but it takes SIGHUP along and installs its handler
over an ignored one, so a run under `nohup` would stop when the terminal closes.

### Exit code 143 for SIGTERM

What a shell reports of a process it killed. The run was not killed, it stopped when asked, and
a script would have two codes to test for one meaning.

### The option that won, and what it costs

Two crates handle signals where one could. Each has a part the other lacks: `ctrlc` covers the
Windows console, `signal-hook` picks single signals.
