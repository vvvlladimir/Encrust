//! The thumbnail handler: given a file as a stream, answers its picture as a bitmap.

#![expect(
    clippy::inline_always,
    reason = "the `implement` macro writes it on what it generates"
)]

use std::ffi::c_void;
use std::io::BufReader;
use std::sync::{Mutex, MutexGuard, PoisonError};

use core_engine::picture_of;
use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_FAIL, E_POINTER, E_UNEXPECTED};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl, IStream};
use windows::Win32::UI::Shell::PropertiesSystem::{
    IInitializeWithStream, IInitializeWithStream_Impl,
};
use windows::Win32::UI::Shell::{
    IThumbnailProvider, IThumbnailProvider_Impl, WTS_ALPHATYPE, WTSAT_RGB,
};
use windows::core::{BOOL, Error, GUID, IUnknown, Interface, Ref, Result};
use windows_core::implement;

use crate::bitmap;
use crate::stream::Source;

/// This handler's own id, under which the registry names the library.
pub const CLASS: GUID = GUID::from_u128(0x5f0e_2c5d_7f0b_4a53_9c1e_6b8a_41d2_e7c4);

/// The file to draw, of the one apartment that uses this handler.
struct Held(IStream);

// SAFETY: the class is registered `Apartment` and is not agile, so COM brings every call,
// the last release among them, to the thread the stream came in on.
unsafe impl Send for Held {}

#[implement(IThumbnailProvider, IInitializeWithStream, Agile = false)]
#[derive(Default)]
struct Provider {
    file: Mutex<Option<Held>>,
}

impl Provider {
    fn file(&self) -> MutexGuard<'_, Option<Held>> {
        self.file.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl IInitializeWithStream_Impl for Provider_Impl {
    fn Initialize(&self, stream: Ref<IStream>, _mode: u32) -> Result<()> {
        *self.file() = Some(Held(stream.ok()?.clone()));
        Ok(())
    }
}

impl IThumbnailProvider_Impl for Provider_Impl {
    fn GetThumbnail(
        &self,
        longest_px: u32,
        bitmap: *mut HBITMAP,
        alpha: *mut WTS_ALPHATYPE,
    ) -> Result<()> {
        if bitmap.is_null() || alpha.is_null() {
            return Err(E_POINTER.into());
        }
        let Held(file) = self.file().take().ok_or(E_UNEXPECTED)?;
        let source = Source::new(file);
        let name = source.name()?;
        let picture = picture_of(&name, BufReader::new(source), longest_px)
            .map_err(|error| Error::new(E_FAIL, error.to_string()))?;
        // SAFETY: neither is null, and the caller lends both for the length of the call.
        unsafe {
            *bitmap = bitmap::of(&picture)?;
            *alpha = WTSAT_RGB;
        }
        Ok(())
    }
}

/// Makes a [`Provider`] for each file Explorer asks about.
#[implement(IClassFactory)]
pub struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        interface: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        if interface.is_null() || out.is_null() {
            return Err(E_POINTER.into());
        }
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        // SAFETY: neither is null, and the caller vouches for what they point at.
        unsafe { IThumbnailProvider::from(Provider::default()).query(interface, out) }.ok()
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}
