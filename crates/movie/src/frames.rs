use std::io::{self, Write};

use go65_display::Image;
use go65_sound::RATE;

/// The frames in a second.
pub const FRAME_RATE: usize = 60;
/// The sound that one frame lasts for.
pub const SAMPLES_PER_FRAME: usize = RATE as usize / FRAME_RATE;

/// The size of a frame handed to the encoder, which doubles it both ways.
pub const WIDTH: usize = 640;
pub const HEIGHT: usize = 400;
pub const FRAME_BYTES: usize = WIDTH * HEIGHT * 4;

/// Writes raw RGBA frames as the samples go by. A frame shows the picture held
/// when its first sample arrives.
pub struct Frames<W: Write> {
    out: W,
    picture: Vec<u8>,
    /// Samples still to come for the last frame written.
    left: usize,
}

fn black() -> Vec<u8> {
    [0, 0, 0, 255].repeat(WIDTH * HEIGHT)
}

impl<W: Write> Frames<W> {
    pub fn new(out: W) -> Self {
        Frames {
            out,
            picture: black(),
            left: 0,
        }
    }

    /// Holds a picture as wide as a frame for the frames to come, centered
    /// between black bars when it is lower.
    pub fn show(&mut self, picture: &Image) {
        if picture.height < HEIGHT {
            self.picture = black();
        }
        let top = (HEIGHT - picture.height) / 2 * WIDTH * 4;
        self.picture[top..][..picture.rgba.len()].copy_from_slice(&picture.rgba);
    }

    /// Writes the frames that start within the next `n` samples.
    pub fn advance(&mut self, mut n: usize) -> io::Result<()> {
        while n > self.left {
            n -= self.left;
            self.out.write_all(&self.picture)?;
            self.left = SAMPLES_PER_FRAME;
        }
        self.left -= n;
        Ok(())
    }

    /// Adds one frame of the last picture. It returns the silent samples that
    /// make the sound as long as the frames.
    pub fn finish(&mut self) -> io::Result<usize> {
        let pad = self.left + SAMPLES_PER_FRAME;
        self.advance(pad)?;
        Ok(pad)
    }
}
