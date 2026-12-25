//! The two builds of a program do the same (ADR 0123, ADR 0125).

use std::fs;
use std::sync::Mutex;
use std::thread;

use six_cc::Toolchain;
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

/// Given the same keys, both draw the same screen on every frame.
fn assert_same(name: &str, frames: u32, keys: fn(u32) -> u8) {
    let [mut host, mut own] = COMPILERS.map(|compiler| Show::built(compiler, name));
    for i in 0..frames {
        assert!(
            host.m.cpu.bus.text() == own.m.cpu.bus.text(),
            "{name}: text of frame {i}"
        );
        assert!(host.page() == own.page(), "{name}: hires page of frame {i}");
        assert_eq!(
            host.memory(0x28),
            own.memory(0x28),
            "{name}: mode of frame {i}"
        );
        for show in [&mut host, &mut own] {
            match keys(i) {
                0 => {}
                key => show.press(key),
            }
        }
        let goes_on = host.frame();
        assert_eq!(goes_on, own.frame(), "{name}: frame {i}");
        if !goes_on {
            return;
        }
    }
}

#[test]
fn snake_draws_the_same() {
    assert_same("snake.c", 120, snake);
}

/// It runs into the wall, whose noise is the last sound, and with either
/// compiler sounds the same.
#[test]
fn snake_is_heard() {
    let heard = COMPILERS.map(|compiler| {
        let mut show = Show::built(compiler, "snake.c");
        show.press(b'd');
        // It waits for a key when the game is over.
        while show.result.stop != Stop::Pause {
            show.step();
        }
        let noise = show.load(SND_CTL) == 0x81;
        let row: Vec<u8> = show.m.cpu.bus.text()[0x0400..0x0418].to_vec();
        assert!(row.windows(9).any(|w| w == b"GAME OVER"), "{row:?}");
        noise
    });
    assert_eq!(heard, [true, true]);
}

#[test]
fn clock_and_cplot_draw_the_same() {
    assert_same("clock.c", 4, |_| 0);
    assert_same("cplot.c", 12, |frame| if frame == 10 { b'q' } else { 0 });
}

#[test]
fn swarm_draws_the_same() {
    assert_same("swarm.c", 400, |frame| volley(frame, 400));
}

/// The Christmas scene from mcc shows what the one from cc65 does, frame for
/// frame, and loses no more than a tick in 50.
#[test]
fn xmas_draws_the_same() {
    let mut shows = COMPILERS.map(|compiler| Show::built(compiler, "xmas.c"));
    let starts = shows.each_mut().map(|show| {
        show.ready();
        show.cycles()
    });
    // The curtain, the train, its smoke and steam, and Santa.
    for i in 0..1500 {
        assert!(shows[0].page() == shows[1].page(), "frame {i} differs");
        shows.iter_mut().for_each(|show| show.frames(1));
    }
    let [host, own] = [0, 1].map(|i| shows[i].cycles() - starts[i]);
    assert!(
        own <= host + host / 50,
        "{own} cycles, where the cc65 build takes {host}"
    );
    let [_, own] = shows;
    own.quits();
}

/// What the three voices are told to play: control and period.
fn voices(show: &mut Show) -> [[u8; 3]; 3] {
    let voice = |n: u16| SND_CTL + n * u16::from(VOICE_STRIDE);
    [0, 1, 2].map(|n| [0, 2, 3].map(|reg| show.load(voice(n) + reg)))
}

/// carols from mcc plays the first song as the cc65 build does, tick for tick,
/// and is never a tick late.
#[test]
fn carols_plays_the_same() {
    let mut shows = COMPILERS.map(|compiler| Show::built(compiler, "carols.c"));
    let starts = shows.each_mut().map(|show| {
        show.ready();
        show.cycles()
    });
    let mut sounded = false;
    for tick in 0..60 * 45 {
        let [host, own] = shows.each_mut().map(voices);
        assert_eq!(host, own, "tick {tick}");
        sounded |= host[0][0] != 0;
        let [host, own] = [0, 1].map(|i| shows[i].cycles() - starts[i]);
        assert!(host.abs_diff(own) <= JIFFY, "tick {tick}: {host} and {own}");
        shows.iter_mut().for_each(|show| show.frames(1));
    }
    assert!(sounded, "no notes");
    Show::built(Compiler::Mcc, "carols.c").quits();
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

/// Every C example builds inside the machine with cpp, mcc and asm.
#[test]
fn every_example_builds_with_mcc() {
    let mut all: Vec<_> = ["examples", "examples/bin", "examples/mcc"]
        .iter()
        .flat_map(|dir| sources(dir))
        .collect();
    // It needs cc -overlay, which features/native-build.feature runs.
    all.retain(|name| *name != bin("mcc.c"));
    assert!(all.len() >= 28, "{} examples", all.len());
    let left = Mutex::new(all.into_iter());
    let workers = thread::available_parallelism().map_or(4, |n| n.get().div_ceil(2));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let next = left.lock().unwrap().next();
                    let Some(name) = next else { break };
                    println!("{name}: {} bytes", Compiler::Mcc.build(&name).len());
                }
            });
        }
    });
}

/// And with cc65, which reads nothing outside of examples/ but its headers.
#[test]
fn every_example_builds_with_cc65() {
    let toolchain = Toolchain {
        root: Some(repository().join("examples")),
        ..toolchain()
    };
    for name in ["examples", "examples/bin"]
        .iter()
        .flat_map(|dir| sources(dir))
    {
        let image = toolchain.compile(&repository().join(&name));
        assert!(
            matches!(image.as_deref(), Ok([0x00, 0x0a, _, ..])),
            "{name}: {image:?}"
        );
    }
}
