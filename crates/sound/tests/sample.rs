mod common;

use std::io::{self, Cursor, Read};
use std::rc::Rc;

use common::*;
use go65_sound::*;

#[test]
fn a_sampled_tone_keeps_its_pitch_and_level() {
    for (control, level) in [
        (RUN_8, 1.0),
        (RUN_16, 1.0),
        (RUN_8 | SAMPLE_STEREO, 0.5), // the other side is silent
        (CD, 0.5),
    ] {
        let data = tone(control, 440.0, 44100, 44100, 1.0);
        let got = Synth::new().play_file(control, RATE_44, data, HZ);
        assert!((439..=441).contains(&rises(&got)), "{}", rises(&got));
        let want = 32767.0 * level;
        assert!(near(f64::from(peak(&got)), want, want * 0.02));
    }
}

#[test]
fn blocks_sound_as_a_file_does() {
    let data = tone(RUN_16, 300.0, 11025, 4000, 0.8);
    let want = Synth::new().play_file(RUN_16, RATE_11, data.clone(), 400 * MS);
    for size in [256, 255] {
        let mut s = Synth::new();
        s.samples(RUN_16, RATE_11);
        let mut blocks = data.chunks(size);
        let mut got = Vec::new();
        for _ in 0..400 {
            if let Some(block) = blocks.next() {
                s.r.queue(s.now, block);
            }
            got.extend(s.run(MS));
        }
        assert!(got == want, "blocks of {size}");
    }
}

#[test]
fn levels_between_samples_lie_on_a_line() {
    // A sample lasts 10 samples of the output.
    let data: Vec<u8> = [0_i16, 20000]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let period = 10 * u64::from(HZ) * PERIOD_ONE / u64::from(RATE);
    let got = Synth::new().play_file(RUN_16, period as u16, data, 100 * MS);
    for (i, want) in [
        (2, 5000.0),
        (5, 11000.0),
        (12, 20000.0),
        (18, 20000.0),
        (25, 0.0),
    ] {
        assert!(
            near(f64::from(got[i]), want, 1300.0),
            "sample {i} is {}",
            got[i]
        );
    }
}

#[test]
fn silence_is_exact_after_the_end() {
    let mut s = Synth::new();
    let (file, closed) = Watched::new(Cursor::new(vec![0xf0; 1103])); // 0.1 s that ends loud
    s.samples(RUN_8, RATE_11);
    s.file(file, 1103);
    assert_ne!(s.run(99 * MS).last(), Some(&0));
    s.run(2 * MS);
    assert_eq!(peak(&s.run(50 * MS)), 0);
    assert_eq!(closed.get(), 1);
}

struct Failing;

impl Read for Failing {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("gone"))
    }
}

#[test]
fn a_file_that_fails_is_silent_for_its_length() {
    let mut s = Synth::new();
    s.samples(RUN_8, RATE_11);
    s.file(Cursor::new(vec![0xf0; 552]).chain(Failing), 1103);
    assert_ne!(peak(&s.run(49 * MS)), 0);
    s.run(3 * MS);
    assert_eq!(peak(&s.run(20 * MS)), 0);
}

#[test]
fn a_late_block_is_heard_whole() {
    let loud = [0xff; 110]; // 10 ms
    let mut s = Synth::new();
    s.samples(RUN_8, RATE_11);
    s.r.queue(0, &loud);
    s.run(20 * MS);
    s.r.queue(s.now, &loud);
    let heard = s.run(30 * MS).iter().filter(|&&v| v > 30000).count();
    assert!((438..=443).contains(&heard), "{heard} samples of 440");
}

#[test]
fn samples_pause() {
    let data = tone(RUN_16, 440.0, 44100, 4410, 1.0);
    let want = Synth::new().play_file(RUN_16, RATE_44, data.clone(), 100 * MS);
    let mut s = Synth::new();
    let mut got = s.play_file(RUN_16, RATE_44, data, 50 * MS);
    s.set(REG_SAMPLE_CONTROL, SAMPLE_16);
    assert_eq!(peak(&s.run(HZ / 5)), 0); // 8820 samples exactly
    s.set(REG_SAMPLE_CONTROL, RUN_16);
    got.extend(s.run(50 * MS));
    assert_eq!(got.len(), want.len());
    for (i, (got, want)) in got.iter().zip(&want).enumerate() {
        // Half a sample's step.
        let near = near(f64::from(*got), f64::from(*want), 2200.0);
        assert!(near, "sample {i} is {got}, want {want}");
    }
}

#[test]
fn level_and_volume() {
    for (reg, value, want) in [
        (REG_SAMPLE_VOLUME, 0, 0.0),
        (REG_SAMPLE_VOLUME, 4, 32767.0 * 4.0 / 15.0),
        (REG_VOLUME, 3, 32767.0 / 5.0),
    ] {
        let mut s = Synth::new();
        s.set(reg, value);
        let data = tone(RUN_16, 440.0, 44100, 44100, 1.0);
        let got = peak(&s.play_file(RUN_16, RATE_44, data, 100 * MS));
        assert!(near(f64::from(got), want, 200.0), "{reg:02X}: {got}");
    }
}

#[test]
fn clear_reset_and_a_new_file_close_the_old_one() {
    let stops: [fn(&mut Synth); 3] = [
        |s| s.set(REG_SAMPLE_COMMAND, SAMPLE_CLEAR),
        |s| s.r.reset(s.now),
        |s| s.file(Cursor::new(vec![0x80; 44100]), 44100),
    ];
    for (i, stop) in stops.into_iter().enumerate() {
        let mut s = Synth::new();
        let (file, closed) = Watched::new(Cursor::new(vec![0xff; 44100]));
        s.samples(RUN_8, RATE_44);
        s.set(REG_SAMPLE_COMMAND, SAMPLE_PUT); // the computer's business
        s.file(file, 44100);
        assert_ne!(peak(&s.run(10 * MS)), 0);
        assert_eq!(closed.get(), 0);
        stop(&mut s);
        assert_eq!(closed.get(), 1, "way {i}");
        s.run(MS);
        assert_eq!(peak(&s.run(10 * MS)), 0, "way {i}");
    }
}

#[test]
fn an_empty_file_closes_at_once() {
    let mut s = Synth::new();
    let (file, closed) = Watched::new(Cursor::new(vec![1, 2]));
    s.file(file, 0);
    assert_eq!(closed.get(), 1);
}

#[test]
fn samples_ring_in_the_room() {
    let mut s = Synth::new();
    s.set(REG_ROOM, 0x8f);
    let data = tone(RUN_16, 200.0, 44100, 4410, 0.5);
    s.play_file(RUN_16, RATE_44, data, 100 * MS);
    s.run(5 * MS);
    assert!(peak(&s.run(50 * MS)) >= 300);
}

#[test]
fn samples_through_the_filter() {
    const HIGH: f64 = 3520.0;
    let level = |filter| {
        let mut s = Synth::new();
        s.set(REG_FILTER, filter);
        s.word(REG_CUTOFF, A4); // three octaves below
        s.set(REG_SAMPLE_VOLUME, 4);
        s.play(0, 5000, TRIANGLE | GATE);
        let data = tone(RUN_16, HIGH, 44100, 44100, 1.0);
        s.play_file(RUN_16, RATE_44, data, 200 * MS);
        let got = s.run(500 * MS);
        (
            amplitude(&got, HIGH),
            amplitude(&got, f64::from(HZ) / 5000.0),
        )
    };
    let (sample, voice) = level(LOW_PASS);
    let (low, kept) = level(LOW_PASS | FILTER_SAMPLES);
    assert!(20.0 * (low / sample).log10() < -30.0);
    assert!(near(kept, voice, voice * 0.01), "{voice} to {kept}");
    // Samples are heard past a filter that voices use.
    assert!(near(sample, 32767.0 * 4.0 / 15.0, 700.0), "{sample}");
}

#[test]
fn loud_samples_and_voices_are_limited() {
    let mut s = Synth::new();
    for v in 0..3 {
        s.play(v, A4, SQUARE);
    }
    let got = s.play_file(RUN_16, RATE_44, [0xff, 0x7f].repeat(44100), HZ);
    let middle = &got[got.len() / 2..got.len() * 9 / 10];
    assert_eq!(middle.iter().max(), Some(&i16::MAX));
    assert!(middle.iter().all(|&v| v >= 0));
}

#[test]
fn nobody_listens() {
    let mut r = Renderer::new(u64::from(HZ), 0, Vec::new());
    let (file, closed) = Watched::new(Cursor::new(vec![0; 10]));
    r.file(0, Box::new(file), 10);
    r.queue(5, &[1]);
    r.reset(1 << 40);
    assert_eq!(closed.get(), 1);
}

/// Plays samples in each way for a second beside a voice. The sum is the one
/// the Go tests pin.
#[test]
fn sampled_sound_is_the_same_on_every_host() {
    let mut s = Synth::new();
    s.set(REG_ROOM, 0x34);
    s.set(REG_SAMPLE_VOLUME, 6);
    s.play(0, A4, TRIANGLE | GATE);
    let mut all = s.play_file(CD, RATE_44, tone(CD, 523.0, 44100, 13000, 0.9), 200 * MS);
    s.set(REG_FILTER, FILTER_SAMPLES | BAND_PASS);
    s.word(REG_CUTOFF, 1500);
    all.extend(s.run(200 * MS));
    s.samples(RUN_8, RATE_11);
    s.r.queue(s.now, &tone(RUN_8, 700.0, 11025, 3000, 0.7));
    all.extend(s.run(600 * MS));
    let want = "a8022e87a37b0e08273782e607222297c1aaf49c9d8c39187daa8f983cb4d845";
    assert_eq!(sha256(&all), want);
}

#[test]
fn wav_header_sizes_and_samples() {
    let mut w = Wav::new(Cursor::new(Vec::new())).unwrap();
    w.write_samples(&[1, -2]).unwrap();
    w.write_samples(&[3]).unwrap();
    let b = w.finish().unwrap().into_inner();
    let mut want = b"RIFF\x2a\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
    want.extend(44100_u32.to_le_bytes());
    want.extend(88200_u32.to_le_bytes());
    want.extend(b"\x02\0\x10\0data\x06\0\0\0\x01\0\xfe\xff\x03\0");
    assert_eq!(b, want);
}

#[test]
fn wav_files_are_written_and_errors_come_back() {
    let path = std::env::temp_dir().join(format!("go65-sound-{}.wav", std::process::id()));
    let mut w = Wav::create(&path).unwrap();
    w.write_samples(&[7; 10000]).unwrap();
    w.finish().unwrap();
    let size = std::fs::metadata(&path).unwrap().len();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(size, 20044);
    assert!(Wav::create(&path.join("no/a.wav")).is_err());
    let mut small = [0; 50];
    let mut w = Wav::new(Cursor::new(&mut small[..])).unwrap();
    assert!(w.write_samples(&[1; 4]).is_err());
}

#[test]
fn the_shared_buffer_is_the_test_s() {
    let b = Buffer::default();
    assert_eq!(Rc::strong_count(&b.samples), 1);
    // The digest of no bytes at all.
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(sha256(&[]), empty);
}
