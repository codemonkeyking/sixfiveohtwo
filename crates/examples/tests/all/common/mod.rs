//! Compares the notes that are heard with the songs as they are written.
#![allow(dead_code, unused_imports)]

mod xmas;

use six_examples::*;
use six_soundtest::Note;
pub use xmas::*;

/// 5 ms, within which the voices of a chord start.
pub const SLACK: u64 = HZ * 5 / 1000;
/// Whether a note is no more than three ticks off. A program plays on the ticks
/// of the timer: the first note of a song waits until the song is read, and
/// `xmas` plays the ticks that a pass with much to draw has missed after it.
pub fn on_time(got: u64, want: u64) -> bool {
    got.abs_diff(want) < 3 * JIFFY
}

/// How early a note may end before its repeat.
pub const BREATH: u64 = 3 * JIFFY;

pub fn near(got: u64, want: u64) -> bool {
    got.abs_diff(want) < SLACK
}

pub fn pitch(note: &Note) -> f64 {
    HZ as f64 / f64::from(note.period)
}

/// The cycles for which two notes sound together.
pub fn overlap(a: &Note, b: &Note) -> u64 {
    a.end.min(b.end).saturating_sub(a.start.max(b.start))
}

/// The notes of a song: Hz, or `None` for a rest, and cycles.
fn score(carol: &Carol) -> impl Iterator<Item = (Option<f64>, u64)> {
    const STEPS: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    carol.melody.split_whitespace().map(|text| {
        let (name, length) = text.split_once(':').unwrap();
        let cycles = length.parse::<u64>().unwrap() * u64::from(carol.tempo) * JIFFY;
        if name == "R" {
            return (None, cycles);
        }
        let (step, octave) = name.split_at(name.len() - 1);
        let step = STEPS.iter().position(|&known| known == step).unwrap() as i32;
        let steps = octave.parse::<i32>().unwrap() * 12 + step - (4 * 12 + 9);
        (Some(440.0 * (f64::from(steps) / 12.0).exp2()), cycles)
    })
}

fn in_tune(note: &Note, hz: f64) -> bool {
    (pitch(note) / hz - 1.0).abs() <= 0.01
}

/// The song whose melody starts the notes.
pub fn next_carol(heard: &[Note]) -> &'static Carol {
    let starts = |carol: &&Carol| {
        let pitches = score(carol).filter_map(|(hz, _)| hz);
        let mut heard = heard.iter();
        pitches
            .into_iter()
            .all(|hz| heard.next().is_some_and(|note| in_tune(note, hz)))
    };
    CAROLS.iter().find(starts).expect("no song starts so")
}

/// Compares a melody with its song, and gives the number of notes it used and
/// the cycles from its start to its end.
pub fn check_melody(carol: &Carol, heard: &[Note]) -> (usize, u64) {
    let title = carol.title;
    let (mut used, mut at) = (0, 0);
    for (hz, cycles) in score(carol) {
        if let Some(hz) = hz {
            let note = &heard[used];
            assert!(
                in_tune(note, hz),
                "{title}: note {used} is {:.1} Hz, not {hz:.1}",
                pitch(note)
            );
            assert!(
                on_time(note.start - heard[0].start, at),
                "{title}: note {used} is not in time: {} and {at}",
                note.start - heard[0].start
            );
            // A release fades, so its time matters less, and a note may let go
            // early when the next one repeats it.
            let repeats = heard
                .get(used + 1)
                .is_some_and(|next| next.period == note.period);
            let early = if repeats { BREATH } else { 0 };
            let lasts = note.end - note.start;
            let right = on_time(lasts, cycles) || lasts < cycles && on_time(lasts + early, cycles);
            assert!(
                right,
                "{title}: note {used} lasts {lasts} cycles, not {cycles}"
            );
            used += 1;
        }
        at += cycles;
    }
    (used, at)
}

/// Checks voice 2 against the melody of a song.
fn check_harmony(carol: &Carol, melody: &[Note], harmony: &[Note], length: u64) {
    let title = carol.title;
    let mut together = 0;
    for h in harmony {
        for note in melody {
            if note.period != h.period {
                together += overlap(note, h);
            }
            // Notes on the same tick start together.
            let apart = note.start.abs_diff(h.start);
            assert!(
                !(SLACK + 1..JIFFY / 2).contains(&apart),
                "{title}: {apart} cycles apart"
            );
        }
    }
    assert!(
        2 * together >= length,
        "{title}: together for {together} of {length} cycles"
    );
    let ends = [melody, harmony].map(|part| part.last().unwrap().end);
    assert!(near(ends[0], ends[1]), "{title}: the parts end at {ends:?}");
}

/// Checks that the voices play every song once and no more, and gives the
/// order of their titles.
pub fn play_all(mut melody: &[Note], mut harmony: &[Note]) -> Vec<&'static str> {
    let mut order = Vec::new();
    while !melody.is_empty() {
        let carol = next_carol(melody);
        assert!(!order.contains(&carol.title), "{} again", carol.title);
        order.push(carol.title);
        let (used, length) = check_melody(carol, melody);
        let until = melody[0].start + length - SLACK;
        let with = harmony.partition_point(|note| note.start < until);
        check_harmony(carol, &melody[..used], &harmony[..with], length);
        (melody, harmony) = (&melody[used..], &harmony[with..]);
    }
    assert_eq!((melody.len(), harmony.len()), (0, 0), "notes too many");
    order
}
