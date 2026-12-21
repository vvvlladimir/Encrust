# 0512. The browser window starts on the memory it is granted

- **Status:** Proposed
- **Date:** 2026-12-21

## Context

The browser build runs its threads on one shared memory, declared with wasm32's whole 4 GiB
as its limit (ADR 0181), which a browser reserves when the memory is made. On an iPad with an
M1 (iPadOS 27.2) the fourth load of the window in one tab is refused it with a `RangeError`,
and the window did not start. WebKit keeps the memory of the loads before: a page that only
makes such a memory reloads 14 times, the window 3. Waiting 5 s frees nothing. Smaller limits
only put it off: 4, 2, 1 and 0.5 GiB in turn, or 1 GiB from the start, both fail on the
seventh load. A new process for the tab was granted 4 GiB again in all three trials.

## Decision

- The page makes the memory itself and hands it to the module, which already imports it.
- Refused 4 GiB, it goes once through `fresh.html`. The service worker answers that page
  without the isolation headers; leaving the isolated group makes WebKit move the tab to a new
  process. The page returns to `./?fresh`, which marks that this was done.
- Refused again, or with no worker in control, it asks for 4, 2, 1 and 0.5 GiB in turn and
  starts on the first granted. With none, it says the device is short of memory and links the
  desktop application.
- `cargo xtask web` reads the pages the module starts with from the bindings and writes them
  into the page, as it does the module's size.

## Consequences

A tab reloads any number of times, and one build starts wherever 512 MiB is granted. A device
that never grants 4 GiB passes through `fresh.html` on every start. Under a smaller limit a
large plate runs out of memory sooner, and the window does not know its limit yet: it neither
runs fewer threads nor warns before a slice that will not fit. A system may still close a page
for the memory it uses. A WebKit that frees a page's memory on reload would make the detour
unnecessary.

## Alternatives considered

### Link the module with a smaller limit

One line, but it only puts the refusal off by a few reloads, and every desktop browser would
lose the memory large plates need.

### Find what keeps the old page alive and release it

The cause rather than its effect, and worth doing if it is found. It is not known yet, and it
shows only on the device, where each guess costs a build and a round of reloads.

### The option that won, and what it costs

A refused start costs one more page load, and it relies on a browser giving a tab a new
process when it leaves its isolated group, which no standard promises. Where one does not, the
smaller limits are what is left.
