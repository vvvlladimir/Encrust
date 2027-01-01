//! The card a file's picture stands on as its icon, in the window's own colours, and
//! the logo in the corner of a project's icon and preview.

use core_engine::Cutout;
use objc2_core_foundation::{CFData, CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapInfo, CGColor, CGColorRenderingIntent, CGColorSpace, CGContext, CGDataProvider,
    CGImage, CGImageAlphaInfo, CGInterpolationQuality, kCGColorSpaceSRGB,
};

use crate::picture::fitted;

/// The card is drawn on a square of this side, whatever the icon's own size.
const SIDE: f64 = 512.0;
/// Empty space around the picture, less where every pixel counts.
const MARGIN: f64 = 44.0;
const SMALL_MARGIN: f64 = 24.0;
/// Icons below these sides, pixels, are small and tiny.
const SMALL_PX: f64 = 96.0;
const TINY_PX: f64 = 48.0;
/// The logo in the corner takes a larger share of a smaller icon, to stay readable.
const LOGO: CGRect = square_at(358.0, 22.0, 132.0);
const SMALL_LOGO: CGRect = square_at(306.0, 14.0, 192.0);
const TINY_LOGO: CGRect = square_at(236.0, 8.0, 268.0);
const LONE_LOGO: CGRect = square_at(116.0, 116.0, 280.0);

/// The logo of a preview and the space beside it, as shares of the preview's shorter side.
const PREVIEW_LOGO: f64 = 0.16;
const PREVIEW_MARGIN: f64 = 0.04;

/// The logo's own background, red, green and blue; `mark.svg` rims the logo with the same.
const GROUND: [f64; 3] = [21.0 / 255.0, 22.0 / 255.0, 24.0 / 255.0];

/// What to draw of one file.
pub struct Card {
    /// `None` for a project saved without a picture: the logo stands in for it.
    pub picture: Option<CFRetained<CGImage>>,
    pub is_project: bool,
}

/// Draws `card` over the whole of `context`, a square. Its corners stay filled: Finder rounds
/// and frames a thumbnail itself, and shows white through clear corners.
pub fn draw(context: &CGContext, card: &Card) {
    let c = Some(context);
    // The context is in pixels on a dense screen, whatever the size asked in points.
    let whole = CGContext::clip_bounding_box(c);
    let side_px = whole.size.width;
    CGContext::translate_ctm(c, whole.origin.x, whole.origin.y);
    CGContext::scale_ctm(c, side_px / SIDE, side_px / SIDE);
    CGContext::set_interpolation_quality(c, CGInterpolationQuality::High);
    let margin = if side_px < SMALL_PX {
        SMALL_MARGIN
    } else {
        MARGIN
    };
    fill(context);
    if let Some(picture) = &card.picture {
        place(
            context,
            picture,
            square_at(margin, margin, SIDE - 2.0 * margin),
        );
    }
    if card.is_project
        && let Some(logo) = logo()
    {
        let room = match card.picture {
            None => LONE_LOGO,
            Some(_) if side_px < TINY_PX => TINY_LOGO,
            Some(_) if side_px < SMALL_PX => SMALL_LOGO,
            Some(_) => LOGO,
        };
        place(context, &logo, room);
    }
}

/// Draws a project's `picture` over the whole of `context`, the logo in its lower right corner.
pub fn draw_preview(context: &CGContext, picture: &CGImage) {
    let whole = CGContext::clip_bounding_box(Some(context));
    CGContext::set_interpolation_quality(Some(context), CGInterpolationQuality::High);
    place(context, picture, whole);
    let Some(logo) = logo() else { return };
    let shorter = whole.size.width.min(whole.size.height);
    let (side, margin) = (shorter * PREVIEW_LOGO, shorter * PREVIEW_MARGIN);
    let left = whole.origin.x + whole.size.width - margin - side;
    place(
        context,
        &logo,
        square_at(left, whole.origin.y + margin, side),
    );
}

/// A cutout as an image to draw.
pub fn image(cutout: &Cutout) -> Option<CFRetained<CGImage>> {
    let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(&cutout.rgba)))?;
    let (width, height) = (cutout.width_px as usize, cutout.height_px as usize);
    // SAFETY: a null `decode` leaves the values as they are, and the provider holds four bytes
    // for each pixel of the size given.
    unsafe {
        CGImage::new(
            width,
            height,
            8,
            32,
            width * 4,
            srgb().as_deref(),
            CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0),
            Some(&provider),
            std::ptr::null(),
            true,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}

fn logo() -> Option<CFRetained<CGImage>> {
    decoded(include_bytes!("../../../assets/macos/previews/mark.png"))
}

/// A PNG as an image to draw.
pub fn decoded(png: &[u8]) -> Option<CFRetained<CGImage>> {
    let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(png)))?;
    // SAFETY: a null `decode` array leaves the pixel values as they are.
    unsafe {
        CGImage::with_png_data_provider(
            Some(&provider),
            std::ptr::null(),
            true,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}

/// Draws `image` in the middle of `room`, as large as its shape allows.
fn place(context: &CGContext, image: &CGImage, room: CGRect) {
    let (width, height) = (CGImage::width(Some(image)), CGImage::height(Some(image)));
    let size = fitted(width as u32, height as u32, room.size);
    let origin = CGPoint::new(
        room.origin.x + (room.size.width - size.width) / 2.0,
        room.origin.y + (room.size.height - size.height) / 2.0,
    );
    CGContext::draw_image(Some(context), CGRect::new(origin, size), Some(image));
}

fn fill(context: &CGContext) {
    let [red, green, blue] = GROUND;
    let ground = CGColor::new_srgb(red, green, blue, 1.0);
    CGContext::set_fill_color_with_color(Some(context), Some(&ground));
    CGContext::fill_rect(Some(context), square_at(0.0, 0.0, SIDE));
}

fn srgb() -> Option<CFRetained<CGColorSpace>> {
    // SAFETY: a constant string of the framework, there for the life of the process.
    CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))
}

const fn square_at(x: f64, y: f64, side: f64) -> CGRect {
    CGRect {
        origin: CGPoint { x, y },
        size: CGSize {
            width: side,
            height: side,
        },
    }
}
