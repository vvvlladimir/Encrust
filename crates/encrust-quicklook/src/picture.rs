//! A file's picture as the two extensions hand it over.

use std::ptr::null_mut;

use block2::DynBlock;
use core_engine::{FilePictureError, file_picture};
use core_format::encode_colour;
use objc2::{Message, rc::Retained};
use objc2_core_foundation::CGSize;
use objc2_foundation::{NSError, NSURL, ns_string};

/// A picture encoded as a PNG, with its size in pixels.
pub struct Picture {
    pub png: Vec<u8>,
    pub width_px: u32,
    pub height_px: u32,
}

/// The picture of the file at `url`, its longest side at most `longest_px`.
pub fn of(url: &NSURL, longest_px: u32) -> Result<Picture, FilePictureError> {
    let path = url.to_file_path().ok_or(FilePictureError::NoPicture)?;
    let picture = file_picture(&path, longest_px)?;
    Ok(Picture {
        png: encode_colour(&picture)?,
        width_px: picture.width_px(),
        height_px: picture.height_px(),
    })
}

/// The largest size of the picture's own shape within `room`.
pub fn fitted(width_px: u32, height_px: u32, room: CGSize) -> CGSize {
    let (width, height) = (f64::from(width_px), f64::from(height_px));
    let scale = (room.width / width).min(room.height / height);
    CGSize::new(width * scale, height * scale)
}

/// Hands `reply` over, or an error where the file has no picture: the system then shows its icon.
pub fn answer<T: Message>(
    reply: Option<Retained<T>>,
    handler: &DynBlock<dyn Fn(*mut T, *mut NSError)>,
) {
    if let Some(reply) = reply {
        handler.call((Retained::as_ptr(&reply).cast_mut(), null_mut()));
        return;
    }
    // SAFETY: no user info is passed, so nothing in it can be of a wrong type.
    let error = unsafe {
        NSError::errorWithDomain_code_userInfo(ns_string!("app.encrust.previews"), 1, None)
    };
    handler.call((null_mut(), Retained::as_ptr(&error).cast_mut()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fills_the_room_on_its_longer_side() {
        let size = fitted(480, 320, CGSize::new(256.0, 256.0));
        assert!((size.width - 256.0).abs() < 1e-9);
        assert!((size.height - 256.0 * 2.0 / 3.0).abs() < 1e-9, "3:2 kept");
    }
}
