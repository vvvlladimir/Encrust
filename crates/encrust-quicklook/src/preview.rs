//! The space bar's preview of a file: the picture it carries, handed over as a PNG.

use std::ptr::NonNull;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{AnyThread, define_class};
use objc2_core_foundation::CGSize;
use objc2_foundation::{NSData, NSError};
use objc2_quick_look_ui::{
    QLFilePreviewRequest, QLPreviewProvider, QLPreviewReply, QLPreviewingController,
};
use objc2_uniform_type_identifiers::UTTypePNG;

use crate::picture;

/// Longest side of a preview, pixels: more than any picture a file is known to carry.
const LONGEST_PX: u32 = 2048;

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
    let size = CGSize::new(picture.width_px.into(), picture.height_px.into());
    let png = NSData::with_bytes(&picture.png);
    let create = RcBlock::new(move |_: NonNull<QLPreviewReply>, _: *mut *mut NSError| {
        Retained::autorelease_return(png.clone())
    });
    // SAFETY: the block answers the data of the type named, and never fails.
    Some(unsafe {
        QLPreviewReply::initWithDataOfContentType_contentSize_dataCreationBlock(
            QLPreviewReply::alloc(),
            UTTypePNG,
            size,
            &create,
        )
    })
}
