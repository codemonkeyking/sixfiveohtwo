use std::fmt;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};

use nanomp3_core::{DecodeError, Decoder, MAX_SAMPLES_PER_FRAME};

const KILOBITS: [u64; 15] = [
    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
];
const KILOBITS_2: [u64; 15] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];
const RATES: [u32; 3] = [44100, 48000, 32000];

const ID3_HEADER: usize = 10;
/// Flag of a tag that has a footer.
const ID3_FOOTER: u8 = 0x10;
/// Bytes in a decoded sample: two sides of 16 bits.
const DECODED: usize = 4;

/// Why a file is not an MP3 the device plays.
#[derive(Debug)]
pub enum Mp3Error {
    Io(io::Error),
    /// What is at a byte is no frame, for a reason.
    NoFrames(u64, String),
    FrameCut(u64),
    TagCut(u64),
}

impl fmt::Display for Mp3Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mp3Error::Io(err) => err.fmt(f),
            Mp3Error::NoFrames(at, why) => write!(f, "no MP3 frames at byte {at}: {why}"),
            Mp3Error::FrameCut(at) => write!(f, "the MP3 frame at byte {at} is cut short: EOF"),
            Mp3Error::TagCut(at) => write!(f, "the ID3 tag at byte {at} is cut short: EOF"),
        }
    }
}

impl std::error::Error for Mp3Error {}

impl From<io::Error> for Mp3Error {
    fn from(err: io::Error) -> Self {
        Mp3Error::Io(err)
    }
}

/// What a frame header says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frame {
    rate: u32,
    /// Bytes in the file.
    size: u64,
    /// Samples a channel.
    samples: usize,
}

/// Reads the header of a frame the decoder can take: Layer III of MPEG-1 or
/// MPEG-2, with a bit rate.
fn parse_frame(h: [u8; 4]) -> Result<Frame, String> {
    let bits = usize::from(h[2] >> 4);
    let version = h[1] >> 3 & 3; // 0 is MPEG-2.5, 2 MPEG-2 and 3 MPEG-1
    let rate = RATES.get(usize::from(h[2] >> 2 & 3));
    let sync = h[0] == 0xff && h[1] & 0xe0 == 0xe0;
    let layer_3 = h[1] >> 1 & 3 == 1;
    let (Some(&rate), true) = (
        rate,
        sync && version >= 2 && layer_3 && (1..15).contains(&bits),
    ) else {
        let [a, b, c, d] = h;
        return Err(format!(
            "{a:02X} {b:02X} {c:02X} {d:02X} is not the header of an MPEG-1 or MPEG-2 Layer III frame"
        ));
    };
    let (rate, samples, kilobits) = if version == 2 {
        (rate / 2, 576, KILOBITS_2[bits])
    } else {
        (rate, 1152, KILOBITS[bits])
    };
    let size = samples as u64 / 8 * kilobits * 1000 / u64::from(rate) + u64::from(h[2] >> 1 & 1);
    Ok(Frame {
        rate,
        size,
        samples,
    })
}

/// An MP3 file as the sample channel plays it (ADR 0126): signed 16-bit
/// samples, left and right, whatever the file has. It decodes as it is read,
/// so a file nobody hears costs only the scan of its frame headers.
pub struct Mp3<R> {
    rate: u32,
    size: u64,
    file: BufReader<R>,
    /// The frames that are not decoded yet.
    frames: std::vec::IntoIter<Frame>,
    decoder: Box<Decoder>,
    /// Decoded bytes, of which `read` were given out.
    pcm: Vec<u8>,
    read: usize,
}

impl<R: Read + Seek> Mp3<R> {
    /// Finds the frames of `file`, wherever it stands. They follow each other
    /// from the first, which only ID3v2 tags and zeros come before, up to
    /// anything that is not a whole frame of the same kind.
    pub fn open(mut file: R) -> Result<Self, Mp3Error> {
        file.seek(SeekFrom::Start(0))?;
        let mut file = BufReader::new(file);
        let start = skip_id3(&mut file)?;
        let mut frames: Vec<Frame> = Vec::new();
        let mut at = start;
        loop {
            let mut header = [0; 4];
            let have = read_up_to(&mut file, &mut header)?;
            let first = frames.first().copied();
            if first.is_some() && have == 0 {
                break;
            }
            let parsed = if have < header.len() {
                Err("EOF".into())
            } else {
                parse_frame(header)
            };
            let frame = parsed.and_then(|frame| match first {
                Some(first) if first.rate != frame.rate => {
                    Err(format!("{} Hz after {}", frame.rate, first.rate))
                }
                _ => Ok(frame),
            });
            match frame {
                Ok(frame) => {
                    if skip(&mut file, frame.size - 4)? {
                        frames.push(frame);
                        at += frame.size;
                    } else if first.is_none() {
                        return Err(Mp3Error::FrameCut(at));
                    } else {
                        break;
                    }
                }
                // One frame alone can be chance.
                Err(why) if frames.len() < 2 => return Err(Mp3Error::NoFrames(at, why)),
                Err(_) => break,
            }
        }
        file.seek(SeekFrom::Start(start))?;
        let samples: usize = frames.iter().map(|frame| frame.samples).sum();
        Ok(Mp3 {
            rate: frames[0].rate,
            size: (samples * DECODED) as u64,
            file,
            frames: frames.into_iter(),
            decoder: Box::new(Decoder::new()),
            pcm: Vec::new(),
            read: 0,
        })
    }

    /// Decodes the next frame, if there is one, to exactly the samples that the
    /// scan counted. Damage the decoder cannot take ends the sound.
    fn decode(&mut self) -> io::Result<bool> {
        let Some(frame) = self.frames.next() else {
            return Ok(false);
        };
        let mut data = vec![0; frame.size as usize];
        self.file.read_exact(&mut data)?;
        let mut pcm = [0_i16; MAX_SAMPLES_PER_FRAME];
        self.pcm.clear();
        self.read = 0;
        match self.decoder.decode(&data, &mut pcm).1 {
            Ok(info) => {
                let channels = usize::from(info.channels.num());
                for sample in pcm[..info.samples_produced * channels].chunks(channels) {
                    // A mono sample is on both sides.
                    for side in [sample[0], sample[channels - 1]] {
                        self.pcm.extend(side.to_le_bytes());
                    }
                }
            }
            // It asks for data from before the start, and is silent.
            Err(DecodeError::ReservoirUnavailable(_)) => {}
            Err(err) => {
                self.frames = Vec::new().into_iter();
                return Err(io::Error::other(err));
            }
        }
        self.pcm.resize(frame.samples * DECODED, 0);
        Ok(true)
    }
}

impl<R> Mp3<R> {
    /// Samples a second.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Bytes it decodes to.
    pub fn size(&self) -> u64 {
        self.size
    }
}

impl<R: Read + Seek> Read for Mp3<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.read == self.pcm.len() && !self.decode()? {
            return Ok(0);
        }
        let n = (&self.pcm[self.read..]).read(out)?;
        self.read += n;
        Ok(n)
    }
}

/// Reads until `out` is full or the file ends.
fn read_up_to(file: &mut impl Read, out: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < out.len() {
        match file.read(&mut out[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(err),
        }
    }
    Ok(n)
}

/// Reads past `n` bytes, and reports whether there were that many.
fn skip(file: &mut impl Read, n: u64) -> io::Result<bool> {
    Ok(io::copy(&mut file.take(n), &mut io::sink())? == n)
}

/// Reads past the ID3v2 tags and zeros at the start of a file and returns how
/// many bytes they are.
fn skip_id3<R: Read + Seek>(file: &mut BufReader<R>) -> Result<u64, Mp3Error> {
    let mut at = 0;
    loop {
        // Zeros, which can be many, need no seeking back.
        let buffer = file.fill_buf()?;
        let zeros = buffer.iter().take_while(|&&b| b == 0).count();
        if zeros > 0 {
            file.consume(zeros);
            at += zeros as u64;
            continue;
        }
        let mut h = [0; ID3_HEADER];
        let have = read_up_to(file, &mut h)?;
        if have < ID3_HEADER || !h.starts_with(b"ID3") {
            file.seek(SeekFrom::Start(at))?;
            return Ok(at);
        }
        let size = h[6..].iter().fold(0, |n, b| n << 7 | u64::from(b & 0x7f));
        let footer = u64::from(h[5] & ID3_FOOTER != 0) * ID3_HEADER as u64;
        if !skip(file, size + footer)? {
            return Err(Mp3Error::TagCut(at));
        }
        at += ID3_HEADER as u64 + size + footer;
    }
}
