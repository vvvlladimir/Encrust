//! The space bar's preview of a file: the picture it carries, a project's with the logo.

use std::ptr::NonNull;

use block2::{DynBlock, RcBlock};
use core_engine::is_project;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol};
use objc2::{AnyThread, define_class};
use objc2_core_foundation::CGSize;
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSData, NSError};
use objc2_quick_look_ui::{
    QLFilePreviewRequest, QLPreviewProvider, QLPreviewReply, QLPreviewingController,
};
use objc2_uniform_type_identifiers::UTTypePNG;

use crate::card;
use crate::picture::{self, Picture};

/// Longest side of a preview, pixels: more than any picture a file is known to carry.
const LONGEST_PX: u32 = 2048;
/// Longest side a project's preview has at least, points, so that the logo on it stays sharp.
const PROJECT_SIDE: f64 = 960.0;

define_class!(
    // SAFETY: the superclass asks nothing of its subclasses, and this one has no state.
    #[unsafe(super(QLPreviewProvider, NSObject))]
    #[name = "EncrustPreviewProvider"]
    pub struct Provider;

    unsafe impl NSObjectProtocol for Provider {}

    unsafe impl QLPreviewingController for Provider {
        #[unsafe(method(providePreviewForFileRequest:completionHandler:))]
        fn provide(
            &self,
            request: &QLFilePreviewRequest,
            handler: &DynBlock<dyn Fn(*mut QLPreviewReply, *mut NSError)>,
        ) {
            picture::answer(reply(request), handler);
        }
    }
);

fn reply(request: &QLFilePreviewRequest) -> Option<Retained<QLPreviewReply>> {
    // SAFETY: a plain reading of the request the system passed in.
    let url = unsafe { request.fileURL() };
    let picture = picture::of(&url, LONGEST_PX).ok()?;
    if is_project(&url.to_file_path()?) {
        return with_logo(&picture);
    }
    Some(plain(&picture))
}

fn with_logo(picture: &Picture) -> Option<Retained<QLPreviewReply>> {
    let image = card::decoded(&picture.png)?;
    let (width, height) = (f64::from(picture.width_px), f64::from(picture.height_px));
    let scale = (PROJECT_SIDE / width.max(height)).max(1.0);
    let draw = RcBlock::new(
        move |context: NonNull<CGContext>, _: NonNull<QLPreviewReply>, _: *mut *mut NSError| {
            // SAFETY: the system lends the block a live context for the length of the call.
            card::draw_preview(unsafe { context.as_ref() }, &image);
            Bool::YES
        },
    );
    // SAFETY: the block only draws, and holds the image it draws for as long as it lives.
    Some(unsafe {
        QLPreviewReply::initWithContextSize_isBitmap_drawingBlock(
            QLPreviewReply::alloc(),
            CGSize::new(width * scale, height * scale),
            true,
            &draw,
        )
    })
}

fn plain(picture: &Picture) -> Retained<QLPreviewReply> {
    let size = CGSize::new(picture.width_px.into(), picture.height_px.into());
    let png = NSData::with_bytes(&picture.png);
    let create = RcBlock::new(move |_: NonNull<QLPreviewReply>, _: *mut *mut NSError| {
        Retained::autorelease_return(png.clone())
    });
    // SAFETY: the block answers the data of the type named, and never fails.
    unsafe {
        QLPreviewReply::initWithDataOfContentType_contentSize_dataCreationBlock(
            QLPreviewReply::alloc(),
            UTTypePNG,
            size,
            &create,
        )
    }
}
