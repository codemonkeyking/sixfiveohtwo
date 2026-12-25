//! Sizes and modes of the video device. It is the Rust version of the Go
//! package `internal/video`.

pub const MODE_TEXT: u8 = 0;
pub const MODE_BITMAP: u8 = 1;
pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 200;
pub const PIXEL_BYTES: usize = WIDTH * HEIGHT;
pub const PAGE_BYTES: usize = 32768;
pub const WINDOW_BASE: u16 = 0x2000;
pub const WINDOW_LAST: u16 = 0x9fff;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Video {
    pub mode: u8,
}

impl Video {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_mode(&mut self, mode: u8) {
        self.mode = mode;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert_eq!((WIDTH, HEIGHT, PIXEL_BYTES), (320, 200, 64000));
        assert_eq!((WINDOW_BASE, WINDOW_LAST), (0x2000, 0x9fff));
        assert_eq!(usize::from(WINDOW_LAST - WINDOW_BASE) + 1, PAGE_BYTES);
        let mut v = Video::new();
        assert_eq!(v.mode, MODE_TEXT);
        v.set_mode(MODE_BITMAP);
        assert_eq!(v.mode, MODE_BITMAP);
    }
}
