//! The game examples/bin/swarm.c, from both compilers.

use std::thread;

use six_computer::pad::{JOY_FIRE, JOY_LEFT};
use six_computer::{Computer, HostedOptions, KEY_LATCH};
use six_cpu::Stop;
use six_examples::*;

/// Two ticks of 1/60 s, the time the game gives each frame.
const FRAME: u64 = 2 * JIFFY;

// Things on the screen are told apart by palette row.
const ALIENS: [u8; 2] = [1, 4];
const SHIP: [u8; 2] = [5, 5];
const EXPLOSIONS: [u8; 2] = [6, 6];
const SHOT: [u8; 2] = [7, 7];

struct Swarm {
    m: Computer,
    done: bool,
    /// The cycles of the longest frame.
    most: u64,
    /// The frames since the ship was last seen.
    gone: u32,
}

/// Runs a check on both builds at once.
fn both(check: impl Fn(Swarm) + Sync) {
    thread::scope(|scope| {
        for compiler in COMPILERS {
            let check = &check;
            scope.spawn(move || check(Swarm::new(compiler)));
        }
    });
}

impl Swarm {
    fn new(compiler: Compiler) -> Self {
        let image = compiler.build(&bin("swarm.c"));
        let mut m = Computer::new().unwrap();
        let core = &mut m.cpu.core;
        core.memory[0x0a00..0x0a00 + image.len() - 2].copy_from_slice(&image[2..]);
        core.pc = 0x0700;
        let got = m.call(0x0a00, &mut HostedOptions::limit(5_000_000));
        assert_eq!(got.stop, Stop::Brk, "{compiler:?}");
        Swarm {
            m,
            done: false,
            most: 0,
            gone: 0,
        }
    }

    /// Gives the program a key, or none for 0, and runs it to its next frame.
    fn frame(&mut self, key: u8) {
        assert!(!self.done, "the program has ended");
        if key != 0 {
            self.m.cpu.core.memory[KEY_LATCH] = key | 0x80;
        }
        let mut from = None;
        loop {
            let mut options = HostedOptions {
                halts: true,
                ..HostedOptions::limit(5_000_000)
            };
            let stop = self.m.run_hosted(0x0700, &mut options).stop;
            let now = self.m.cpu.core.cycles;
            match stop {
                Stop::Halt => {
                    from = Some(now);
                    continue;
                }
                Stop::Brk => self.most = self.most.max(from.map_or(0, |from| now - from)),
                Stop::Rts => self.done = true,
                stop => panic!("{stop} at ${:04X}", self.m.cpu.core.pc),
            }
            break;
        }
        self.gone = if self.count(SHIP).0 > 0 {
            0
        } else {
            self.gone + 1
        };
    }

    /// Reports that the game is lost: a ship that is only hit is back sooner.
    fn over(&self) -> bool {
        self.gone > 60
    }

    fn page(&self) -> &[u8] {
        &self.m.cpu.bus.bank(2).unwrap()[..64000]
    }

    /// How many pixels are in some palette rows, and the leftmost column of
    /// them.
    fn count(&self, [low, high]: [u8; 2]) -> (usize, usize) {
        let (mut n, mut left) = (0, 320);
        for (i, b) in self.page().iter().enumerate() {
            if (low..=high).contains(&(b >> 4)) {
                n += 1;
                left = left.min(i % 320);
            }
        }
        (n, left)
    }

    fn score(&self) -> Vec<u8> {
        self.page()[..320 * 12].to_vec()
    }
}

#[test]
fn it_steers_and_shoots() {
    both(|mut s| {
        assert_eq!(s.m.cpu.core.memory[0x28], 1);
        s.frame(b'x'); // starts the game
        s.frame(0);
        let (ship, start) = s.count(SHIP);
        assert!(s.count(ALIENS).0 >= 1000 && ship > 0);
        s.frame(b'a');
        for _ in 0..5 {
            s.frame(0);
        }
        assert!(s.count(SHIP).1 < start, "it does not go left");
        s.frame(b's');
        let (_, still) = s.count(SHIP);
        s.frame(0);
        assert_eq!(s.count(SHIP).1, still);
        s.frame(b'd');
        s.frame(0);
        assert!(s.count(SHIP).1 > still, "it does not go right");
        let score = s.score();
        s.frame(b' ');
        assert!(s.count(SHOT).0 > 0);
        let hit = (0..200).any(|_| {
            s.frame(b' ');
            s.count(EXPLOSIONS).0 > 0 && s.score() != score
        });
        assert!(hit, "200 frames of shooting hit nothing");
        assert!(s.most <= FRAME, "a frame took {} cycles", s.most);
        s.frame(b'q');
        let memory = &s.m.cpu.core.memory;
        assert_eq!((s.done, memory[0x28], memory[KEY_LATCH]), (true, 0, 0));
    });
}

#[test]
fn the_stick_steers_while_it_is_held() {
    both(|mut s| {
        let pad = s.m.cpu.bus.pad();
        // The keys are typed until the game starts.
        assert!(!pad.only());
        s.frame(b' ');
        assert!(pad.only());
        s.frame(0);
        let (_, start) = s.count(SHIP);
        pad.press_stick(JOY_LEFT);
        for _ in 0..5 {
            s.frame(0);
        }
        let (_, left) = s.count(SHIP);
        assert!(left < start - 6, "it does not go left");
        pad.release_stick(JOY_LEFT);
        s.frame(0);
        let (_, still) = s.count(SHIP);
        s.frame(0);
        assert_eq!(s.count(SHIP).1, still);
        assert_eq!(s.count(SHOT).0, 0);
        // A tap between two frames fires.
        pad.press_stick(JOY_FIRE);
        pad.release_stick(JOY_FIRE);
        s.frame(0);
        s.frame(0);
        assert!(s.count(SHOT).0 > 0);
        assert!(s.most <= FRAME, "a frame took {} cycles", s.most);
        s.frame(b'q');
        assert!(s.done && !pad.only());
    });
}

#[test]
fn it_keeps_time() {
    both(|mut s| {
        s.frame(b'x');
        for _ in 0..5 {
            s.frame(0);
        }
        let start = s.m.cpu.core.cycles;
        for _ in 0..100 {
            s.frame(b' ');
        }
        let each = (s.m.cpu.core.cycles - start) / 100;
        assert!(each.abs_diff(FRAME) <= 500, "a frame lasts {each} cycles");
    });
}

/// Leaves the ship alone until the game is lost.
#[test]
fn it_ends_and_starts_again() {
    both(|mut s| {
        s.frame(b'x');
        let ends = (0..6000).any(|_| {
            s.frame(0);
            s.over()
        });
        assert!(ends && s.most <= FRAME, "a frame took {} cycles", s.most);
        s.frame(0);
        assert_eq!(s.count(SHIP).0, 0);
        s.frame(b'\r');
        s.frame(0);
        assert!(s.count(SHIP).0 > 0, "Return does not start a new game");
        s.frame(0x1b);
        assert!(s.done);
        assert_eq!((s.m.load(0x0900) | s.m.load(0x0890)) & 1, 0);
    });
}

/// Shoots everything: a cleared wave brings a new one.
#[test]
fn a_cleared_wave_brings_a_new_one() {
    both(|mut s| {
        s.frame(b'x');
        s.frame(0);
        let full = s.count(ALIENS).0;
        let mut least = full;
        for i in 0..6000 {
            let mut key = b' ';
            if i % 16 == 0 {
                // Follow the middle of the swarm.
                let aliens = s
                    .page()
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| matches!(*b >> 4, 1..=4));
                let (n, sum) = aliens.fold((0, 0), |(n, sum), (i, _)| (n + 1, sum + i % 320));
                key = if n > 0 && sum / n < s.count(SHIP).1 + 8 {
                    b'a'
                } else {
                    b'd'
                };
            }
            s.frame(key);
            let aliens = s.count(ALIENS).0;
            if least < full / 4 && aliens > full * 3 / 4 {
                return;
            }
            if aliens > 0 {
                least = least.min(aliens);
            }
            if s.over() {
                s.frame(b'\r');
                least = full;
            }
        }
        panic!("no wave was cleared; {least} of {full} alien pixels left at best");
    });
}
