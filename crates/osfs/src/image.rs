//! The load image the shell's 6502 loader reads (ADR 0108). A plain image is a
//! load address and bytes. An extended image is $FFFF, the load address, the
//! length, the entry, the bytes, a segment count, and per segment its number,
//! length and bytes, all lengths and addresses little-endian.

use go65_assemble::Segment;

/// The path the shell opens to read the image the host staged.
pub const IMAGE_STAGE: &str = "/dev/image";

/// The image that loads `main` at `load`, enters at `entry` and puts the
/// segments in their overlay slots. Without segments and with the entry at the
/// load address it is a plain image.
pub fn build_image(load: u16, main: &[u8], entry: u16, segments: &[Segment]) -> Vec<u8> {
    let word = |n: usize| (n as u16).to_le_bytes();
    if segments.is_empty() && entry == load {
        return [&load.to_le_bytes(), main].concat();
    }
    let mut out = vec![0xff, 0xff];
    out.extend(load.to_le_bytes());
    out.extend(word(main.len()));
    out.extend(entry.to_le_bytes());
    out.extend(main);
    out.push(segments.len() as u8);
    for segment in segments {
        out.push(segment.n);
        out.extend(word(segment.bytes.len()));
        out.extend(&segment.bytes);
    }
    out
}
