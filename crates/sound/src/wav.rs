use std::fs::File;
use std::io::{self, BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use crate::{Output, RATE};

const HEADER_SIZE: u32 = 44;

/// Writes samples to a mono 16-bit PCM file as they arrive.
#[derive(Debug)]
pub struct Wav<W: Write + Seek = BufWriter<File>> {
    out: W,
    bytes: u32,
}

impl Wav {
    /// Starts the file at `path`.
    pub fn create(path: &Path) -> io::Result<Self> {
        Wav::new(BufWriter::new(File::create(path)?))
    }

    /// Ends a recording of nothing. The file stays empty.
    pub fn abandon(self) {
        drop(self.out.into_parts());
    }
}

impl<W: Write + Seek> Wav<W> {
    /// Starts a file in `out`.
    pub fn new(mut out: W) -> io::Result<Self> {
        // `finish` fills in the two sizes.
        out.write_all(&header(0))?;
        Ok(Wav { out, bytes: 0 })
    }

    /// Writes the sizes, and returns what the file was written to.
    pub fn finish(mut self) -> io::Result<W> {
        self.out.seek(SeekFrom::Start(0))?;
        self.out.write_all(&header(self.bytes))?;
        self.out.flush()?;
        Ok(self.out)
    }
}

impl<W: Write + Seek> Output for Wav<W> {
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        for sample in samples {
            self.out.write_all(&sample.to_le_bytes())?;
        }
        self.bytes = self.bytes.wrapping_add(2 * samples.len() as u32);
        Ok(())
    }
}

fn header(data: u32) -> [u8; HEADER_SIZE as usize] {
    let mut h = Vec::with_capacity(HEADER_SIZE as usize);
    h.extend(b"RIFF");
    h.extend((HEADER_SIZE - 8).wrapping_add(data).to_le_bytes());
    h.extend(b"WAVEfmt ");
    h.extend(16_u32.to_le_bytes()); // format chunk size
    h.extend(1_u16.to_le_bytes()); // PCM
    h.extend(1_u16.to_le_bytes()); // channels
    h.extend(RATE.to_le_bytes()); // samples per second
    h.extend((RATE * 2).to_le_bytes()); // bytes per second
    h.extend(2_u16.to_le_bytes()); // bytes per sample frame
    h.extend(16_u16.to_le_bytes()); // bits per sample
    h.extend(b"data");
    h.extend(data.to_le_bytes());
    h.try_into().expect("44 bytes")
}
