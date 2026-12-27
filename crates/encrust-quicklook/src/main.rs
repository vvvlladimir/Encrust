//! What Finder shows projects and sliced files by. One binary is the executable of two app
//! extensions, thumbnails and the space bar's preview, since each may serve one alone; the
//! extension's `Info.plist` names the class. See `docs/design/file-previews.md`.

#[cfg(target_os = "macos")]
mod card;
#[cfg(target_os = "macos")]
mod picture;
#[cfg(target_os = "macos")]
mod preview;
#[cfg(target_os = "macos")]
mod thumbnail;

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use objc2::ClassType;
    use std::ffi::{c_char, c_int};

    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        fn NSExtensionMain(argc: c_int, argv: *const *const c_char) -> c_int;
    }

    // The system finds the class by its name, which exists only once it is registered.
    let _ = (thumbnail::Provider::class(), preview::Provider::class());
    let name = [c"encrust-quicklook".as_ptr(), std::ptr::null()];
    // SAFETY: the arguments are a null-terminated list that outlives the call, which reads no
    // more of them than `argc` says; it takes the process over and runs the extension.
    let status = unsafe { NSExtensionMain(1, name.as_ptr()) };
    std::process::ExitCode::from(u8::try_from(status).unwrap_or(1))
}

#[cfg(not(target_os = "macos"))]
fn main() {}
