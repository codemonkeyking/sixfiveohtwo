//! The player of tunes, tune.h, and abc, which makes its tables (ADR 0178).

use six_computer::sound::SND_CTL;
use six_examples::*;
use six_soundtest::Note;

const HEAD: &str = "#include <six.h>\n#include <tune.h>\n#include <irq.h>\n
    static const struct tune_voice plain = { SNDPUL, 0x80, 0x00, 0xF0, 0, 0, 0, 0, 0 };
    static void sleep_tick(void) { TMRHALT = 0; TMRSTAT = 0; k_frame(); }\n";

/// Runs a program with these functions behind HEAD to its end.
fn play(source: &str) -> Show {
    let source = format!("{HEAD}{source}");
    let image = Workshop::with_source(&source).build("").image();
    let mut show = Show::image(&image, EVENING, Disc::default());
    show.finish();
    show
}

fn notes(show: &Show, voice: usize) -> Vec<Note> {
    show.ears.borrow().notes.notes[voice].clone()
}

/// The period of a note of a table.
fn period(note: u32) -> f64 {
    HZ as f64 / (440.0 * 2_f64.powf((f64::from(note) - 46.0) / 12.0))
}

/// Ticks from the first note of all to each note of a voice.
fn ticks(notes: &[Note], first: u64) -> Vec<u64> {
    let tick = |n: &Note| (n.start - first + JIFFY / 2) / JIFFY;
    notes.iter().map(tick).collect()
}

#[test]
fn every_note_is_in_tune() {
    let show = play(
        "int main(void) { static unsigned char scale[150]; unsigned char i;
           for (i = 0; i < 73; ++i) { scale[2 * i] = i + 1; scale[2 * i + 1] = 1; }
           tune_open(); tune_voice(1, &plain); tune_part(1, scale); tune_start(3, 1);
           do sleep_tick(); while (!tune_tick());
           SNDPER2 = tune_period(46); tune_close(); return 0; }",
    );
    let heard = notes(&show, 0);
    assert_eq!(heard.len(), 73);
    for (i, note) in heard.iter().enumerate() {
        let off = f64::from(note.period) / period(i as u32 + 1) - 1.0;
        assert!(off.abs() < 0.003, "note {}: {off:+.4}", i + 1);
    }
}

#[test]
fn three_parts_start_together() {
    let mut show = play(
        "static const unsigned char a[] = { 37, 2, 37, 2, 0, 1, 41, 3, 0, 0 };
         static const unsigned char b[] = { 25, 4, 27, 4, 0, 0 };
         static const unsigned char c[] = { 13, 8, 0, 0 };
         static const struct tune_voice low = { SNDSAW, 0x80, 0x00, 0xF2, -12, 2, 0xF1, 0, 0 };
         int main(void) {
           tune_open(); tune_voice(1, &plain); tune_voice(2, &low); tune_voice(3, &plain);
           tune_part(1, a); tune_part(2, b); tune_part(3, c); tune_start(5, 2);
           do sleep_tick(); while (!tune_run());
           return tune_note(1); }",
    );
    let first = notes(&show, 0)[0].start;
    let heard = [0, 1, 2].map(|voice| notes(&show, voice));
    assert_eq!(ticks(&heard[0], first), [0, 10, 25, 40, 50, 65]);
    assert_eq!(ticks(&heard[1], first), [0, 20, 40, 60]);
    assert_eq!(ticks(&heard[2], first), [0, 40]);
    assert!(heard[1][0].start.abs_diff(first) < 200 && heard[2][0].start.abs_diff(first) < 200);
    // An octave lower, and the pipes let go at the end.
    assert!((f64::from(heard[1][0].period) / period(13) - 1.0).abs() < 0.003);
    let end = |voice: usize| (heard[voice].last().unwrap().end - first + JIFFY / 2) / JIFFY;
    assert_eq!([end(0), end(1), end(2)], [80, 80, 80]);
    assert_eq!([show.load(SND_CTL), show.load(SND_CTL + 16)], [0x40, 0x20]);
}

/// A voice lets go before the same note again and no other, and at a rest.
#[test]
fn a_breath_parts_equal_notes() {
    let show = play(
        "static const unsigned char a[] = { 37, 2, 37, 2, 39, 1, 0, 1, 37, 1, 0, 0 };
         static const struct tune_voice pipe = { SNDPUL, 0x80, 0x00, 0xA8, 0, 2, 0xA5, 0, 0 };
         int main(void) {
           tune_open(); tune_voice(2, &pipe); tune_part(2, a); tune_start(6, 1);
           do sleep_tick(); while (!tune_tick());
           return 0; }",
    );
    let lengths: Vec<_> = notes(&show, 1)
        .iter()
        .map(|n| (n.end - n.start + JIFFY / 2) / JIFFY)
        .collect();
    assert_eq!(lengths, [10, 12, 6, 6]);
    assert!(notes(&show, 0).is_empty() && notes(&show, 2).is_empty());
}

/// A long note sways around its pitch, and the pulse width between its bounds.
#[test]
fn long_notes_and_widths_sway() {
    let source = format!(
        "{HEAD}static const unsigned char a[] = {{ 37, 40, 0, 0 }};
         static const struct tune_voice bow = {{ SNDPUL, 0x40, 0x00, 0xF0, 0, 0, 0, 14, 0x48 }};
         int main(void) {{
           tune_open(); tune_voice(1, &bow); tune_part(1, a); tune_start(2, 1);
           do sleep_tick(); while (!tune_tick());
           return 0; }}"
    );
    let image = Workshop::with_source(&source).build("").image();
    let mut show = Show::image(&image, EVENING, Disc::default());
    let (mut periods, mut widths) = (Vec::new(), Vec::new());
    while show.frame() {
        let [low, high] = [2, 3].map(|reg| show.load(SND_CTL + reg));
        periods.push(u16::from_le_bytes([low, high]));
        widths.push(show.load(SND_CTL + 1));
    }
    let still = periods[2];
    assert!(periods[1..14].iter().all(|&p| p == still), "{periods:?}");
    let (low, high) = (periods[1..].iter().min(), periods[1..].iter().max());
    let step = still >> 8;
    assert_eq!(
        (low, high),
        (Some(&(still - 2 * step)), Some(&(still + 2 * step)))
    );
    assert_eq!(
        (widths[1..].iter().min(), widths.iter().max()),
        (Some(&0x40), Some(&0x48))
    );
    assert!(widths.windows(2).skip(1).all(|w| w[0].abs_diff(w[1]) <= 1));
}

#[test]
fn a_tick_is_cheap() {
    let mut show = play(
        "static const unsigned char a[] = { 37, 1, 0, 0 };
         int main(void) { unsigned from, to; unsigned char i;
           for (i = 1; i < 4; ++i) { tune_voice(i, &plain); tune_part(i, a); }
           tune_start(4, 0);
           TMRPER = 65535u; TMRCTL = TMRRUN;
           for (i = 0; i < 100; ++i) tune_tick();
           TMRCTL = 0; tune_stop(); return 0; }",
    );
    let heard = notes(&show, 0);
    assert_eq!(heard.len(), 25, "0 rounds do not end");
    // Four ticks, with the call of each.
    let unit = heard[1].start - heard[0].start;
    assert!(unit < 4500, "{unit} cycles for 4 ticks");
    assert_eq!(show.load(SND_CTL) & 1, 0);
}

#[test]
fn an_interrupt_can_play() {
    let sum = |start: &str| {
        play(&format!(
            "static const unsigned char a[] = {{ 37, 2, 40, 1, 44, 3, 0, 0 }};
             static void music(void) {{ tune_tick(); }}
             int main(void) {{ unsigned i, sum = 0; int x[4];
               tune_voice(1, &plain); tune_part(1, a); tune_start(3, 0); {start}
               for (i = 1; i < 3000; ++i) {{ x[i & 3] = i * 7; sum += x[i & 3] / 3 + (i % 13); }}
               irq_stop(); tune_stop(); SNDPER3 = sum; return 0; }}"
        ))
    };
    let (mut calm, mut busy) = (sum(""), sum("irq_every(17050, music);"));
    for reg in [0x22, 0x23] {
        assert_eq!(calm.load(SND_CTL + reg), busy.load(SND_CTL + reg));
    }
    let heard = notes(&busy, 0);
    assert!(
        heard.len() > 20 && notes(&calm, 0).is_empty(),
        "{}",
        heard.len()
    );
    let first = heard[0].start;
    for (i, note) in heard.iter().enumerate() {
        let tick = (i / 3 * 18 + [0, 6, 9][i % 3]) as u64;
        assert!(
            (note.start - first).abs_diff(tick * JIFFY) < 200,
            "note {i}"
        );
    }
}
