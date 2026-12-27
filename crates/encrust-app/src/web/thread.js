// A thread of the window: a worker that brings the module up on its shared memory, runs
// one task and ends. This file is both the page's way to start one and the worker itself,
// and the way back to the page for what only the page may do.

// Rust's own threads get 2 MiB; the stack must be a whole number of 64 KiB pages.
const STACK_BYTES = 2 << 20;
const NAME = "encrust-thread";

let started = 0;

const IN_WORKER = typeof WorkerGlobalScope !== "undefined" && self.name === NAME;

// Every thread is started by the page. A worker's own child starts only once that worker
// returns to its event loop, which one waiting for its pool's threads never does.
export function startThread(bindings, module, memory) {
  if (IN_WORKER) {
    self.postMessage({ start: { bindings, module, memory } });
    return;
  }
  const lost = async (took, apart) => (await import(bindings)).encrustThreadLost(took, apart);
  // An address of its own: WebKit takes a script it has just loaded from memory, and a worker
  // started so is outside the service worker, which offline is all that has the bindings.
  const script = new URL(`?${started++}`, import.meta.url);
  const worker = new Worker(script, { type: "module", name: NAME });
  worker.onmessage = ({ data }) => {
    if (data.start) {
      startThread(data.start.bindings, data.start.module, data.start.memory);
    } else if (data.made) {
      const { name, blob, slot } = data.made;
      import(bindings).then((page) => page.encrustFileMade(name, blob, slot));
    } else if (data.call) {
      import(bindings).then((page) => page.encrustRunOnPage());
    } else if (data.lost) {
      lost(data.lost.took, data.lost.apart);
    }
  };
  // A worker whose script never came up. Left to itself the error goes on to the page, which would
  // take it for a trap of its own.
  worker.onerror = (event) => {
    event.preventDefault();
    lost(false);
  };
  worker.postMessage({ bindings, module, memory });
}

// Only the page can hand a file to the user. Answers whether this was a worker, which has now
// passed it on.
export function passToPage(name, blob, slot) {
  if (IN_WORKER) self.postMessage({ made: { name, blob, slot } });
  return IN_WORKER;
}

// A worker's errand to a printer goes through the page: see carrier/browser.rs in net-sdcp.
export function callPage() {
  self.postMessage({ call: true });
}

// Kept on the worker itself: the module imports this file by an address without the `?`, which is
// another copy of it than the one the worker runs.
export function tookTask(apart) {
  self.encrustTask = { took: true, apart };
}

// Files left by a page closed before it deleted them; a day old, so none of another tab's.
export async function sweepStored(prefix) {
  const root = await navigator.storage.getDirectory();
  for await (const [name, entry] of root.entries()) {
    if (!name.startsWith(prefix) || entry.kind !== "file") continue;
    const { lastModified } = await entry.getFile();
    if (Date.now() - lastModified > 86_400_000) await root.removeEntry(name);
  }
}

// Deletes all but the `count` files last written among those whose name begins with `prefix`.
export async function keepNewest(prefix, count) {
  const root = await navigator.storage.getDirectory();
  const found = [];
  for await (const [name, entry] of root.entries()) {
    if (!name.startsWith(prefix) || entry.kind !== "file") continue;
    found.push({ name, at: (await entry.getFile()).lastModified });
  }
  found.sort((a, b) => b.at - a.at);
  for (const { name } of found.slice(count)) await root.removeEntry(name);
}

// Settles once the browser has long taken what it needs of the file.
export async function downloadFile(name, blob) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = name;
  link.click();
  await new Promise((done) => setTimeout(done, 60_000));
  URL.revokeObjectURL(link.href);
}

// A tablet with a mouse beside it still says so.
export function worksByFingers() {
  return matchMedia("(pointer: coarse)").matches;
}

// A desk shares files too, but there a download lands where the user looks for it.
export function shareable(name, blob) {
  if (!worksByFingers() || !navigator.canShare) return undefined;
  const file = new File([blob], name, { type: blob.type || "application/octet-stream" });
  return navigator.canShare({ files: [file] }) ? file : undefined;
}

export async function shareFiles(files) {
  try {
    await navigator.share({ files });
    return true;
  } catch (error) {
    if (error.name === "AbortError") return false;
    console.warn("Encrust could not share, downloading:", error);
    throw error;
  }
}

// Once a worker, not once a copy of this file on it: see `tookTask`.
if (IN_WORKER && !self.encrustListens) {
  self.encrustListens = true;
  // A panic or a trap, such as memory running out: it drops nothing, so the window would wait on
  // this thread for good.
  const died = (error) => {
    const lost = self.encrustTask ?? { took: false };
    console.error("encrust thread:", error, lost);
    self.postMessage({ lost });
    close();
  };
  // Rust polls the task from a microtask, and once it has waited from a promise's callback: no
  // `catch` below sees a trap in either.
  addEventListener("error", (event) => {
    event.preventDefault();
    died(event.error ?? event.message);
  });
  addEventListener("unhandledrejection", (event) => {
    event.preventDefault();
    died(event.reason);
  });
  self.onmessage = async ({ data }) => {
    try {
      const bindings = await import(data.bindings);
      const exports = bindings.initSync({
        module: data.module,
        memory: data.memory,
        thread_stack_size: STACK_BYTES,
      });
      await bindings.encrustRunThread();
      // Hands the stack and thread-locals back to the shared allocator.
      exports.__wbindgen_thread_destroy();
      close();
    } catch (error) {
      died(error);
    }
  };
}
