//! How much of the memory the page was granted is still free. Wasm never hands memory back, so
//! its size says only what was once used: what is in use is counted here (ADR 0516).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

/// Bytes in use on the heap.
static USED: AtomicU64 = AtomicU64::new(0);

/// Bytes the heap may grow to.
static LIMIT: AtomicU64 = AtomicU64::new(0);

/// One part in this many of the heap is lost to the gaps between what stands in it.
const GAPS_PART: u64 = 8;

/// Tells what the heap may grow to, before the window opens.
pub fn init(heap_bytes: u64) {
    LIMIT.store(heap_bytes, Ordering::Relaxed);
}

/// Bytes a job may still take.
pub fn free_bytes() -> u64 {
    let limit = LIMIT.load(Ordering::Relaxed);
    (limit - limit / GAPS_PART).saturating_sub(USED.load(Ordering::Relaxed))
}

struct Counted;

#[global_allocator]
static HEAP: Counted = Counted;

// SAFETY: every call goes on to the system's allocator as it came.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        took(unsafe { System.alloc(layout) }, layout.size())
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        took(unsafe { System.alloc_zeroed(layout) }, layout.size())
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        USED.fetch_sub(layout.size() as u64, Ordering::Relaxed);
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let moved = took(unsafe { System.realloc(at, layout, new_size) }, new_size);
        if !moved.is_null() {
            USED.fetch_sub(layout.size() as u64, Ordering::Relaxed);
        }
        moved
    }
}

/// Counts `size` bytes where the allocator gave them.
fn took(at: *mut u8, size: usize) -> *mut u8 {
    if !at.is_null() {
        USED.fetch_add(size as u64, Ordering::Relaxed);
    }
    at
}
