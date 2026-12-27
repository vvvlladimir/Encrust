//! What the Windows installer registers with Explorer: a thumbnail handler, loaded into a process
//! of its own (`docs/design/file-previews.md`), and the window under *Open with*.

#[cfg(windows)]
mod associations;
#[cfg(windows)]
mod bitmap;
#[cfg(windows)]
mod entry;
#[cfg(windows)]
mod provider;
#[cfg(windows)]
mod registry;
#[cfg(windows)]
mod stream;
