//! Pictures of the machine's screen (ADR 0084).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use six_assemble::hostfile::describe;
use six_computer::Computer;
use six_display::{Image, snapshot};

/// The zero-page address of the display mode.
pub const MODE: usize = 0x28;

pub fn picture(computer: &Computer) -> Image {
    let bus = &computer.cpu.bus;
    let mode = computer.cpu.core.memory[MODE];
    snapshot(mode, bus.text(), Some(bus.shown()), Some(bus.other()))
}

/// A color without its alpha multiplied in, as a PNG file has it. The rounding
/// is that of Go's PNG encoder, which wrote the first ones.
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

/// The cycles of a tick of 60 Hz.
const TICK: u64 = 17_050;

/// Pictures at chosen ticks of a run.
#[derive(Default)]
pub struct Shots {
    path: PathBuf,
    /// The ticks that are left, upward.
    due: Vec<u64>,
    failed: Option<String>,
}

impl Shots {
    pub fn new(path: &Path, ticks: &[u64]) -> Self {
        Shots {
            path: path.to_owned(),
            due: ticks.to_vec(),
            failed: None,
        }
    }

    /// Saves the pictures whose ticks have come after so many cycles.
    pub fn see(&mut self, computer: &Computer, cycles: u64) {
        while let Some(&tick) = self.due.first()
            && tick.saturating_mul(TICK) <= cycles
        {
            self.due.remove(0);
            let saved = save(&self.name(tick), computer);
            self.failed = self.failed.take().or(saved.err());
        }
    }

    /// `shot-60.png` for `shot.png`.
    fn name(&self, tick: u64) -> PathBuf {
        let mut name = OsString::from(self.path.file_stem().unwrap_or_default());
        name.push(format!("-{tick}"));
        if let Some(extension) = self.path.extension() {
            name.push(".");
            name.push(extension);
        }
        self.path.with_file_name(name)
    }

    /// What went wrong, once the run has ended.
    pub fn end(&mut self) -> Result<(), String> {
        let early = self.due.first();
        let early = early.map(|tick| format!("-ticks: the run ended before tick {tick}"));
        self.failed.take().or(early).map_or(Ok(()), Err)
    }
}
