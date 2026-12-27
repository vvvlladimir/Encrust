//! Finder's icon of a file, drawn from the picture the file carries.

use std::ptr::NonNull;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2::{define_class, runtime::NSObject};
use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::{CGColorRenderingIntent, CGContext, CGDataProvider, CGImage};
use objc2_foundation::NSError;
use objc2_quick_look_thumbnailing::{
    QLFileThumbnailRequest, QLThumbnailProvider, QLThumbnailReply,
};

use crate::picture::{self, Picture};

define_class!(
    // SAFETY: the superclass asks nothing of its subclasses, and this one has no state.
    #[unsafe(super(QLThumbnailProvider, NSObject))]
    #[name = "EncrustThumbnailProvider"]
    pub struct Provider;

    impl Provider {
        #[unsafe(method(provideThumbnailForFileRequest:completionHandler:))]
        fn provide(
            &self,
            request: &QLFileThumbnailRequest,
            handler: &DynBlock<dyn Fn(*mut QLThumbnailReply, *mut NSError)>,
        ) {
            picture::answer(reply(request), handler);
        }
    }
);

fn reply(request: &QLFileThumbnailRequest) -> Option<Retained<QLThumbnailReply>> {
    // SAFETY: plain readings of the request the system passed in.
    let (url, room, scale) = unsafe { (request.fileURL(), request.maximumSize(), request.scale()) };
    let longest_px = (room.width.max(room.height) * scale).ceil().max(1.0) as u32;
    let picture = picture::of(&url, longest_px).ok()?;
    let size = picture::fitted(picture.width_px, picture.height_px, room);
    let image = decoded(&picture)?;
    let draw = RcBlock::new(move |context: NonNull<CGContext>| {
        // SAFETY: the system lends the block a live context for the length of the call.
        let context = unsafe { context.as_ref() };
        // The context is in pixels on a dense screen, whatever the size asked in points.
        let whole = CGContext::clip_bounding_box(Some(context));
        CGContext::draw_image(Some(context), whole, Some(&image));
        Bool::YES
    });
    // SAFETY: the block only draws, and holds the image it draws for as long as it lives.
    Some(unsafe { QLThumbnailReply::replyWithContextSize_drawingBlock(size, &draw) })
}

fn decoded(picture: &Picture) -> Option<CFRetained<CGImage>> {
    let data = CFData::from_bytes(&picture.png);
    let provider = CGDataProvider::with_cf_data(Some(&data))?;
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
