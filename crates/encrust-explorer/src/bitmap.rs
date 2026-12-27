//! A picture as the bitmap Explorer takes over.

use std::ffi::c_void;
use std::ptr::null_mut;

use core_thumbnail::Thumbnail;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, HBITMAP,
};
use windows::core::Result;

/// `picture` as a 32-bit bitmap, which whoever asked for it deletes.
pub fn of(picture: &Thumbnail) -> Result<HBITMAP> {
    let side = |px: u32| i32::try_from(px).map_err(|_| E_INVALIDARG);
    let header = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side(picture.width_px())?,
            // Negative: the rows run from the top, as the picture's do.
            biHeight: -side(picture.height_px())?,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = null_mut();
    // SAFETY: the header and the pointer the section's memory is put in outlive the call.
    let bitmap = unsafe {
        CreateDIBSection(
            None,
            &raw const header,
            DIB_RGB_COLORS,
            &raw mut bits,
            None,
            0,
        )?
    };
    let count = picture.pixels().len();
    // SAFETY: the section holds width × height pixels of four bytes, aligned to four.
    let pixels = unsafe { std::slice::from_raw_parts_mut(bits.cast::<[u8; 4]>(), count) };
    for (to, &[r, g, b]) in pixels.iter_mut().zip(picture.pixels()) {
        *to = [b, g, r, u8::MAX];
    }
    Ok(bitmap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::{BITMAP, DeleteObject, GetObjectW};

    #[test]
    fn a_picture_keeps_its_size_and_its_first_row_first() {
        let picture = Thumbnail::from_pixels(1, 2, vec![[1, 2, 3], [4, 5, 6]])
            .expect("two pixels for a size of 1 × 2");
        let handle = of(&picture).expect("two pixels fit in memory");
        let mut facts = BITMAP::default();
        // SAFETY: the bitmap is live until it is deleted below, and `facts` is its size.
        let bytes = unsafe {
            GetObjectW(
                handle.into(),
                i32::try_from(size_of::<BITMAP>()).expect("tens of bytes"),
                Some((&raw mut facts).cast()),
            );
            std::slice::from_raw_parts(facts.bmBits.cast::<u8>(), 8).to_vec()
        };
        assert_eq!((facts.bmWidth, facts.bmHeight), (1, 2));
        assert_eq!(bytes, [3, 2, 1, 255, 6, 5, 4, 255]);
        // SAFETY: nothing holds the bitmap any more.
        assert!(unsafe { DeleteObject(handle.into()) }.as_bool());
    }
}
