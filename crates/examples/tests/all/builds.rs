//! The C examples build, and do what they are known to do.

use std::fs;
use std::sync::Mutex;
use std::thread;

use six_computer::sound::SND_CTL;
use six_cpu::Stop;
use six_examples::*;
use six_sound::VOICE_STRIDE;

/// Starts a game and shoots, first left and then right.
fn volley(frame: u32, frames: u32) -> u8 {
    match frame {
        1 => b'x',
        10 | 150 => b'a',
        60 | 260 => b'd',
        _ if frame == frames - 2 => b'q',
        2.. if frame < frames - 2 => b' ',
        _ => 0,
    }
}

fn snake(frame: u32) -> u8 {
    match frame {
        2 | 76 => b'd',
        20 => b's',
        32 => b'a',
        60 => b'w',
        118 => b'q',
        _ => 0,
    }
}

/// FNV-1a, to compare long runs with recorded ones.
struct Digest(u64);

impl Digest {
    fn new() -> Self {
        Digest(0xcbf2_9ce4_8422_2325)
    }

    fn add(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// Given these keys, a program draws the screens it is known to draw. The
/// digests are of the builds from cc65 and from mcc, which drew the same on
/// every frame when cc65 left (ADR 0159). After a wanted change of a program,
/// look at it and take the number that the test prints.
fn assert_draws(name: &str, frames: u32, keys: fn(u32) -> u8, want: u64) {
    let mut show = Show::new(name);
    let mut seen = Digest::new();
    for i in 0..frames {
        seen.add(&show.m.cpu.bus.text()[..]);
        seen.add(show.page());
        seen.add(&[show.memory(0x28)]);
        match keys(i) {
            0 => {}
            key => show.press(key),
        }
        if !show.frame() {
            break;
        }
    }
    assert_eq!(
        seen.0, want,
        "{name} draws something else: {:#018x}",
        seen.0
    );
}

#[test]
fn snake_draws_what_it_did() {
    assert_draws("snake.c", 120, snake, 0x0dda_3d35_065a_67e7);
}

/// It runs into the wall, whose noise is the last sound.
#[test]
fn snake_is_heard() {
    let mut show = Show::new("snake.c");
    show.press(b'd');
    // It waits for a key when the game is over.
    while show.result.stop != Stop::Pause {
        show.step();
    }
    assert_eq!(show.load(SND_CTL), 0x81);
    let row: Vec<u8> = show.m.cpu.bus.text()[0x0400..0x0418].to_vec();
    assert!(row.windows(9).any(|w| w == b"GAME OVER"), "{row:?}");
}

#[test]
fn clock_and_cplot_draw_what_they_did() {
    assert_draws("clock.c", 4, |_| 0, 0xd86a_732c_b673_c6c5);
    assert_draws(
        "cplot.c",
        12,
        |frame| if frame == 10 { b'q' } else { 0 },
        0x05b8_66ab_04a7_33b4,
    );
}

#[test]
fn swarm_draws_what_it_did() {
    assert_draws(
        "swarm.c",
        400,
        |frame| volley(frame, 400),
        0x97cb_63a7_646d_d002,
    );
}

/// The Christmas scene shows what it is known to show, frame for frame, and
/// loses no more than a tick in 50. A pass that is late leaves out a star, so
/// the number changes with the speed of the code. Without that rule the frames of
/// ADR 0203 were the same as before it.
#[test]
fn xmas_draws_what_it_did() {
    let mut show = Show::new("xmas.c");
    show.ready();
    let start = show.cycles();
    let mut seen = Digest::new();
    // The curtain, the train, its smoke and steam, and Santa.
    for _ in 0..1500 {
        seen.add(show.page());
        show.frames(1);
    }
    let took = show.cycles() - start;
    let known = 25_578_399; // of the build from cc65
    assert!(took <= known + known / 50, "it takes {took} cycles");
    assert_eq!(
        seen.0, 0x5987_5c32_0f8b_6332,
        "xmas draws something else: {:#018x}",
        seen.0
    );
    show.quits();
}

/// While it plays, hardly any passes take so long that a tick is lost.
#[test]
fn xmas_keeps_up_with_its_music() {
    let mut show = Show::new("xmas.c");
    show.ready();
    show.frames(7200);
    let start = show.cycles();
    show.frames(7200);
    let ticks = (show.cycles() - start) / JIFFY;
    assert!(ticks <= 7202, "7200 frames take {ticks} ticks");
}

/// What the three voices are told to play: control and period.
fn voices(show: &mut Show) -> [[u8; 3]; 3] {
    let voice = |n: u16| SND_CTL + n * u16::from(VOICE_STRIDE);
    [0, 1, 2].map(|n| [0, 2, 3].map(|reg| show.load(voice(n) + reg)))
}

/// carols plays the first song as it is known to, tick for tick.
#[test]
fn carols_plays_what_it_did() {
    let mut show = Show::new("carols.c");
    show.ready();
    let start = show.cycles();
    let mut heard = Digest::new();
    let mut sounded = false;
    for _ in 0..60 * 45 {
        let now = voices(&mut show);
        sounded |= now[0][0] != 0;
        heard.add(&now.concat());
        show.frames(1);
    }
    let took = show.cycles() - start;
    assert!(took.abs_diff(46_100_273) <= JIFFY, "it takes {took} cycles");
    assert!(sounded, "no notes");
    assert_eq!(
        heard.0, 0xb711_5541_d765_0901,
        "carols plays something else: {:#018x}",
        heard.0
    );
    Show::new("carols.c").quits();
}

/// The C sources of a directory of the repository.
fn sources(dir: &str) -> Vec<String> {
    let files = fs::read_dir(repository().join(dir)).unwrap();
    let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
    let sources: Vec<_> = names
        .filter(|name| name.ends_with(".c"))
        .map(|name| format!("{dir}/{name}"))
        .collect();
    assert!(!sources.is_empty(), "{dir}");
    sources
}

/// Every C example builds with cpp, mcc and asm.
#[test]
fn every_example_builds_with_mcc() {
    let mut all: Vec<_> = ["examples", "examples/bin", "examples/mcc"]
        .iter()
        .flat_map(|dir| sources(dir))
        .collect();
    // They need -overlay; tools.rs builds them.
    all.retain(|name| ![bin("mcc.c"), bin("mcg65.c")].contains(name));
    assert!(all.len() >= 28, "{} examples", all.len());
    let left = Mutex::new(all.into_iter());
    let workers = thread::available_parallelism().map_or(4, |n| n.get().div_ceil(2));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let next = left.lock().unwrap().next();
                    let Some(name) = next else { break };
                    println!("{name}: {} bytes", image(&name).len());
                }
            });
        }
    });
}
