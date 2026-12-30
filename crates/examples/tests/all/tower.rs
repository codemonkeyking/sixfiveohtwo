//! tower: what a person sees of a railroad, and what goes out to it. Its rules have
//! tests in C, in examples/test/tower_test.c, and the packets have theirs in
//! crates/dcc and crates/computer.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::rc::Rc;

use six_computer::serial::Line;
use six_dcc::{STOP, format, turnout};
use six_examples::*;

/// The track.
#[derive(Default)]
struct Track {
    says: VecDeque<u8>,
    got: String,
    gone: bool,
    /// It gives back each byte, as a LocoNet does.
    echoes: bool,
    /// What it answers to a packet, both as lines of text.
    answers: Vec<(String, String)>,
}

#[derive(Clone, Default)]
struct Rail(Rc<RefCell<Track>>);

impl Rail {
    fn say(&self, packet: &[u8]) {
        self.0.borrow_mut().says.extend(format(packet).bytes());
    }

    fn throws(&self, number: u16) {
        self.say(&turnout(number, false, true).unwrap());
    }

    fn closes(&self, number: u16) {
        self.say(&turnout(number, true, true).unwrap());
    }

    fn got(&self) -> Vec<String> {
        self.0.borrow().got.lines().map(str::to_owned).collect()
    }
}

impl Line for Rail {
    fn send(&mut self, b: u8, _: bool) {
        let track = &mut *self.0.borrow_mut();
        track.got.push(b.into());
        if track.echoes {
            track.says.push_back(b);
        }
        for (packet, answer) in &track.answers {
            if b == b'\n' && track.got.ends_with(packet.as_str()) {
                track.says.extend(answer.bytes());
            }
        }
    }

    fn receive(&mut self, _: bool) -> Option<u8> {
        self.0.borrow_mut().says.pop_front()
    }

    fn connected(&mut self) -> bool {
        !self.0.borrow().gone
    }

    fn has_room(&mut self) -> bool {
        true
    }
}

const IDLE: [u8; 3] = [0xff, 0x00, 0xff];
const ENGINE: [u8; 3] = [0x03, 0x74, 0x77];
const RULES: &str = "/tower/yard";

/// The bytes on the line for a turnout.
fn sent(number: u16, closed: bool, on: bool) -> String {
    format(&turnout(number, closed, on).unwrap())
        .trim_end()
        .to_owned()
}

fn stop() -> String {
    format(&STOP).trim_end().to_owned()
}

/// tower with these options and rules, and the track that it watches.
fn tower(options: &str, rules: &str) -> (Show, Rail) {
    begin(options, rules, Rail::default(), Show::on_track)
}

/// The same with a LocoNet.
fn tower_on_loconet(options: &str, rules: &str) -> (Show, Rail) {
    let rail = Rail::default();
    rail.0.borrow_mut().echoes = true;
    begin(options, rules, rail, Show::on_loconet)
}

type Launch = fn(&[u8], Disc, &str, Box<dyn Line>) -> Show;

fn begin(options: &str, rules: &str, rail: Rail, launch: Launch) -> (Show, Rail) {
    let mut disc = Disc::default();
    let saves = disc.saves.as_mut().unwrap();
    saves.insert(RULES.into(), rules.as_bytes().to_vec());
    let image = image(&bin("tower.c"));
    let args = format!("{options}{RULES}");
    let mut s = launch(&image, disc, &args, Box::new(rail.clone()));
    s.ready();
    wait(&mut s, 12);
    (s, rail)
}

/// Lets the program run for so many jiffies, or a pass more.
fn wait(s: &mut Show, jiffies: u64) {
    let end = s.cycles() + jiffies * JIFFY;
    while s.cycles() < end {
        s.frames(1);
    }
}

fn press(s: &mut Show, key: u8) {
    s.press(key);
    wait(s, 12);
}

fn page(s: &Show) -> String {
    let text = s.text();
    let rows = (0..24).map(|y| text[y * 80..(y + 1) * 80].trim_end().to_owned() + "\n");
    rows.collect()
}

#[track_caller]
fn shows(s: &Show, what: &str) {
    assert!(page(s).contains(what), "no {what:?} on\n{}", page(s));
}

#[track_caller]
fn lacks(s: &Show, what: &str) {
    assert!(!page(s).contains(what), "{what:?} on\n{}", page(s));
}

#[test]
fn turnouts_are_on_the_page() {
    let (mut s, rail) = tower("", "");
    shows(&s, "no rules");
    shows(&s, "only watches");
    rail.throws(12);
    rail.closes(2040);
    rail.say(&STOP);
    wait(&mut s, 30);
    shows(&s, " 12    thrown\n 2040  closed\n");
    shows(
        &s,
        "           turnout 2040 closed\n           stop of all engines\n",
    );
    rail.closes(12);
    wait(&mut s, 30);
    shows(&s, " 12    closed\n 2040  closed\n");
    shows(&s, "errors 0");
}

#[test]
fn power_is_there_while_packets_come() {
    let (mut s, rail) = tower("", "when power off then show \"Dark\"\n");
    shows(&s, "power ?");
    rail.say(&IDLE);
    wait(&mut s, 10);
    shows(&s, "power on");
    for _ in 0..6 {
        rail.say(&ENGINE);
        wait(&mut s, 30);
    }
    shows(&s, "power on");
    lacks(&s, "Dark");
    // Engines are not shown, and set nothing off.
    assert_eq!(page(&s).lines().filter(|l| l.contains("engine")).count(), 0);
    wait(&mut s, 80);
    shows(&s, "power off");
    shows(&s, "Dark");
}

#[test]
fn errors_are_counted() {
    let (mut s, rail) = tower("", "");
    rail.say(&[0x83, 0xfe, 0x7c]);
    rail.0.borrow_mut().says.extend(*b"what\n");
    wait(&mut s, 10);
    shows(&s, "errors 2");
}

#[test]
fn more_turnouts_than_places() {
    let (mut s, rail) = tower("", "");
    for number in 101..=133 {
        rail.throws(number);
    }
    wait(&mut s, 400);
    lacks(&s, " 101   thrown");
    for number in 102..=133 {
        shows(&s, &format!("{number}   thrown"));
    }
    // It has the place of the first one, and the events are the last seven.
    shows(&s, " 133   thrown       109   thrown");
    shows(&s, "EVENTS\n           turnout 127 thrown\n");
}

#[test]
fn a_rule_sends() {
    let rules = "when turnout 12 thrown then turnout 13 closed\n\
        when turnout 12 thrown then show \"Branch line\"\nwhen turnout 12 thrown then stop after 1\n";
    let (mut s, rail) = tower("-s ", rules);
    shows(&s, "3 rules");
    shows(&s, "sends");
    rail.throws(12);
    wait(&mut s, 30);
    assert_eq!(rail.got(), [sent(13, true, true), sent(13, true, false)]);
    shows(&s, " 12    thrown\n 13    closed\n");
    shows(&s, "sent      turnout 13 closed");
    shows(&s, "Branch line");
    wait(&mut s, 60);
    assert_eq!(rail.got()[2..], [stop()]);
}

#[test]
fn the_output_of_a_turnout_is_on_for_a_tenth_of_a_second() {
    let (mut s, rail) = tower("-s ", "when turnout 1 thrown then turnout 13 closed\n");
    rail.throws(1);
    let mut sent = |n: usize| {
        while rail.got().len() < n {
            s.frames(1);
        }
        s.cycles()
    };
    let time = (sent(1), sent(2));
    let jiffies = (time.1 - time.0) / JIFFY;
    assert!((6..=10).contains(&jiffies), "{jiffies}");
}

#[test]
fn without_s_nothing_goes_out() {
    let rules = "when turnout 12 thrown then turnout 13 closed\nwhen turnout 12 thrown then stop\n";
    let (mut s, rail) = tower("", rules);
    rail.throws(12);
    wait(&mut s, 30);
    shows(
        &s,
        "not sent  turnout 13 closed\n not sent  stop of all engines\n",
    );
    lacks(&s, " 13    closed");
    press(&mut s, b' ');
    shows(&s, "stopped");
    press(&mut s, b'g');
    s.press(b'q');
    s.finish();
    assert!(rail.got().is_empty());
}

#[test]
fn a_railroad_that_answers_back() {
    let rules = "when turnout 5 thrown then turnout 13 closed\n\
        when turnout 5 closed then turnout 13 thrown\n";
    let (mut s, rail) = tower("-s ", rules);
    let line = |number, closed| sent(number, closed, true) + "\n";
    rail.0.borrow_mut().answers = vec![
        (line(13, true), line(5, true)),
        (line(13, false), line(5, false)),
    ];
    rail.throws(5);
    wait(&mut s, 900);
    let closes = rail
        .got()
        .iter()
        .filter(|p| **p == sent(13, true, true))
        .count();
    assert_eq!(closes, 8, "{:?}", rail.got());
    shows(&s, "2 rules, 2 off");
    shows(&s, "as it goes in a circle");
}

#[test]
fn space_stops_everything() {
    let rules = "when turnout 1 thrown then turnout 13 closed\n\
        when turnout 1 thrown then turnout 14 closed after 1\nwhen turnout 2 thrown then stop\n";
    let (mut s, rail) = tower("-s ", rules);
    rail.throws(1);
    while rail.got().is_empty() {
        s.frames(1);
    }
    s.press(b' ');
    wait(&mut s, 100);
    let want = [sent(13, true, true), stop(), sent(13, true, false)];
    assert_eq!(rail.got(), want);
    shows(&s, "stopped");
    rail.throws(2);
    wait(&mut s, 30);
    press(&mut s, b'g');
    assert_eq!(rail.got(), want);
    lacks(&s, "stopped");
    rail.closes(2);
    rail.throws(2);
    wait(&mut s, 30);
    assert_eq!(rail.got()[3..], [stop()]);
}

#[test]
fn space_in_the_middle_of_a_burst() {
    let (mut s, rail) = tower("-s ", "");
    for n in 0..2000 {
        rail.say(&turnout(n % 40 + 1, n / 40 % 2 == 0, true).unwrap());
    }
    s.frames(2);
    let start = s.cycles();
    s.press(b' ');
    while rail.got().is_empty() {
        s.frames(1);
    }
    let jiffies = (s.cycles() - start) / JIFFY;
    assert!(jiffies < 20, "{jiffies}");
    assert!(!rail.0.borrow().says.is_empty());
    // And all of it is heard.
    let start = s.cycles();
    while !rail.0.borrow().says.is_empty() {
        s.frames(1);
    }
    println!("{} cycles an event", (s.cycles() - start) / 2000);
}

#[test]
fn q_switches_an_output_off() {
    let (mut s, rail) = tower("-s ", "when turnout 1 thrown then turnout 13 closed\n");
    rail.throws(1);
    while rail.got().is_empty() {
        s.frames(1);
    }
    s.press(b'q');
    s.finish();
    assert_eq!(rail.got(), [sent(13, true, true), sent(13, true, false)]);
    assert!(s.text().trim().is_empty());
    s.left_the_shell_alone();
}

#[test]
fn nobody_is_there() {
    let (mut s, rail) = tower("-s ", "when power off then turnout 13 closed\n");
    lacks(&s, "nobody there");
    rail.0.borrow_mut().gone = true;
    wait(&mut s, 80);
    shows(&s, "nobody there");
    shows(&s, "refused   turnout 13 closed");
    lacks(&s, " 13    closed");
    rail.0.borrow_mut().gone = false;
    rail.throws(12);
    wait(&mut s, 30);
    lacks(&s, "nobody there");
    shows(&s, " 12    thrown");
}

#[test]
fn the_rules_in_the_documents_are_rules() {
    let text = fs::read_to_string(repository().join("docs/c.md")).unwrap();
    let rules: Vec<_> = text.lines().filter(|l| l.starts_with("when ")).collect();
    let (s, _) = tower("", &rules.join("\n"));
    assert_eq!(rules.len(), 6);
    shows(&s, "6 rules");
}

/// The bytes that a LocoNet got.
fn bytes(rail: &Rail) -> Vec<u8> {
    rail.0.borrow().got.chars().map(|c| c as u8).collect()
}

fn brings(rail: &Rail, bytes: &[u8]) {
    rail.0.borrow_mut().says.extend(bytes);
}

const THROWS_12: [u8; 4] = [0xb0, 0x0b, 0x10, 0x54];

#[test]
fn a_loconet_tells_of_the_power_and_may_be_silent() {
    let (mut s, rail) = tower_on_loconet("", "when power off then show \"Dark\"\n");
    shows(&s, "power ?");
    brings(&rail, &[0x83, 0x7c]);
    brings(&rail, &THROWS_12);
    wait(&mut s, 200);
    shows(&s, "power on");
    shows(&s, "           power on\n           turnout 12 thrown\n");
    shows(&s, " 12    thrown");
    lacks(&s, "Dark");
    brings(&rail, &[0x82, 0x7d]);
    wait(&mut s, 30);
    shows(&s, "power off");
    shows(&s, "Dark");
    assert!(bytes(&rail).is_empty());
}

#[test]
fn a_rule_sends_to_a_loconet() {
    // Its own echoes would set these off again and again.
    let rules = "when turnout 12 thrown then turnout 13 closed\n\
        when turnout 13 closed then turnout 12 thrown\n\
        when turnout 12 thrown then turnout 14 thrown\n";
    let (mut s, rail) = tower_on_loconet("-s ", rules);
    brings(&rail, &THROWS_12);
    wait(&mut s, 60);
    let closes_13 = [0xb0, 0x0c, 0x30, 0x73];
    let throws_14 = [0xb0, 0x0d, 0x10, 0x52];
    let off = [[0xb0, 0x0c, 0x20, 0x63], [0xb0, 0x0d, 0x00, 0x42]];
    let want = [closes_13, throws_14, off[0], off[1]].concat();
    assert_eq!(bytes(&rail), want);
    shows(&s, " 12    thrown\n 13    closed\n 14    thrown\n");
    s.press(b' ');
    wait(&mut s, 12);
    assert_eq!(bytes(&rail)[want.len()..], [0x85, 0x7a]);
    // The echo of the stop is not shown as one from elsewhere.
    assert_eq!(page(&s).matches("stop of all engines").count(), 1);
}

#[test]
fn q_leaves_no_output_on_at_a_loconet() {
    let (mut s, rail) = tower_on_loconet("-s ", "when turnout 12 thrown then turnout 13 closed\n");
    // The echoes do not come.
    rail.0.borrow_mut().echoes = false;
    brings(&rail, &THROWS_12);
    while bytes(&rail).is_empty() {
        s.frames(1);
    }
    s.press(b'q');
    s.finish();
    let both = [[0xb0, 0x0c, 0x30, 0x73], [0xb0, 0x0c, 0x20, 0x63]].concat();
    assert_eq!(bytes(&rail), both);
}
