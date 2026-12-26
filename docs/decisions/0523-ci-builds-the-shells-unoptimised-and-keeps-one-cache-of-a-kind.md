# 0523. CI builds the shells unoptimised and keeps one cache of a kind

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

After ADR-0508 a pull request waits 9 minutes in the median and 14 or more in the slowest tenth,
most of it the tests' build. On a warm cache only our own crates are compiled, and `encrust-app`,
as a library and again as its tests, is the longest of them: 161 s and 112 s of a 282 s build.

The repository stood at 11 GB of caches, over the 10 at which GitHub evicts. main held two of
each platform's, 3.8 GB, one of them under a lockfile it had moved on from, and a fork's pull
request left its own for a week after it closed, as its token may not delete them.

`fuzz.yml` listed 11 of the 20 targets there are: one added to `fuzz/` had to be added there too.

## Decision

- CI builds its tests with `--config .config/ci-build.toml`, which sets `opt-level = 0` for
  `encrust-app`, `encrust-ui`, `encrust-web`, `encrust-cli`, `encrust-mcp` and `xtask`. The cores
  and the dependencies keep the levels of ADR-0037, and so does every build outside CI.
- `caches.yml` deletes, each night before CI, every cache of main but the newest of its kind, the
  kind being the key without its two hashes. It runs on `pull_request_target` when a pull request
  closes, so a fork's caches go too; it checks nothing out.
- `fuzz.yml` takes its targets from `fuzz/fuzz_targets/`.
- A test that waits for a job sleeps a millisecond between polls. Yielding kept a core busy.

## Consequences

Measured twice each on a warm cache, against the compile time of five core crates on the same
runner: the build takes 42 % less, 3.55 against 6.14, and the tests what they took, 5.7 against 5.9.

A crate that takes on heavy work of its own while it is on the list slows its tests: that work
belongs in a core. Reopen this if the tests' share of the wait grows past the build's.

A test in CI runs the shells as no user does, at level 0; before, it was level 1, no user's either.

## Alternatives considered

### The cores at `opt-level` 2 or 3

At 3, with the window at 0, the tests ran a tenth faster and our crates took a fifth longer to
compile. At 2 neither moved past the difference between two runners.

### Only the window unoptimised

Less gained: 4.74 where the whole list gives 3.55.

### The same levels in the workspace's own profile

Faster to build at the desk too, but the window anyone starts with `cargo run` would draw its
frames unoptimised, which ADR-0037 was written against.

### Coarser or smaller bodies in the slowest tests

A cut into parts took as long on them, and five tests of `core-document` no longer found the neck.

### The option that won, and what it costs

One more file that names crates, and a build in CI that differs from the one at the desk.
