use crate::{
    TagStore,
    ogg::{OggStream, OggTag},
    opus::ogg_opus_stream::OggOpusStream,
    trap::Trap,
};

#[derive(Debug, Clone, Copy)]
pub struct OggOpus;

impl<S: TagStore, T: Trap> OggTag<S, T> for OggOpus {
    fn get_stream(
        &self,
        _: &crate::ogg::OggHeader,
        page: &[u8],
    ) -> Option<Box<dyn crate::ogg::OggStream<S, T>>> {
        (page.len() >= 4 && &page[..4] == b"Opus").then(|| {
            Box::new(OggOpusStream::new()) as Box<dyn OggStream<S, T>>
        })
    }
}
