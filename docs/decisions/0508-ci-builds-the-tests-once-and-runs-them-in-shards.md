# 0508. CI builds the tests once and runs them in shards

- **Status:** Accepted; its caches and the tests' build amended by 0523
- **Date:** 2026-12-18

## Context

ADR-0467 left the tests one job: a build, the run, then `xtask`. On a warm cache it took 10 to 15
minutes, 5 to 7 of them compiling, 5 to 8 running and over one more building `xtask`. A pull
request that moved two versions in `Cargo.lock` took 22: 526 crates compiled instead of 41. With
another lockfile `rust-cache` restores the last cache and then deletes everything in it over a week
old, and main's was seven days and half an hour old. Nothing renewed it, as a cache is saved only
under a new key.

The repository stood at its 10 GB of caches. The threaded web build saved 440 MB every night and
never read any of it: the key holds the compiler, and a nightly compiler is another one each night.
A pull request's caches, which only it can read, stayed a week after it was merged.

## Decision

- `build (ubuntu)` compiles the tests into one `cargo nextest archive`; three jobs, `test (1/3)` to
  `test (3/3)`, each run a slice of it. The archive is unpacked over the checkout, where it was
  built, because a test that starts a binary holds its path from the build.
- `tree (ubuntu)` runs `xtask arch`, `xtask links` and the last release's check of a project
  beside them, reading the build's cache and saving none.
- The nightly run deletes main's Linux caches on Mondays and Thursdays and so builds them again:
  none reaches the week at which `rust-cache` empties it.
- The threaded web build keeps no cache. `caches.yml` deletes a pull request's when it closes.

The rest of ADR-0467 stands; a tree has passed when these jobs all have.

## Consequences

A pull request waits for the build and the longest shard. A slow test now costs a third of itself,
but no shard is shorter than its longest test, so a test of tens of seconds is still to be fixed.

On two nights a week, until the run ends, a new pull request finds no cache on main and builds
everything. Reopen this if those runs are met in working hours, or if main's caches are evicted.

A shard more is a job more in the count `gate` looks for, in the same file.

## Alternatives considered

### Shards that each build

No archive to pass, but three full builds, and the build is half of the wait.

### Deleting a cache by its age

What counts is how old the files in it are, not the cache: one saved on a half-restored `target`
holds files a week older than itself. Fixed days bound both.

### A larger runner

Charged for even on a public repository, and the tail of the build is one crate.

### The option that won, and what it costs

Six Linux jobs where there were three, each installing the system packages, an archive of every
test binary uploaded and downloaded three times a run, and two nights of building from nothing.
