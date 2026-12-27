//! Threads in a browser: each is a worker of its own, running this module on its shared
//! memory, and the page's thread hands it a task over a channel. See
//! `docs/design/web-build.md`.

use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, Once, OnceLock, PoisonError};

use crate::job::Apart;
use net_sdcp::PageTask;
use wasm_bindgen::prelude::*;

type Work = Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = ()>>> + Send>;

/// What a worker is started for, and the name of its thread where no other job waits on it.
struct Task {
    work: Work,
    apart: Option<Apart>,
}

/// Tasks waiting for the worker started to run them. Each worker takes one, whichever it
/// finds: they are all alike until one is taken.
struct Queue {
    sender: Sender<Task>,
    receiver: Mutex<Receiver<Task>>,
}

static QUEUE: OnceLock<Queue> = OnceLock::new();

/// Tasks left in the queue by workers lost before they took one. Unless a worker more is started
/// for each, every later worker runs the task before its own and the last job never starts.
static LEFT: AtomicU32 = AtomicU32::new(0);

/// Where this module's JavaScript bindings are, which every worker imports to start.
static BINDINGS: OnceLock<String> = OnceLock::new();

#[wasm_bindgen(module = "/src/web/thread.js")]
extern "C" {
    #[wasm_bindgen(js_name = startThread)]
    fn start_thread(bindings: &str, module: JsValue, memory: JsValue);
    /// From a worker, has the page call [`run_left_for_page`].
    #[wasm_bindgen(js_name = callPage)]
    fn call_page();
    /// On a worker, notes that its task is taken and whose it is, for when it dies on it.
    #[wasm_bindgen(js_name = tookTask)]
    fn took_task(apart: Option<u32>);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(message: &str);
}

thread_local! {
    static ON_WORKER: Cell<bool> = const { Cell::new(false) };
}

/// Readies threads, on the page's thread and before anything is spawned: `bindings` is the
/// URL of the module's own script.
///
/// The page's thread joins a pool of its own, of one thread, so that a parallel loop it
/// runs runs there, in order, instead of waiting for workers — which it may never do.
pub fn init(bindings: String) {
    let _ = BINDINGS.set(bindings);
    let (sender, receiver) = mpsc::channel();
    let _ = QUEUE.set(Queue {
        sender,
        receiver: Mutex::new(receiver),
    });
    let (sender, receiver) = mpsc::channel();
    let _ = FOR_PAGE.set(PageQueue {
        sender,
        receiver: Mutex::new(receiver),
    });
    if let Ok(pool) = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .use_current_thread()
        .build()
    {
        // The page's thread stays a member for as long as the page is open.
        std::mem::forget(pool);
    }
}

/// Leaves a worker's panic to end its worker alone. The hook eframe sets, which has to be in
/// place by now, stops the window for good on a panic of any thread.
pub fn keep_worker_panics_from_the_window() {
    let window = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        // Whatever the heap refused before, it is not what ended this thread.
        crate::web::memory::take_refusal();
        if ON_WORKER.get() {
            log_error(&panic.to_string());
        } else {
            window(panic);
        }
    }));
}

/// What the page calls when a worker ended on a panic or a trap, or never came up; `took` says
/// whether it had taken its task, `apart` what `took_task` was told.
#[wasm_bindgen(js_name = encrustThreadLost)]
pub fn thread_lost(took: bool, apart: Option<u32>) {
    if !took {
        LEFT.fetch_add(1, Ordering::Relaxed);
    }
    crate::job::thread_lost(took, apart, crate::web::memory::take_refusal());
    crate::web::repaint();
}

/// Runs `work` on a thread of its own, named `apart` where no other job waits on it.
pub fn spawn(apart: Option<Apart>, work: impl FnOnce() + Send + 'static) {
    spawn_async(apart, move || async move { work() });
}

/// Runs `work` as [`spawn`] does, where it may also wait on the browser: what a
/// browser gives a worker, such as a file in its private storage, it gives by a promise.
pub fn spawn_async<F, Fut>(apart: Option<Apart>, work: F)
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + 'static,
{
    // Building the pool waits for its threads, whose loss a job apart is never told of.
    let shares_pool = apart.is_none();
    let work: Work = Box::new(move || {
        if shares_pool {
            global_pool();
        }
        Box::pin(work())
    });
    start(Task { work, apart });
}

/// Tasks only the page's thread can do, in the order they were asked for. Only the page takes
/// from it, so its lock is never waited on.
static FOR_PAGE: OnceLock<PageQueue> = OnceLock::new();

struct PageQueue {
    sender: Sender<PageTask>,
    receiver: Mutex<Receiver<PageTask>>,
}

/// Runs `task` on the page's thread, from any thread: at once on the page's own.
pub fn run_on_page(task: PageTask) {
    if !ON_WORKER.get() {
        return task();
    }
    if let Some(queue) = FOR_PAGE.get()
        && queue.sender.send(task).is_ok()
    {
        call_page();
    }
}

/// What the page calls when a worker has left it something to do.
#[wasm_bindgen(js_name = encrustRunOnPage)]
pub fn run_left_for_page() {
    let next = || {
        let queue = FOR_PAGE.get()?;
        let tasks = queue.receiver.lock();
        tasks
            .unwrap_or_else(PoisonError::into_inner)
            .try_recv()
            .ok()
    };
    while let Some(task) = next() {
        task();
    }
}

/// The cores the machine has, as the browser reports them.
pub fn cores() -> usize {
    crate::web::navigator("hardwareConcurrency")
        .ok()
        .and_then(|cores| cores.as_f64())
        .map_or(1, |cores| (cores as usize).max(1))
}

/// Builds rayon's global pool on the first worker that shares it. Building it waits for its
/// threads to start, which only a worker may do; until it is built, a parallel loop on a
/// worker would make one of its own on the spot, on that worker alone.
fn global_pool() {
    static BUILT: Once = Once::new();
    BUILT.call_once(|| {
        let _ = rayon::ThreadPoolBuilder::new()
            .num_threads(crate::job::worker_threads())
            .spawn_handler(|thread| {
                let work: Work = Box::new(move || {
                    thread.run();
                    Box::pin(async {})
                });
                start(Task { work, apart: None });
                Ok(())
            })
            .build_global();
    });
}

fn start(task: Task) {
    let (Some(queue), Some(bindings)) = (QUEUE.get(), BINDINGS.get()) else {
        return;
    };
    if queue.sender.send(task).is_ok() {
        for _ in 0..=LEFT.swap(0, Ordering::Relaxed) {
            start_thread(bindings, wasm_bindgen::module(), wasm_bindgen::memory());
        }
    }
}

/// What a new worker calls once the module is up on it: takes a task and runs it.
#[wasm_bindgen(js_name = encrustRunThread)]
pub async fn run_thread() {
    ON_WORKER.set(true);
    let Some(queue) = QUEUE.get() else {
        return;
    };
    let task = queue
        .receiver
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .recv();
    if let Ok(task) = task
        && !task.apart.is_some_and(Apart::is_given_up)
    {
        took_task(task.apart.map(Apart::id));
        (task.work)().await;
    }
}
