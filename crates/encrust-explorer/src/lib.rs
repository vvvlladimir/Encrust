//! What Explorer shows projects and sliced files by: a thumbnail handler it loads into a
//! process of its own. See `docs/design/file-previews.md`.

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
