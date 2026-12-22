//! Whether the browser lets this page reach the printers on the local network, kept up to date
//! by the browser itself.

use std::cell::Cell;

use net_sdcp::Access;
use wasm_bindgen::JsCast as _;
use wasm_bindgen::prelude::*;

thread_local! {
    static NOW: Cell<Access> = const { Cell::new(Access::Unsupported) };
}

/// What the browser last said, on the page's thread.
pub fn now() -> Access {
    NOW.get()
}

/// Hands the printers' errands the page's thread and follows the permission from here on.
pub fn init() {
    net_sdcp::run_on_page_by(crate::web::thread::run_on_page);
    wasm_bindgen_futures::spawn_local(async {
        let Some(status) = net_sdcp::permission().await else {
            return;
        };
        let record = status.clone();
        let follow = Closure::<dyn Fn()>::new(move || {
            NOW.set(net_sdcp::access_of(&record));
            crate::web::repaint();
        });
        status.set_onchange(Some(follow.as_ref().unchecked_ref()));
        // The record outlives the page's every use of it.
        follow.forget();
        NOW.set(net_sdcp::access_of(&status));
        crate::web::repaint();
    });
}
