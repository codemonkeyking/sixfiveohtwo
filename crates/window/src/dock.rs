//! The tile in the Dock of macOS. winit sets no icon there, and the call that
//! replaces the icon of the application is unsafe, so the tile gets a view
//! with the picture (ADR 0149).

use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage, NSImageView};
use objc2_foundation::NSData;

/// The side of the picture in pixels.
const SIZE: u32 = 512;
/// What other icons in the Dock leave free on each side.
const MARGIN: f32 = 0.1;

/// Shows the icon in the Dock. If that fails, the tile stays as it is.
pub fn show_icon() {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let Ok(file) = encode(&crate::icon(SIZE as usize, MARGIN)) else {
        return;
    };
    let data = NSData::with_bytes(&file);
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
        return;
    };
    let tile = NSApplication::sharedApplication(main).dockTile();
    tile.setContentView(Some(&NSImageView::imageViewWithImage(&image, main)));
    tile.display();
}

fn encode(pixels: &[u8]) -> Result<Vec<u8>, png::EncodingError> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, SIZE, SIZE);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header()?.write_image_data(pixels)?;
    Ok(file)
}
