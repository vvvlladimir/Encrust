//! The browser's private file system: where a sliced file is written as it is cut, so that
//! a stack of hundreds of megabytes never sits in the module's memory. A worker writes it
//! through a synchronous handle, which only a worker is given, and the page's thread hands
//! it to the user as a download.

use std::io::{self, Read, Seek, SeekFrom, Write};

use crate::i18n::tr;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemGetFileOptions,
    FileSystemReadWriteOptions, FileSystemSyncAccessHandle, StorageManager,
};

/// A file in private storage, open for writing and reading back at any offset.
pub struct StoredFile {
    handle: FileSystemSyncAccessHandle,
    at: u64,
}

impl StoredFile {
    /// Creates `name`, emptying it if it was there. Only a worker may call this.
    pub async fn create(name: &str) -> io::Result<Self> {
        let stored = Self::of(file(name, true).await?).await?;
        stored.handle.truncate_with_f64(0.0).map_err(failed)?;
        Ok(stored)
    }

    /// Opens `name` as it was written, failing when it is not there. Only a worker may call this.
    pub async fn open(name: &str) -> io::Result<Self> {
        Self::of(file(name, false).await?).await
    }

    async fn of(file: FileSystemFileHandle) -> io::Result<Self> {
        let handle = JsFuture::from(file.create_sync_access_handle())
            .await
            .map_err(failed)?
            .unchecked_into();
        Ok(Self { handle, at: 0 })
    }
}

impl Write for StoredFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let options = FileSystemReadWriteOptions::new();
        options.set_at(self.at as f64);
        let written = self
            .handle
            .write_with_u8_array_and_options(bytes, &options)
            .map_err(failed)? as usize;
        self.at += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.handle.flush().map_err(failed)
    }
}

impl Read for StoredFile {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let options = FileSystemReadWriteOptions::new();
        options.set_at(self.at as f64);
        let read = self
            .handle
            .read_with_u8_array_and_options(into, &options)
            .map_err(failed)? as usize;
        self.at += read as u64;
        Ok(read)
    }
}

impl Seek for StoredFile {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let from_end = || {
            self.handle
                .get_size()
                .map(|size| size as u64)
                .map_err(failed)
        };
        let at = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(delta) => from_end()?.checked_add_signed(delta),
            SeekFrom::Current(delta) => self.at.checked_add_signed(delta),
        };
        self.at = at.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.at)
    }
}

/// Closing hands the file back, so the page can read it and the next run can open it.
impl Drop for StoredFile {
    fn drop(&mut self) {
        let _ = self.handle.flush();
        self.handle.close();
    }
}

/// The file `name` in private storage, as the browser reads it: a `Blob` backed by disk.
pub async fn read(name: &str) -> io::Result<web_sys::File> {
    let file = file(name, false).await?;
    Ok(JsFuture::from(file.get_file())
        .await
        .map_err(failed)?
        .unchecked_into())
}

/// Deletes `name`, which a file open on a worker refuses.
pub async fn delete(name: &str) -> io::Result<()> {
    let root = root().await?;
    JsFuture::from(root.remove_entry(name))
        .await
        .map_err(failed)?;
    Ok(())
}

async fn root() -> io::Result<FileSystemDirectoryHandle> {
    let root = JsFuture::from(storage()?.get_directory()).await;
    Ok(root.map_err(failed)?.unchecked_into())
}

async fn file(name: &str, create: bool) -> io::Result<FileSystemFileHandle> {
    let root = root().await?;
    let options = FileSystemGetFileOptions::new();
    options.set_create(create);
    Ok(
        JsFuture::from(root.get_file_handle_with_options(name, &options))
            .await
            .map_err(failed)?
            .unchecked_into(),
    )
}

fn storage() -> io::Result<StorageManager> {
    let storage = crate::web::navigator("storage").map_err(failed)?;
    if storage.is_undefined() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            tr!("web-no-storage"),
        ));
    }
    Ok(storage.unchecked_into())
}

/// A JavaScript exception as an I/O error, its message kept.
pub fn failed(error: wasm_bindgen::JsValue) -> io::Error {
    let message = error.dyn_ref::<js_sys::Error>().map_or_else(
        || format!("{error:?}"),
        |error| String::from(error.message()),
    );
    io::Error::other(message)
}
