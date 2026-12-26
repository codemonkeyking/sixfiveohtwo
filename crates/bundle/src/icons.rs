//! The icon as macOS wants it.

use std::path::Path;

use crate::write;

/// The files of an iconset and their pixels.
pub const ICONS: [(&str, usize); 10] = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
];

/// What the icons of other apps leave free on each side.
const MARGIN: f32 = 0.1;

fn encode(size: usize) -> Result<Vec<u8>, png::EncodingError> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, size as u32, size as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&six_window::icon(size, MARGIN))?;
    writer.finish()?;
    Ok(file)
}

/// Writes the directory that `iconutil` turns into an .icns file.
pub fn iconset(dir: &Path) -> Result<(), String> {
    ICONS.iter().try_for_each(|(name, size)| {
        let file = encode(*size).map_err(|err| format!("{name}: {err}"))?;
        write(&dir.join(name), file)
    })
}
