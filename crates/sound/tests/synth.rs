mod common;

use std::f64::consts::TAU;

use common::*;
use six_sound::*;

/// A clock of one cycle per sample keeps positions easy to read.
fn plain() -> (Renderer, Buffer) {
    let b = Buffer::default();
    let r = Renderer::new(u64::from(RATE), 0, vec![Box::new(b.clone())]);
    (r, b)
}

#[test]
fn silence_follows_cycles() {
    for step in [u64::from(HZ), 1000] {
        let b = Buffer::default();
        let mut r = Renderer::new(u64::from(HZ), 500, vec![Box::new(b.clone())]);
        for cycle in (0..=u64::from(HZ)).step_by(step as usize) {
            r.advance(500 + cycle);
        }
        assert_eq!(b.samples.borrow().len(), RATE as usize);
        assert!(b.samples.borrow().iter().all(|&v| v == 0));
    }
}

#[test]
fn a_cycle_that_goes_back_moves_the_base() {
    let (mut r, b) = plain();
    let mut after = |cycle: u64, len: usize| {
        r.advance(cycle);
        assert_eq!(b.samples.borrow().len(), len);
    };
    after(10, 10);
    after(2, 10); // the monitor restored the operator's count
    after(5, 13);
    r.rebase(100);
    r.advance(101);
    assert_eq!(b.samples.borrow().len(), 14);
}

#[test]
fn every_output_hears_and_the_first_error_is_kept() {
    let bad = Buffer {
        fails: true,
        ..Buffer::default()
    };
    let good = Buffer::default();
    let outputs: Vec<Box<dyn Output>> = vec![Box::new(bad), Box::new(good.clone())];
    let mut r = Renderer::new(u64::from(RATE), 0, outputs);
    r.advance(10000);
    r.advance(20000);
    assert_eq!(good.samples.borrow().len(), 20000);
    assert_eq!(r.err().unwrap().to_string(), "full");
    assert_eq!(r.into_outputs().len(), 2);
}

#[test]
fn no_output_costs_nothing() {
    let mut r = Renderer::new(u64::from(HZ), 0, Vec::new());
    r.store(0, REG_CONTROL, SQUARE);
    r.advance(1 << 62); // would never finish if samples were made
    assert!(r.err().is_none());
}

#[test]
fn a_period_and_a_control_store_are_enough() {
    let mut s = Synth::new();
    s.play(0, A4, SQUARE);
    s.run(100 * MS);
    let got = s.run(HZ);
    assert!((439..=441).contains(&rises(&got)));
    assert!(near(f64::from(peak(&got)), FULL, 40.0));
    let high = got.iter().filter(|&&v| v > 0).count();
    assert!(near(high as f64 / got.len() as f64, 0.5, 0.01));
}

/// A slow wave shows its shape.
#[test]
fn wave_shapes() {
    const PERIOD: u16 = 40000; // about 1724 samples
    for (name, control, points) in [
        (
            "triangle",
            TRIANGLE | GATE,
            &[
                (0.01, -0.96),
                (0.25, 0.0),
                (0.5, 1.0),
                (0.75, 0.0),
                (0.99, -0.96),
            ][..],
        ),
        (
            "sawtooth",
            SAWTOOTH | GATE,
            &[(0.01, -0.98), (0.25, -0.5), (0.5, 0.0), (0.99, 0.98)],
        ),
        (
            "pulse",
            SQUARE,
            &[(0.01, 1.0), (0.24, 1.0), (0.26, -1.0), (0.99, -1.0)],
        ),
        // Both together: the sawtooth while the pulse is high.
        (
            "both",
            SQUARE | SAWTOOTH,
            &[(0.2, -0.6), (0.26, -1.0), (0.9, -1.0)],
        ),
        ("none", GATE, &[(0.1, 0.0), (0.6, 0.0)]),
    ] {
        let mut s = Synth::new();
        s.set(REG_DUTY, 0x40);
        s.play(0, PERIOD, control | TEST);
        s.run(20 * MS); // the envelope reaches the top while the wave is held
        s.set(REG_CONTROL, control);
        let got = s.run(u32::from(PERIOD));
        for &(share, want) in points {
            let at = f64::from(got[(share * got.len() as f64) as usize]) / FULL;
            assert!(
                near(at, want, 0.02),
                "{name} at {share} is {at}, want {want}"
            );
        }
    }
}

#[test]
fn noise_is_loud_wide_and_repeats() {
    let record = || {
        let mut s = Synth::new();
        s.play(0, 1000, NOISE | GATE);
        s.run(20 * MS);
        s.run(HZ)
    };
    let got = record();
    assert!(got == record());
    assert!(f64::from(peak(&got)) >= FULL * 0.75);
    // No one frequency stands out.
    for freq in [500.0, 1023.0, 2046.0, 4092.0] {
        assert!(amplitude(&got, freq) <= FULL / 10.0, "{freq} Hz");
    }
    // 16 levels a wave: 62.5 cycles, 2.7 samples each.
    let changes = got.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(changes >= 15000, "{changes} changes in a second");
}

#[test]
fn short_periods_are_silent() {
    for period in [0, 1] {
        let mut s = Synth::new();
        s.play(0, period, SQUARE);
        assert_eq!(peak(&s.run(100 * MS)), 0);
    }
    let mut s = Synth::new();
    s.play(0, 2, NOISE | GATE); // the fastest there is
    s.run(100 * MS);
}

/// A new period goes on from where the wave is.
#[test]
fn a_period_change_keeps_the_wave() {
    let mut s = Synth::new();
    s.play(0, 40000, TRIANGLE | GATE);
    let from = *s.run(15_000).last().unwrap();
    s.word(REG_PERIOD, 20000);
    let after = s.run(5_000);
    assert!(
        (0..=60).contains(&(after[0] - from)),
        "{from} to {}",
        after[0]
    );
    // 15000/40000 of the wave, then 5000/20000: at 0.625 the triangle has come
    // down to a half of its height.
    let end = f64::from(*after.last().unwrap()) / FULL;
    assert!(near(end, 0.5, 0.02), "ends at {end}");
}

/// Holds a wave high, so that samples show the envelope alone: a pulse under
/// the test bit stays at its start.
fn level(s: &mut Synth, control: u8) {
    s.play(0, A4, control | PULSE | TEST);
}

/// Milliseconds until the envelope passes the test.
fn until(s: &mut Synth, limit: f64, ok: impl Fn(f64) -> bool) -> f64 {
    let from = s.now;
    loop {
        let ms = (s.now - from) as f64 / f64::from(MS);
        assert!(ms < limit, "not within {limit} ms");
        if s.run(MS / 10).last().is_some_and(|&v| ok(f64::from(v))) {
            return (s.now - from) as f64 / f64::from(MS);
        }
    }
}

const ATTACK_MS: [f64; 16] = [
    2.0, 8.0, 16.0, 24.0, 38.0, 56.0, 68.0, 80.0, 100.0, 250.0, 500.0, 800.0, 1000.0, 3000.0,
    5000.0, 8000.0,
];

#[test]
fn envelope_times() {
    let check = |what: &str, i: u8, got: f64, want: f64| {
        let near = near(got, want, want * 0.05 + 0.2);
        assert!(near, "{what} {i} takes {got} ms, want {want}");
    };
    for (i, want) in (0..).zip(ATTACK_MS) {
        let mut s = Synth::new();
        s.set(REG_ATTACK, i << 4);
        s.set(REG_SUSTAIN, 0xf0 | i);
        level(&mut s, GATE);
        let attack = until(&mut s, want * 2.0, |v| v >= FULL - 10.0);
        check("attack", i, attack, want);
        s.run(10 * MS); // it holds at full sustain
        level(&mut s, 0);
        let release = until(&mut s, want * 4.0, |v| v == 0.0);
        check("release", i, release, 3.0 * want);

        let mut s = Synth::new();
        s.set(REG_ATTACK, i);
        s.set(REG_SUSTAIN, 0);
        level(&mut s, GATE);
        s.run(2 * MS); // the attack
        let decay = until(&mut s, want * 4.0, |v| v == 0.0);
        check("decay", i, decay, 3.0 * want);
    }
}

#[test]
fn sustain_levels() {
    for i in 0..16 {
        let mut s = Synth::new();
        s.set(REG_SUSTAIN, i << 4);
        level(&mut s, GATE);
        s.run(50 * MS);
        let got = s.run(50 * MS);
        let want = f64::from(i) / 15.0 * FULL;
        assert!(
            near(f64::from(got[0]), want, 5.0),
            "sustain {i} is {}",
            got[0]
        );
        assert_eq!(got.first(), got.last());
    }
}

#[test]
fn a_release_has_no_jump_and_ends_silent() {
    let mut s = Synth::new();
    s.set(REG_SUSTAIN, 0xf8);
    level(&mut s, GATE);
    s.run(50 * MS);
    level(&mut s, 0);
    let got = s.run(400 * MS);
    let smooth = got
        .windows(2)
        .all(|w| (0..=8192 / 200).contains(&(w[0] - w[1])));
    assert!(smooth);
    assert!(f64::from(got[got.len() / 8]) >= FULL / 4.0);
    assert_eq!(got.last(), Some(&0));
}

#[test]
fn a_retrigger_starts_from_the_level_it_had() {
    let mut s = Synth::new();
    s.set(REG_ATTACK, 0x40); // 38 ms up, 6 ms down
    s.set(REG_SUSTAIN, 0x80);
    level(&mut s, GATE);
    s.run(100 * MS);
    let held = s.run(MS)[0];
    level(&mut s, 0);
    s.now += 6;
    s.set(REG_CONTROL, PULSE | TEST | GATE);
    let got = s.run(30 * MS);
    let (low, high) = (got.iter().min().unwrap(), got.iter().max().unwrap());
    assert!(*low >= held - 40, "fell from {held} to {low}");
    assert!(near(f64::from(*high), FULL, 40.0));
}

#[test]
fn only_a_gate_edge_starts_the_envelope() {
    let mut s = Synth::new();
    s.set(REG_SUSTAIN, 0x80);
    level(&mut s, GATE);
    s.run(100 * MS);
    let held = s.run(MS)[0];
    level(&mut s, GATE); // the same control again
    assert!(s.run(20 * MS).iter().all(|&v| v == held));
}

#[test]
fn the_envelope_follows_the_clock() {
    let time = |rate| {
        let mut s = Synth::at(rate);
        s.set(REG_ATTACK, 0x80);
        level(&mut s, GATE);
        let got = s.run(200 * MS);
        let top = got.iter().max();
        got.iter().position(|v| Some(v) == top).unwrap() as f64
    };
    assert!(near(time(HZ) / time(2 * HZ), 2.0, 0.02));
}

#[test]
fn sync_takes_the_source_s_period() {
    let mut s = Synth::new();
    s.word(REG_PERIOD, 5115); // voice 1 is silent, at 200 Hz
    s.play(1, 1900, SAWTOOTH | GATE | SYNC);
    s.run(100 * MS);
    let got = s.run(HZ);
    let a = amplitude(&got, 200.0);
    let b = amplitude(&got, f64::from(HZ) / 1900.0);
    assert!(
        a >= FULL / 20.0 && b <= a / 10.0,
        "200 Hz at {a}, its own at {b}"
    );
}

#[test]
fn ring_modulation_makes_sum_and_difference() {
    let mut s = Synth::new();
    s.word(slot(2) + REG_PERIOD, 5115); // voice 3 is silent, at 200 Hz
    s.play(0, 1023, TRIANGLE | GATE | RING);
    s.run(100 * MS);
    let got = s.run(HZ);
    let [low, own, high] = [800.0, 1000.0, 1200.0].map(|f| amplitude(&got, f));
    assert!(low >= FULL / 4.0 && high >= FULL / 4.0 && own <= low / 10.0);
}

#[test]
fn the_test_bit_holds_the_wave() {
    let mut s = Synth::new();
    let mut noise = || {
        s.play(0, 1000, NOISE | GATE | TEST);
        let held = s.run(20 * MS);
        let tail = &held[held.len() / 2..];
        assert_eq!(tail.iter().min(), tail.iter().max());
        s.set(REG_CONTROL, NOISE | GATE);
        s.run(50 * MS)[2..].to_vec()
    };
    let (first, second) = (noise(), noise());
    let pairs = first.iter().zip(&second);
    let same = pairs.filter(|(a, b)| (i32::from(**a) - i32::from(**b)).abs() < 200);
    // The stores fall at different points of a sample, so edges may differ.
    assert!(same.count() >= first.len().min(second.len()) / 3);
    assert_ne!(first.iter().min(), first.iter().max());
}

/// Measures a triangle of `freq` after the filter, against the same tone beside
/// it, in dB.
fn through(freq: f64, cutoff: f64, mode: u8, resonance: u8) -> f64 {
    let hz = f64::from(HZ);
    let tone = |filter| {
        let mut s = Synth::new();
        s.word(REG_CUTOFF, (hz / cutoff).round() as u16);
        s.set(REG_RESONANT, resonance);
        s.set(REG_FILTER, filter);
        let period = (hz / freq).round();
        s.play(0, period as u16, TRIANGLE | GATE);
        s.run(200 * MS);
        amplitude(&s.run(500 * MS), hz / period)
    };
    20.0 * (tone(mode | 1) / tone(0)).log10()
}

#[test]
fn filter_outputs() {
    const CUTOFF: f64 = 800.0;
    for (name, mode, below, slack_below, above, slack_above) in [
        ("low", LOW_PASS, 0.0, 1.0, -36.0, 3.0),
        ("high", HIGH_PASS, -36.0, 3.0, 0.0, 1.0),
        ("band", BAND_PASS, -18.0, 2.0, -18.0, 2.0),
    ] {
        // Three octaves away.
        let got = through(CUTOFF / 8.0, CUTOFF, mode, 0);
        assert!(near(got, below, slack_below), "{name} below: {got} dB");
        let got = through(CUTOFF * 8.0, CUTOFF, mode, 0);
        assert!(near(got, above, slack_above), "{name} above: {got} dB");
        let flat = through(CUTOFF, CUTOFF, mode, 0);
        let sharp = through(CUTOFF, CUTOFF, mode, 15);
        assert!(
            near(flat, -3.0, 0.5) && near(sharp - flat, 7.65, 0.5),
            "{name}: {flat} {sharp}"
        );
    }
    assert_eq!(through(400.0, 800.0, 0, 0), f64::NEG_INFINITY);
    assert!(near(through(400.0, 16000.0, LOW_PASS, 0), 0.0, 0.5));
}

#[test]
fn voices_beside_the_filter_are_untouched() {
    let record = |filter, first: bool| {
        let mut s = Synth::new();
        s.word(REG_CUTOFF, 5000);
        s.set(REG_FILTER, filter);
        if first {
            s.play(0, A4, SQUARE);
        }
        s.play(1, 1845, SQUARE);
        s.run(200 * MS)
    };
    // Voice 1 goes to a filter with no output.
    assert!(record(1, true) == record(0, false));
}

#[test]
fn a_filter_s_tail_ends_in_silence() {
    for period in [100, A4, 65535] {
        let mut s = Synth::new();
        s.word(REG_CUTOFF, period);
        s.set(REG_RESONANT, 15);
        s.set(REG_FILTER, 1 | LOW_PASS | BAND_PASS | HIGH_PASS);
        s.play(0, A4, SQUARE);
        s.run(200 * MS);
        s.set(REG_CONTROL, PULSE);
        s.run(1000 * MS);
        assert_eq!(peak(&s.run(100 * MS)), 0, "cutoff period {period}");
    }
}

#[test]
fn voices_add() {
    let record = |voices: &[u8]| {
        let mut s = Synth::new();
        for &v in voices {
            let i = usize::from(v);
            let wave = [SQUARE, SAWTOOTH | GATE, TRIANGLE | GATE][i];
            s.play(v, [2325, 1845, 1552][i], wave);
        }
        s.run(300 * MS)
    };
    let all = record(&[0, 1, 2]);
    let alone = [0, 1, 2].map(|v| record(&[v]));
    for (i, &v) in all.iter().enumerate() {
        let sum: i32 = alone.iter().map(|one| i32::from(one[i])).sum();
        assert!(
            (i32::from(v) - sum).abs() <= 3,
            "sample {i}: {v}, want {sum}"
        );
    }
    assert!(f64::from(peak(&all)) >= FULL);
}

#[test]
fn three_voices_do_not_clip_and_the_filter_is_limited() {
    let loudest = |filter| {
        let mut s = Synth::new();
        s.word(REG_CUTOFF, A4);
        s.set(REG_RESONANT, 15);
        s.set(REG_FILTER, filter);
        for v in 0..3 {
            s.play(v, A4, SQUARE);
        }
        s.run(200 * MS)
    };
    assert!(near(f64::from(peak(&loudest(0))), 3.0 * FULL, 100.0));
    let got = loudest(7 | LOW_PASS);
    assert!(peak(&got) >= 32767);
    // Wrapping would show as a jump across the whole range.
    let jump = |w: &[i16]| (i32::from(w[1]) - i32::from(w[0])).abs();
    assert!(got.windows(2).all(|w| jump(w) <= 40000));
}

#[test]
fn volume_scales_at_once() {
    let record = |volume| {
        let mut s = Synth::new();
        s.set(REG_VOLUME, 14);
        s.play(0, A4, TRIANGLE | GATE);
        s.run(100 * MS);
        s.set(REG_VOLUME, volume);
        s.run(50 * MS)[1..].to_vec()
    };
    let (loud, half) = (record(14), record(7));
    let mut pairs = loud.iter().zip(&half);
    assert!(pairs.all(|(a, b)| (i32::from(*a) - 2 * i32::from(*b)).abs() <= 2));
    assert_eq!(peak(&record(0)), 0);
}

#[test]
fn mute_silences_voice_3_only_beside_the_filter() {
    let record = |filter| {
        let mut s = Synth::new();
        s.set(REG_FILTER, filter);
        s.play(2, A4, SQUARE);
        f64::from(peak(&s.run(100 * MS)))
    };
    assert_eq!(record(MUTE_3), 0.0);
    assert!(record(MUTE_3 | LOW_PASS | 4) >= FULL / 2.0);
}

#[test]
fn a_reset_silences_and_forgets() {
    let mut s = Synth::new();
    s.set(REG_VOLUME, 3);
    s.set(REG_FILTER, 1 | LOW_PASS);
    s.play(0, A4, SQUARE);
    s.run(50 * MS);
    s.r.reset(s.now);
    assert_eq!(peak(&s.run(50 * MS)), 0);
    s.play(0, A4, SQUARE);
    let mut fresh = Synth::new();
    fresh.play(0, A4, SQUARE);
    let (a, b) = (s.run(100 * MS), fresh.run(100 * MS));
    assert!((peak(&a) - peak(&b)).abs() <= 5 && rises(&a) == rises(&b));
}

/// A reset in the middle of a sample leaves nothing of the old sound.
#[test]
fn a_reset_leaves_no_part_of_a_sample() {
    for extra in 0..23 {
        let mut s = Synth::new();
        s.play(0, A4, SQUARE);
        s.run(50 * MS + extra);
        s.r.reset(s.now);
        assert_eq!(peak(&s.run(10 * MS)), 0, "{extra} cycles on");
    }
}

#[test]
fn a_rebase_goes_on_with_the_sound() {
    let play = |back: bool| {
        let mut s = Synth::new();
        s.play(0, 40000, TRIANGLE | GATE);
        s.run(10_230);
        if back {
            s.now = 0;
            s.r.rebase(0);
        }
        s.run(10_230)
    };
    let (a, b) = (play(true), play(false));
    let mut pairs = a.iter().zip(&b);
    assert!(pairs.all(|(a, b)| (i32::from(*a) - i32::from(*b)).abs() <= 60));
    assert_ne!(peak(&a), 0);
}

#[test]
fn unused_registers_do_nothing() {
    let mut s = Synth::new();
    for reg in [0x06, 0x0f, 0x26, 0x36, 0x3f, 0x50, 0xff] {
        s.set(reg, 0xff);
    }
    assert_eq!(peak(&s.run(10 * MS)), 0);
}

/// Uses every feature for a second. The sum is pinned: a
/// change to the synthesizer changes it, a new host must not.
#[test]
fn samples_are_the_same_on_every_host() {
    let mut s = Synth::new();
    s.word(REG_CUTOFF, 900);
    s.set(REG_RESONANT, 9);
    s.set(REG_ROOM, 0x48);
    s.set(REG_FILTER, 5 | LOW_PASS | BAND_PASS);
    for v in 0..3 {
        s.set(slot(v) + REG_ATTACK, 0x29);
        s.set(slot(v) + REG_SUSTAIN, 0x97);
    }
    s.play(0, A4, SQUARE | SYNC);
    s.play(1, 1845, TRIANGLE | RING | GATE);
    s.play(2, 3100, NOISE | GATE);
    let mut all = Vec::new();
    for i in 0..50 {
        s.set(REG_DUTY, i * 5);
        s.word(REG_CUTOFF, 400 + 40 * u16::from(i));
        if i == 25 {
            s.set(slot(2) + REG_CONTROL, SAWTOOTH);
            s.set(REG_CONTROL, PULSE);
            s.set(REG_VOLUME, 11);
        }
        all.extend(s.run(20 * MS));
    }
    let want = "50649d94bf7b6871e6e70e00c61601f8b1f6bc4f55d1c31515b710a5f3e76f14";
    assert_eq!(sha256(&all), want);
}

/// Plays a 200 Hz tone for half a second in a room and stops it at once.
fn room(setting: u8, seconds: u32) -> (Vec<i16>, Vec<i16>) {
    let mut s = Synth::new();
    s.set(REG_ROOM, setting);
    s.play(0, 5115, TRIANGLE | GATE);
    let direct = s.run(500 * MS);
    s.set(REG_CONTROL, 0);
    (direct, s.run(seconds * HZ))
}

#[test]
fn the_room_rings_as_long_as_it_says() {
    const PART: usize = RATE as usize / 20;
    for (length, want) in [(0x0, 0.3), (0x5, 0.9), (0x9, 2.1), (0xc, 4.2), (0xf, 8.0)] {
        let (_, tail) = room(length << 4 | 15, 6);
        // Time a fall of 30 dB, clear of rounding at the end, and double it.
        let start = rms(&tail[..PART]);
        let falls = (0..tail.len() - PART).step_by(PART / 10);
        let mut fell = falls.filter(|&from| rms(&tail[from..from + PART]) < start / 31.6);
        let got = 2.0 * fell.next().unwrap() as f64 / f64::from(RATE);
        assert!(
            near(got, want, want / 5.0 + 0.05),
            "room {length:X} rings {got} s, not {want}"
        );
    }
}

#[test]
fn the_room_takes_over_without_a_break_and_ends_silent() {
    const SECOND: usize = RATE as usize;
    let (direct, tail) = room(0xcf, 14);
    assert!(rms(&tail[..SECOND / 20]) >= rms(&direct[direct.len() / 2..]) / 10.0);
    assert!(
        tail[..SECOND]
            .chunks(SECOND / 50)
            .all(|part| peak(part) != 0)
    );
    assert_eq!(peak(&tail[tail.len() - SECOND..]), 0);
}

#[test]
fn the_room_level_adds_to_the_direct_sound() {
    let (dry, silent) = room(0xc0, 1);
    assert!(dry == room(0, 1).0);
    assert_eq!(peak(&silent), 0);
    let wet = |level: u8| -> Vec<i32> {
        let got = room(0xc0 | level, 1).0;
        let pairs = got.iter().zip(&dry);
        pairs.map(|(a, b)| i32::from(*a) - i32::from(*b)).collect()
    };
    let (five, fifteen) = (wet(5), wet(15));
    let mut pairs = five.iter().zip(&fifteen);
    assert!(pairs.all(|(a, b)| (3 * a - b).abs() <= 4));
    assert!(f64::from(*fifteen.iter().max().unwrap()) >= FULL / 10.0);
    // It is not heard before the sound has crossed it.
    assert!(fifteen[..RATE as usize / 50].iter().all(|&v| v == 0));
}

#[test]
fn high_tones_fade_sooner() {
    let left = |period| {
        let mut s = Synth::new();
        s.set(REG_ROOM, 0xcf);
        s.play(0, period, TRIANGLE | GATE);
        s.run(500 * MS);
        s.set(REG_CONTROL, 0);
        let start = rms(&s.run(100 * MS));
        s.run(900 * MS);
        rms(&s.run(100 * MS)) / start
    };
    assert!(left(250) <= left(8000) / 3.0);
}

#[test]
fn the_measure_measures() {
    let wave = |i: u32| (TAU * 100.0 * f64::from(i) / f64::from(RATE)).sin() * 1000.0;
    let samples: Vec<i16> = (0..RATE).map(|i| wave(i) as i16).collect();
    assert!(near(amplitude(&samples, 100.0), 1000.0, 2.0));
    assert!(amplitude(&samples, 150.0) < 2.0);
}

/// The last step of a second starts up to three cycles before its end. Sound
/// that is asked for in between must not go on without end.
#[test]
fn a_second_may_stop_just_before_its_end() {
    let playing = || {
        let mut s = Synth::new();
        s.play(0, A4, SQUARE);
        s
    };
    let want = playing().run(HZ + 5000);
    for short in 0..4 {
        let mut s = playing();
        let mut got = s.run(HZ - short);
        got.extend(s.run(1));
        got.extend(s.run(4999 + short));
        assert!(got == want, "{short} cycles short");
    }
}
