//! A `.encrust` from anywhere: the zip, its manifest and the mesh blobs it names, and its picture alone.
#![no_main]

use std::io::Cursor;
use std::path::Path;

use core_engine::{picture_of, project::read_from};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = read_from(Cursor::new(data));
    let _ = picture_of(Path::new("a.encrust"), Cursor::new(data), 256);
});
