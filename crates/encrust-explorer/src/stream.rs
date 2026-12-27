//! Explorer's stream of a file as the readers take one.

use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;

use windows::Win32::System::Com::{
    CoTaskMemFree, IStream, STATFLAG_DEFAULT, STATSTG, STREAM_SEEK_CUR, STREAM_SEEK_END,
    STREAM_SEEK_SET,
};
use windows::core::Result;

pub struct Source(IStream);

impl Source {
    pub fn new(stream: IStream) -> Self {
        Self(stream)
    }

    /// The file's name, which alone tells its container.
    pub fn name(&self) -> Result<PathBuf> {
        let mut facts = STATSTG::default();
        // SAFETY: the name is a string of the stream's making, freed once here after its copy.
        unsafe {
            self.0.Stat(&raw mut facts, STATFLAG_DEFAULT)?;
            if facts.pwcsName.is_null() {
                return Ok(PathBuf::new());
            }
            let name = facts.pwcsName.to_hstring();
            CoTaskMemFree(Some(facts.pwcsName.0.cast()));
            Ok(name.to_os_string().into())
        }
    }
}

impl Read for Source {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let room = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        let mut read = 0;
        // SAFETY: the stream writes at most `room` bytes, which the buffer holds.
        let result =
            unsafe { (self.0).Read(buffer.as_mut_ptr().cast(), room, Some(&raw mut read)) };
        result.ok()?;
        Ok(read as usize)
    }
}

impl Seek for Source {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let (offset, origin) = match to {
            SeekFrom::Start(at) => (
                i64::try_from(at).map_err(|_| io::ErrorKind::InvalidInput)?,
                STREAM_SEEK_SET,
            ),
            SeekFrom::Current(by) => (by, STREAM_SEEK_CUR),
            SeekFrom::End(by) => (by, STREAM_SEEK_END),
        };
        let mut at = 0;
        // SAFETY: `at` outlives the call that writes it.
        unsafe { self.0.Seek(offset, origin, Some(&raw mut at)) }?;
        Ok(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::Shell::SHCreateMemStream;

    #[test]
    fn a_stream_reads_and_seeks_as_a_file_does() {
        // SAFETY: the bytes are copied into the stream.
        let stream = unsafe { SHCreateMemStream(Some(b"resin")) }.expect("five bytes fit");
        let mut source = Source::new(stream);
        let mut text = String::new();
        source.read_to_string(&mut text).expect("memory reads");
        assert_eq!(text, "resin");
        assert_eq!(source.seek(SeekFrom::End(-2)).expect("within the file"), 3);
        text.clear();
        source.read_to_string(&mut text).expect("memory reads");
        assert_eq!(text, "in");
    }
}
