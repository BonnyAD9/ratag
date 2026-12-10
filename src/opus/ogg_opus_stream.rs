use std::io::Cursor;

use crate::{
    Error, Result, TagStore,
    bread::Bread,
    ogg::{OggPacketStream, OggStream},
    trap::Trap,
    vorbis_comment,
};

#[derive(Debug, Default)]
pub struct OggOpusStream {
    stream: OggPacketStream,
}

impl OggOpusStream {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<S: TagStore, T: Trap> OggStream<S, T> for OggOpusStream {
    fn read_page(
        &mut self,
        header: &crate::ogg::OggHeader,
        segments: &[u8],
        page: &[u8],
        store: &mut S,
        trap: &T,
    ) -> Result<bool> {
        for packet in self.stream.next_page(header, segments, page) {
            if packet.len() < 8 {
                return Ok(false);
            }

            if &packet[0..8] == b"OpusHead" {
                if packet.len() < 9 {
                    return Err(Error::InvalidOpusPacket);
                }
                if packet[8] != 1 {
                    return Err(Error::Unsupported(
                        "Ogg Opus version other than 1",
                    ));
                }
                continue;
            }

            if &packet[0..8] != b"OpusTags" {
                return Ok(false);
            }

            let mut r = Bread::new(Cursor::new(&packet[8..]));

            vorbis_comment::from_bread(&mut r, store, trap, false)?;

            return Ok(false);
        }

        Ok(true)
    }
}
