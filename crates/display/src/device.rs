use std::io::{self, Write};

use go65_text::Bank;
use go65_video::MODE_BITMAP;

use crate::{Cell, Image, format_bitmap, format_cells, format_text_page};

/// The zero-page address of the display mode.
const MODE: u16 = 0x28;

/// Where pictures go instead of a terminal.
pub trait Sink {
    fn paint(&mut self, page: Vec<Vec<Cell>>);

    fn paint_bitmap(&mut self, _picture: Image) {}
}

/// What is on the screen: the display mode, the text bank, the hires bank
/// that is shown, and the one that is not, which is blended under it.
#[derive(Clone, Copy)]
pub struct Screen<'a> {
    pub mode: u8,
    pub text: &'a Bank,
    pub shown: Option<&'a Bank>,
    pub other: Option<&'a Bank>,
}

/// Paints the screen when a store has changed it. The bus reports stores with
/// `on_store`, since it sees them all (ADR 0134).
#[derive(Default)]
pub struct Device {
    pub sink: Option<Box<dyn Sink>>,
    dirty: bool,
}

impl Device {
    /// Marks the picture dirty when a processor store changed it: `video` says
    /// so, or it was the display mode.
    pub fn on_store(&mut self, addr: u16, video: bool) {
        self.dirty |= video || addr == MODE;
    }

    /// Makes the next flush paint (memory-manager writes).
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Paints a dirty screen into the sink, or its text page into `out`.
    pub fn flush(&mut self, screen: &Screen, out: &mut dyn Write) -> io::Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.dirty = false;
        if screen.mode == MODE_BITMAP {
            if let (Some(sink), Some(shown)) = (&mut self.sink, screen.shown) {
                sink.paint_bitmap(format_bitmap(screen.text, Some(shown), screen.other));
            }
            return Ok(());
        }
        match &mut self.sink {
            Some(sink) => sink.paint(format_cells(screen.text)),
            None => writeln!(out, "\x1b[H{}", format_text_page(screen.text))?,
        }
        Ok(())
    }
}
