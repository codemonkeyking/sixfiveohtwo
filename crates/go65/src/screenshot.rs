//! Pictures of the machine's screen (ADR 0084).

use std::fs;
use std::path::Path;

use go65_assemble::hostfile::describe;
use go65_computer::Computer;
use go65_display::{Image, snapshot};

/// The zero-page address of the display mode.
pub const MODE: usize = 0x28;

pub fn picture(computer: &Computer) -> Image {
    let bus = &computer.cpu.bus;
    let mode = computer.cpu.core.memory[MODE];
    snapshot(mode, bus.text(), Some(bus.shown()), Some(bus.other()))
}

/// A color without its alpha multiplied in, as a PNG file has it. The rounding
/// is that of Go's encoder, so that both versions write the same pixels.
pub fn straight([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    match a {
        0 => [0; 4],
        255 => [r, g, b, a],
        _ => {
            let whole = u32::from(a) * 0x101;
            let divide = |c: u8| ((u32::from(c) * 0x101 * 0xffff / whole) >> 8) as u8;
            [divide(r), divide(g), divide(b), a]
        }
    }
}

fn encode(image: &Image) -> Result<Vec<u8>, png::EncodingError> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels = image.rgba.as_chunks().0.iter();
    let pixels: Vec<u8> = pixels.flat_map(|&pixel| straight(pixel)).collect();
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(file)
}

/// Saves the machine's screen as a PNG file.
pub fn save(path: &Path, computer: &Computer) -> Result<(), String> {
    let file = encode(&picture(computer))
        .map_err(|err| format!("-screenshot {}: {err}", path.display()))?;
    fs::write(path, file).map_err(|err| format!("-screenshot: {}", describe("open", path, &err)))
}
