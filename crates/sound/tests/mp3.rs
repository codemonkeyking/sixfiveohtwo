mod common;

use std::fs;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::rc::Rc;

use common::*;
use go65_sound::{Mp3, PERIOD_ONE};

fn testdata(name: &str) -> Vec<u8> {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../internal/sound/testdata/"
    );
    fs::read(dir.to_owned() + name).unwrap()
}

fn open(data: &[u8]) -> Result<Mp3<Cursor<Vec<u8>>>, String> {
    let mut file = Cursor::new(data.to_vec());
    file.set_position(12);
    Mp3::open(file).map_err(|err| err.to_string())
}

#[test]
fn the_scan_finds_rate_and_length() {
    let mono = testdata("mono44100.mp3");
    let mut footed = vec![b'I', b'D', b'3', 4, 0, 0x10, 0, 0, 1, 2];
    footed.extend([0xff; 130]);
    footed.extend(b"3DI1234567");
    let after = |tail: &[u8]| [&mono[..], tail].concat();
    let tagged = [&footed[..], &footed, &[0; 5000], &mono].concat();
    const ALL: u64 = 40; // frames in mono44100.mp3
    for (name, data, rate, frames) in [
        ("16000", testdata("mono16000.mp3"), 16000, 30),
        ("22050", testdata("mono22050.mp3"), 22050, 41),
        ("24000", testdata("mono24000.mp3"), 24000, 44),
        ("32000", testdata("mono32000.mp3"), 32000, 29),
        ("44100", mono.clone(), 44100, ALL),
        ("48000", testdata("mono48000.mp3"), 48000, 43),
        ("stereo", testdata("stereo44100.mp3"), 44100, 40),
        ("stereo 22050", testdata("stereo22050.mp3"), 22050, 41),
        ("variable bit rate", testdata("vbr44100.mp3"), 44100, 41),
        ("tags", testdata("tags44100.mp3"), 44100, 41),
        ("footer, two tags and padding", tagged, 44100, ALL),
        ("bytes after", after(b"APETAGEX and more"), 44100, ALL),
        (
            "cut short",
            mono[..mono.len() - 10].to_vec(),
            44100,
            ALL - 1,
        ),
        (
            "another rate after",
            after(&testdata("mono48000.mp3")),
            44100,
            ALL,
        ),
    ] {
        let m = open(&data).unwrap_or_else(|err| panic!("{name}: {err}"));
        let frame = if rate < 32000 { 576 * 4 } else { 1152 * 4 };
        assert_eq!((m.rate(), m.size()), (rate, frames * frame), "{name}");
    }
}

#[test]
fn other_files_are_refused() {
    let mono = testdata("mono44100.mp3");
    let mut free = mono.clone();
    free[2] &= 0x0f;
    let header = |b1: u8, b2: u8| vec![0xff, b1, b2, 0, 0, 0];
    let tag = |size: u8| vec![b'I', b'D', b'3', 3, 0, 0, 0, 0, size, 2, 1, 1];
    for (name, data, want) in [
        ("empty", vec![], "no MP3 frames at byte 0: EOF"),
        (
            "short",
            vec![0xff, 0xfb, 0x90],
            "no MP3 frames at byte 0: EOF",
        ),
        (
            "text",
            b"Not a sound. ".repeat(100),
            "4E 6F 74 20 is not the header",
        ),
        ("tag only", tag(0), "no MP3 frames at byte 12: EOF"),
        (
            "tag cut short",
            tag(9),
            "the ID3 tag at byte 0 is cut short: EOF",
        ),
        ("zeros", vec![0; 30000], "no MP3 frames at byte 30000: EOF"),
        ("Layer II", testdata("layer2.mp3"), "is not the header"),
        ("11025", testdata("mono11025.mp3"), "is not the header"),
        ("free bit rate", free, "is not the header"),
        (
            "frames in middle",
            [b"text", &mono[..]].concat(),
            "is not the header",
        ),
        (
            "one header",
            [&mono[..4], &b"text".repeat(500)].concat(),
            "at byte 156: 74 65",
        ),
        (
            "half a frame",
            mono[..100].to_vec(),
            "the MP3 frame at byte 0 is cut short: EOF",
        ),
        ("reserved rate", header(0xfb, 0x9c), "is not the header"),
        ("reserved version", header(0xeb, 0x90), "is not the header"),
        ("invalid bit rate", header(0xfb, 0xf0), "is not the header"),
        ("no sync", header(0x1b, 0x90), "is not the header"),
    ] {
        let err = open(&data).err().unwrap_or_else(|| panic!("{name}: taken"));
        assert!(err.contains(want), "{name}: {err}");
    }
}

struct Unseekable;

impl Read for Unseekable {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
}

impl Seek for Unseekable {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Err(io::Error::other("cannot seek"))
    }
}

#[test]
fn a_file_that_cannot_seek_is_refused() {
    let err = Mp3::open(Unseekable).err().unwrap();
    assert_eq!(err.to_string(), "cannot seek");
}

/// The largest distance of a file's samples from what ffmpeg makes of them.
fn from_ffmpeg(name: &str, channels: usize) -> i32 {
    let mut got = Vec::new();
    let mut m = open(&testdata(&format!("{name}.mp3"))).unwrap();
    m.read_to_end(&mut got).unwrap();
    let want = testdata(&format!("{name}.pcm"));
    assert_eq!(got.len(), want.len() * 2 / channels);
    let sample = |b: &[u8], at: usize| i32::from(i16::from_le_bytes([b[at * 2], b[at * 2 + 1]]));
    let sides = (0..got.len() / 2).map(|at| {
        let same = at / 2 * channels + at % channels;
        (sample(&got, at) - sample(&want, same)).abs()
    });
    sides.max().unwrap()
}

// A tone hides a decoder that goes wrong elsewhere, so noise is compared.
#[test]
fn it_decodes_as_ffmpeg_does() {
    assert!(from_ffmpeg("noise22050", 1) <= 2);
    assert!(from_ffmpeg("wide44100", 2) <= 2);
}

#[test]
fn it_decodes_when_it_is_read_and_closes() {
    let (file, closed) = Watched::new(Cursor::new(testdata("tags44100.mp3")));
    let reads = Rc::clone(&file.reads);
    let mut m = Mp3::open(file).unwrap();
    let scanned = reads.get();
    let mut some = [0; 100];
    m.read_exact(&mut some).unwrap();
    assert!(reads.get() > scanned);
    let mut rest = Vec::new();
    m.read_to_end(&mut rest).unwrap();
    assert_eq!(rest.len() as u64 + 100, m.size());
    assert_eq!(closed.get(), 0);
    drop(m);
    assert_eq!(closed.get(), 1);
}

/// Damage never gives more than the scan promised, and never a panic.
#[test]
fn damaged_files_end_in_time() {
    let mut early = 0;
    for name in [
        "mono44100.mp3",
        "wide44100.mp3",
        "stereo22050.mp3",
        "vbr44100.mp3",
    ] {
        let whole = testdata(name);
        for seed in 0..500_u32 {
            let mut data = whole.clone();
            let mut r = seed + 1;
            for _ in 0..20 {
                r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let at = 300 + (r >> 8) as usize % (data.len() - 300);
                data[at] = (r >> 3) as u8;
            }
            let Ok(mut m) = open(&data) else { continue };
            let mut out = Vec::new();
            let result = m.read_to_end(&mut out);
            assert!(out.len() as u64 <= m.size());
            assert_eq!(result.is_ok(), out.len() as u64 == m.size());
            assert_eq!(m.read(&mut [0; 4]).unwrap(), 0); // it stays over
            early += u32::from(result.is_err());
        }
    }
    assert!(early > 0, "no copy was damaged enough");
}

/// Plays a test file for 1.2 seconds.
fn hear(name: &str) -> Vec<i16> {
    let m = open(&testdata(name)).unwrap();
    let mut s = Synth::new();
    let period = u64::from(HZ) * PERIOD_ONE / u64::from(m.rate());
    s.samples(CD, period as u16);
    let size = m.size() as usize;
    s.file(m, size);
    s.run(1200 * MS)
}

#[test]
fn an_mp3_keeps_its_pitch_level_and_length() {
    for name in [
        "mono16000.mp3",
        "mono22050.mp3",
        "mono24000.mp3",
        "mono32000.mp3",
        "mono44100.mp3",
        "mono48000.mp3",
        "stereo22050.mp3",
        "stereo44100.mp3",
        "tags44100.mp3",
    ] {
        let got = hear(name);
        let loud = |v: &i16| i32::from(*v).abs() > 4000;
        let first = got.iter().position(loud).unwrap();
        let last = got.iter().rposition(loud).unwrap();
        assert!(
            (42777..=45423).contains(&(last - first)),
            "{name}: {}",
            last - first
        );
        let middle = &got[first + 4410..][..30870]; // 0.7 s
        let up = middle.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        assert!((699..=701).contains(&up), "{name}: {up} waves in 0.7 s");
        for part in middle.as_chunks::<441>().0 {
            assert!(
                (15300..=17500).contains(&peak(part)),
                "{name}: peak {}",
                peak(part)
            );
        }
    }
    assert!(hear("vbr44100.mp3") == hear("vbr44100.mp3"));
}
