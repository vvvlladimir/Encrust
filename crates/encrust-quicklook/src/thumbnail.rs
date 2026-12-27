//! Finder's icon of a file: the picture the file carries, on a card.

use std::path::Path;
use std::ptr::NonNull;

use block2::{DynBlock, RcBlock};
use core_engine::{FilePictureError, file_cutout, is_project};
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2::{define_class, runtime::NSObject};
use objc2_core_foundation::CGSize;
use objc2_core_graphics::CGContext;
use objc2_foundation::NSError;
use objc2_quick_look_thumbnailing::{
    QLFileThumbnailRequest, QLThumbnailProvider, QLThumbnailReply,
};

use crate::card::{self, Card};
use crate::picture;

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
    let (url, room) = unsafe { (request.fileURL(), request.maximumSize()) };
    let card = card_of(&url.to_file_path()?)?;
    let draw = RcBlock::new(move |context: NonNull<CGContext>| {
        // SAFETY: the system lends the block a live context for the length of the call.
        card::draw(unsafe { context.as_ref() }, &card);
        Bool::YES
    });
    let side = room.width.min(room.height);
    let size = CGSize::new(side, side);
    // SAFETY: the block only draws, and holds the image it draws for as long as it lives.
    Some(unsafe { QLThumbnailReply::replyWithContextSize_drawingBlock(size, &draw) })
}

/// The card of the file at `path`; `None` leaves the file its system icon.
fn card_of(path: &Path) -> Option<Card> {
    let is_project = is_project(path);
    let picture = match file_cutout(path) {
        Ok(cutout) => Some(card::image(&cutout)?),
        Err(FilePictureError::NoPicture) if is_project => None,
        Err(_) => return None,
    };
    Some(Card {
        picture,
        is_project,
    })
}
