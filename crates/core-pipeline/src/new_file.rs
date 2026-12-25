use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use core_format::{BufferedSink, WRITE_BUFFER_BYTES};

/// A file written aside, in the folder of the one it is for, which it replaces only when
/// [`NewFile::keep`] is called. Dropped before that, it is removed and the old file stands.
pub struct NewFile {
    // Before `part`: Windows removes no file that is still open.
    sink: BufferedSink<File>,
    /// None where `target` is a pipe or a device, which is written itself.
    part: Option<Part>,
    target: PathBuf,
}

impl NewFile {
    /// An empty file for `path`, refused where `path` could not be written itself.
    pub fn beside(path: &Path) -> io::Result<Self> {
        // Renamed over a link, the file would take the link's place and not its target's.
        let target = written_through(path);
        let replaced = match OpenOptions::new().write(true).open(&target) {
            Ok(file) => {
                let found = file.metadata()?;
                // Closed and opened again, a pipe would end for the one who reads it.
                if !found.is_file() {
                    return Ok(Self::of(file, None, target));
                }
                Some(found.permissions())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let part = Part(target.with_file_name(part_name()));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&part.0)?;
        if let Some(permissions) = replaced {
            file.set_permissions(permissions)?;
        }
        Ok(Self::of(file, Some(part), target))
    }

    fn of(file: File, part: Option<Part>, target: PathBuf) -> Self {
        Self {
            sink: BufferedSink::with_capacity(WRITE_BUFFER_BYTES, file),
            part,
            target,
        }
    }

    /// Where the bytes go; readable too, since a format may hash what it wrote (ADR 0375).
    pub fn sink(&mut self) -> &mut BufferedSink<File> {
        &mut self.sink
    }

    /// Puts the file, whole and on disk, in the place of the one it is for.
    pub fn keep(self) -> io::Result<()> {
        let Self { sink, part, target } = self;
        let file = sink.into_inner().map_err(io::IntoInnerError::into_error)?;
        let Some(part) = part else {
            return Ok(());
        };
        file.sync_all()?;
        drop(file);
        std::fs::rename(&part.0, target)
    }
}

/// The file writing to `path` makes or writes over: past a link, one to nothing yet included.
pub fn written_through(path: &Path) -> PathBuf {
    if let Ok(found) = path.canonicalize() {
        return found;
    }
    let Ok(linked) = path.read_link() else {
        return path.to_owned();
    };
    let named = path
        .parent()
        .map_or(linked.clone(), |dir| dir.join(&linked));
    // A second link to nothing, or a loop of them, is left for the open to refuse.
    named.canonicalize().unwrap_or(named)
}

/// Puts what `fill` writes in the place of the file at `path`, whole or not at all.
pub fn replace_file(
    path: &Path,
    fill: impl FnOnce(&mut BufferedSink<File>) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = NewFile::beside(path)?;
    fill(file.sink())?;
    file.keep()
}

/// Puts `bytes` in the place of the file at `path`, whole or not at all.
pub fn replace_with(path: &Path, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    replace_file(path, |sink| sink.write_all(bytes.as_ref()))
}

/// The path of a file not kept yet, removed when dropped; once renamed there is none.
struct Part(PathBuf);

impl Drop for Part {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A name no other file being written has, in this process or another.
fn part_name() -> String {
    static WRITTEN: AtomicU32 = AtomicU32::new(0);
    let number = WRITTEN.fetch_add(1, Ordering::Relaxed);
    format!("encrust-{}-{number}.part", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the test's own holding `old.goo`, which reads `old`.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("encrust-new-file-{name}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the temporary directory is writable");
        std::fs::write(folder.join("old.goo"), "old").expect("the folder is writable");
        folder
    }

    fn files_in(folder: &Path) -> usize {
        std::fs::read_dir(folder)
            .expect("the folder is there")
            .count()
    }

    fn written(path: &Path) -> NewFile {
        let mut file = NewFile::beside(path).expect("the folder is writable");
        file.sink().write_all(b"new").expect("the disk has room");
        file
    }

    #[test]
    fn the_old_file_stands_until_the_new_one_is_kept() {
        let folder = folder("kept");
        let path = folder.join("old.goo");
        let file = written(&path);
        assert_eq!(std::fs::read(&path).expect("it stands"), b"old");
        file.keep().expect("the folder is writable");
        assert_eq!(std::fs::read(&path).expect("it was replaced"), b"new");
        assert_eq!(files_in(&folder), 1, "nothing is left beside it");
    }

    #[test]
    fn a_file_not_kept_leaves_the_old_one_and_nothing_beside_it() {
        let folder = folder("dropped");
        let path = folder.join("old.goo");
        drop(written(&path));
        assert_eq!(std::fs::read(&path).expect("it stands"), b"old");
        assert_eq!(files_in(&folder), 1, "nothing is left beside it");
    }

    #[test]
    fn a_read_only_file_is_refused_as_it_was_when_written_over() {
        let folder = folder("read-only");
        let path = folder.join("old.goo");
        let mut permissions = std::fs::metadata(&path).expect("it is there").permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&path, permissions).expect("the file is ours");
        let error = NewFile::beside(&path).err().expect("it may not be written");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn a_folder_of_that_name_is_refused_before_anything_is_written() {
        let folder = folder("directory");
        assert!(NewFile::beside(&folder).is_err());
    }

    #[test]
    fn a_fill_that_fails_leaves_the_old_file_and_nothing_beside_it() {
        let folder = folder("half-filled");
        let path = folder.join("old.goo");
        let filled = replace_file(&path, |sink| {
            sink.write_all(b"ne")?;
            Err(io::Error::other("the disk is full"))
        });
        assert!(filled.is_err());
        assert_eq!(std::fs::read(&path).expect("it stands"), b"old");
        assert_eq!(files_in(&folder), 1, "nothing is left beside it");
    }

    #[test]
    fn a_hard_link_of_the_file_replaced_keeps_what_it_held() {
        let folder = folder("hard-link");
        let (path, other) = (folder.join("old.goo"), folder.join("other.goo"));
        std::fs::hard_link(&path, &other).expect("one volume");
        replace_with(&path, "new").expect("the folder is writable");
        assert_eq!(std::fs::read(&other).expect("it stands"), b"old");
        assert_eq!(std::fs::read(&path).expect("it was replaced"), b"new");
    }

    #[cfg(unix)]
    #[test]
    fn a_device_is_written_itself() {
        replace_with(Path::new("/dev/null"), "new").expect("it takes anything");
        assert!(!Path::new("/dev/null").is_file(), "it is still a device");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_nothing_yet_is_written_through() {
        let folder = folder("dangling");
        let link = folder.join("link.goo");
        std::os::unix::fs::symlink("new.goo", &link).expect("unix has links");
        written(&link).keep().expect("the folder is writable");
        assert!(link.is_symlink(), "the link was not replaced");
        let made = std::fs::read(folder.join("new.goo")).expect("its target was made");
        assert_eq!(made, b"new");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_still_points_at_the_file_it_did() {
        let folder = folder("link");
        let link = folder.join("link.goo");
        std::os::unix::fs::symlink(folder.join("old.goo"), &link).expect("unix has links");
        written(&link).keep().expect("the folder is writable");
        assert!(link.is_symlink(), "the link was not replaced");
        assert_eq!(
            std::fs::read(folder.join("old.goo")).expect("it stands"),
            b"new"
        );
    }
}
