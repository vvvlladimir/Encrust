# 0467. CI checks a tree once, on three Linux jobs that keep their caches

- **Status:** Proposed; its one test job, `xtask` on it and the nightly caches amended by 0508
- **Date:** 2026-11-28

## Context

ADR-0273 cut duplicate runs: a push to main whose tree a pull request already passed is skipped,
and the night runs only when main moved. It also let only main save a cache. Together these left
main with no Linux run for eleven days; its cache, unread for seven, was evicted, and a pull
request cannot save one. Every pull request run then built from nothing: 17 minutes, of which
7 m 21 s compiled the tests, 3 m 14 s ran clippy and 2 m 8 s built xtask for `arch`, all in one
job, one step after another. `cargo test` then ran 94 test binaries one at a time, about 3 min.

## Decision

- Linux runs on a pull request and on a push to main, but a push is skipped when an earlier run
  passed the same git tree, by its three Linux jobs succeeding, not by the run's conclusion.
- Linux is three jobs side by side, each with its own cache: `lint (ubuntu)` (format, clippy,
  workspace-hack, rustdoc), `test (ubuntu)` (tests, then `xtask arch` and `xtask links` on the
  tests' build) and `browser (wasm32)`.
- A pull request saves its caches as main does; its next push restores them. The licence check in
  `audit.yml` and dependabot's sync read `test (ubuntu)`'s.
- The nightly run goes when main moved since the last nightly run that passed, or when main holds
  no `linux-test` cache. macOS, Windows, ARM64, the threaded web build and the floor run only then
  and through `workflow_dispatch`, and save only on main.
- Tests run under `cargo-nextest`, profile `ci` in `.config/nextest.toml`: every failure is
  reported, not only the first. Locally `cargo test -p <crate>` stays the rule.
- A change only to `docs/`, Markdown, `.claude/` or the issue templates runs none of it.
- A tool is downloaded prebuilt by `taiki-e/install-action`, never compiled by `cargo install`.

## Consequences

A pull request waits for its longest job, the tests, instead of the sum; its second push restores
its own first push's build. A merge of an up-to-date pull request still costs a gate job. A
macOS-, Windows- or browser-only break is still found the next morning: dispatch CI on a release
pull request first when the day's merges touched platform code.

Three caches stand where one stood, and each open pull request adds its own. GitHub evicts the
least recently read first, and every pull request reads main's, so a stale pull request's go
first. Reopen this if main's caches are seen evicted while pull requests are open.

nextest runs each test in its own process: a test leaning on state another test left in the
process fails here and not under `cargo test`. `net-sdcp`'s tests, which hold UDP port 3000 as
SDCP fixes it, run one at a time in a test group. It runs no doctests; no crate has them on.

## Alternatives considered

### Keep ADR-0273's main-only saving and warm main by a weekly build

Keeps storage to main's, but every push of a pull request still compiles every dependency from
main's cache onwards, and a lockfile change in the pull request compiles them all.

### One job, with the steps reordered

Moving `arch` after the tests saves its two minutes, kept above, but clippy, rustdoc and the
browser build still wait for one another: minutes on a public repository's runners cost nothing.

### `sccache` on the Actions cache instead of `rust-cache`

Caches per compiled crate across branches, but one request per crate against the cache service's
rate limit, and a second caching system beside the one the other workflows use.

### What the chosen setup costs

Up to three times the cache storage, a pull request's caches crowding the 10 GB, and three
runners per run instead of one. Each job installs its own system packages and toolchain, about
20 s apiece.
