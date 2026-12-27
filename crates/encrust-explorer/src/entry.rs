//! The four functions Windows and `regsvr32` call in a COM library.

use std::ffi::c_void;

use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, E_POINTER, HMODULE, S_FALSE, S_OK};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};
use windows::core::{Error, GUID, HRESULT, Interface, PCWSTR, Result};

use crate::provider::{CLASS, Factory};
use crate::registry;

/// Longest path Windows gives, UTF-16 units.
const LONGEST_PATH: usize = 32_768;

/// Hands out the factory of the one class here.
///
/// # Safety
/// COM's contract: `class` and `interface` point at ids, `out` at room for a pointer.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    class: *const GUID,
    interface: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if class.is_null() || interface.is_null() || out.is_null() {
        return E_POINTER;
    }
    // SAFETY: none is null, and the caller vouches for what they point at.
    unsafe {
        *out = std::ptr::null_mut();
        if *class != CLASS {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        IClassFactory::from(Factory).query(interface, out)
    }
}

/// Never: the process Explorer keeps thumbnail handlers in ends by itself when idle.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

/// Registers the handler for this user, as `regsvr32` asks.
#[unsafe(no_mangle)]
pub extern "system" fn DllRegisterServer() -> HRESULT {
    code(own_path().and_then(|path| registry::register(&path)))
}

/// Takes back what [`DllRegisterServer`] wrote.
#[unsafe(no_mangle)]
pub extern "system" fn DllUnregisterServer() -> HRESULT {
    code(registry::unregister())
}

fn code(result: Result<()>) -> HRESULT {
    result.map_or_else(|error| error.code(), |()| S_OK)
}

/// Where this library lies.
fn own_path() -> Result<String> {
    let mut module = HMODULE::default();
    let inside = PCWSTR((DllCanUnloadNow as *const ()).cast());
    let flags =
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    let mut path = vec![0; LONGEST_PATH];
    // SAFETY: with these flags the name is any address within the module, not a string.
    let length = unsafe {
        GetModuleHandleExW(flags, inside, &raw mut module)?;
        GetModuleFileNameW(Some(module), &mut path)
    } as usize;
    if length == 0 {
        return Err(Error::from_thread());
    }
    Ok(String::from_utf16_lossy(&path[..length]))
}
