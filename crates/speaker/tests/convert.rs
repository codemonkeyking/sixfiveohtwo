//! Samples at the rate of the output.
use std::f64::consts::TAU;

use go65_speaker::Converter;

const RATE: u32 = 44100;

/// A second of a tone at half of full level, converted, without its start.
fn converted(hz: f64, to: u32) -> Vec<f64> {
    let mut converter = Converter::new(RATE, to);
    let mut n = 0;
    let mut read = || {
        n += 1;
        ((TAU * hz * f64::from(n) / f64::from(RATE)).sin() * 16384.0) as i16
    };
    let mut next = || f64::from(converter.next(&mut read));
    for _ in 0..64 {
        next();
    }
    (0..to).map(|_| next()).collect()
}

/// The level of one frequency, and of all else.
fn levels(samples: &[f64], hz: f64) -> (f64, f64) {
    let n = samples.len() as f64;
    let sum = |wave: fn(f64) -> f64| {
        let parts = samples.iter().enumerate();
        parts
            .map(|(i, s)| s * wave(TAU * hz * i as f64 / n))
            .sum::<f64>()
            * 2.0
            / n
    };
    let (sin, cos) = (sum(f64::sin), sum(f64::cos));
    let rest = samples.iter().enumerate().map(|(i, s)| {
        let at = TAU * hz * i as f64 / n;
        (s - sin * at.sin() - cos * at.cos()).powi(2)
    });
    (sin.hypot(cos), (rest.sum::<f64>() * 2.0 / n).sqrt())
}

#[test]
fn equal_rates_change_nothing() {
    let mut converter = Converter::new(RATE, RATE);
    let samples = [0, 1, -32768, 32767, 5, 0, 0, 77];
    let mut read = samples.iter().copied().chain(std::iter::repeat(0));
    let out: Vec<f32> = (0..40)
        .map(|_| converter.next(|| read.next().unwrap()))
        .collect();
    let start = out.iter().position(|&s| s > 1e-6).unwrap() - 1;
    for (i, &sample) in samples.iter().enumerate() {
        let want = f32::from(sample) / 32768.0;
        assert!(
            (out[start + i] - want).abs() < 1e-6,
            "{i}: {}",
            out[start + i]
        );
    }
}

#[test]
fn a_tone_keeps_its_pitch_and_level() {
    for to in [48000, 88200, 96000, 192_000] {
        for hz in [50.0, 1000.0, 10000.0] {
            let (level, rest) = levels(&converted(hz, to), hz);
            assert!((level - 0.5).abs() < 0.005, "{hz} Hz at {to}: {level}");
            assert!(rest < 0.001, "{hz} Hz at {to}: {rest} of other sound");
        }
    }
}

#[test]
fn a_low_rate_leaves_out_what_it_cannot_carry() {
    let (level, _) = levels(&converted(1000.0, 16000), 1000.0);
    assert!((level - 0.5).abs() < 0.01, "{level}");
    let high = converted(15000.0, 16000);
    assert!(high.iter().all(|s| s.abs() < 0.01));
}

#[test]
fn it_never_leaves_the_range() {
    let mut converter = Converter::new(RATE, 48000);
    let mut n = 0;
    for _ in 0..10000 {
        let sample = converter.next(|| {
            n += 1;
            if n / 20 % 2 == 0 { 32767 } else { -32768 }
        });
        assert!(sample.abs() <= 1.0);
    }
}
