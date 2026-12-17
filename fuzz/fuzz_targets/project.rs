//! A `.encrust` from anywhere: the zip, its manifest and the mesh blobs it names.
#![no_main]

use std::io::Cursor;

use core_engine::project::read_from;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = read_from(Cursor::new(data));
});
