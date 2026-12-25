//! Screenshots, sound and video.
mod common;

use std::fs::{self, File};
use std::io::BufReader;

use common::*;
use go65_testroot::{Root, repository};

/// Naps a second of 60 Hz ticks, then in one tick goes to bitmap mode, starts a
/// tone and presents the frame, and naps ten more ticks.
const BITMAP_AND_TONE: &str = "* = $A000
  LDA #$9A
  STA $0892
  LDA #$42
  STA $0893
  LDA #1
  STA $0890
  LDX #60
  JSR nap
  LDA #200
  STA $0902
  LDA #1
  STA $28
  LDA #$41
  STA $0900
  BRK
  LDX #10
  JSR nap
  RTS
nap:
  STA $0896
  STA $0891
  DEX
  BNE nap
  RTS
";

fn returning(source: &str) -> String {
    format!("{source}  RTS\n")
}

/// The size of a PNG file, and its pixels.
fn png(root: &Root, name: &str) -> (u32, u32, Vec<[u8; 4]>) {
    let file = BufReader::new(File::open(root.join(name)).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, pixels.as_chunks().0.to_vec())
}

fn colors(mut pixels: Vec<[u8; 4]>) -> usize {
    pixels.sort_unstable();
    pixels.dedup();
    pixels.len()
}

#[test]
fn a_screenshot_shows_the_page_or_the_bitmap() {
    for (source, height) in [(PRINT_A, 384), ("* = $A000\nLDA #1\nSTA $28\nRTS\n", 400)] {
        let root = program(source);
        World::default()
            .run(&[
                "-headless",
                "-screenshot",
                &at(&root, "s.png"),
                &at(&root, "p.asm"),
            ])
            .unwrap();
        let (width, got, pixels) = png(&root, "s.png");
        assert_eq!((width, got), (640, height));
        assert!(height == 400 || colors(pixels) >= 2);
    }
}

/// The picture has its colors multiplied by alpha, and a PNG file has not.
#[test]
fn a_screenshot_has_straight_colors() {
    let source = "* = $A000\nLDA #0\nSTA $26\nJSR $FFE7\nRTS\n";
    let root = program(source);
    let args = [
        "-headless",
        "-screenshot",
        &at(&root, "s.png"),
        &at(&root, "p.asm"),
    ];
    World::default().run(&args).unwrap();
    assert_eq!(png(&root, "s.png").2[0][3], 255);
    assert_eq!(go65::straight([100, 50, 0, 128]), [199, 99, 0, 128]);
    assert_eq!(go65::straight([1, 2, 3, 0]), [0; 4]);
    assert_eq!(go65::straight([1, 2, 3, 255]), [1, 2, 3, 255]);
}

#[test]
fn a_screenshot_comes_after_an_error_too() {
    // Without a BRK the loop runs out of the host's instruction limit.
    let root = program("* = $A000\nloop: JMP loop\n");
    let shot = at(&root, "s.png");
    let err = World::default()
        .run(&["-headless", "-screenshot", &shot, &at(&root, "p.asm")])
        .err();
    assert_eq!(err.unwrap(), "program stopped: limit");
    png(&root, "s.png");
    let bad = at(&root, "none/a.png");
    let root = program(PRINT_A);
    let err = World::default()
        .run(&["-headless", "-screenshot", &bad, &at(&root, "p.asm")])
        .err();
    assert_eq!(
        err.unwrap(),
        format!("-screenshot: open {bad}: no such file or directory")
    );
}

#[test]
fn a_headless_session_draws_text_that_can_be_seen() {
    let root = Root::with_shell(&[("a.txt", "hi\n")]);
    let shot = at(&root, "s.png");
    for (input, more) in [
        ("A00.A0F\n", &[][..]),
        ("cat a.txt\n", &["-root", text(root.path())]),
    ] {
        let world = World::typing(input);
        world
            .run(&[&["-headless", "-screenshot", &shot], more].concat())
            .unwrap();
        assert!(colors(png(&root, "s.png").2) == 2 && !world.output().is_empty());
    }
}

#[test]
fn sound_of_a_file_run() {
    let root = program(&returning(TONE));
    let [a, b, c] = ["a.wav", "b.wav", "c.wav"].map(|name| at(&root, name));
    for args in [&["-wav", &a][..], &["-wav", &b], &["-nobeep", "-wav", &c]] {
        World::default()
            .run(&[&["-headless"], args, &[&at(&root, "p.asm")]].concat())
            .unwrap();
    }
    tenths(loud(&wav(&a)), 1);
    assert_eq!(fs::read(&a).unwrap(), fs::read(b).unwrap());
    assert_eq!(fs::read(a).unwrap(), fs::read(c).unwrap());
}

#[test]
fn sound_of_an_endless_tone() {
    let root = program("* = $A000\nLDA #200\nSTA $0902\nLDA #$41\nSTA $0900\nspin:\nJMP spin\n");
    let path = at(&root, "a.wav");
    World::default()
        .run(&[
            "-headless",
            "-cycles",
            "1023000",
            "-wav",
            &path,
            &at(&root, "p.asm"),
        ])
        .unwrap();
    let got = wav(path);
    assert!(
        got.len() >= RATE_ && loud(&got) >= RATE_ - 100,
        "{} of {}",
        loud(&got),
        got.len()
    );
}

#[test]
fn a_program_that_only_sounds_is_not_paced() {
    let root = program("* = $A000\nLDX #0\nLDY #0\nlp:\nDEX\nBNE lp\nDEY\nBNE lp\nRTS\n");
    let world = World::default();
    world
        .run(&[
            "-headless",
            "-hz",
            "100000",
            "-wav",
            &at(&root, "a.wav"),
            &at(&root, "p.asm"),
        ])
        .unwrap();
    // It is once it ends.
    assert!(world.slept.get());
}

#[test]
fn sound_that_cannot_be_written_is_an_error() {
    let root = program("* = $A000\nRTS\n");
    let bad = at(&root, "no/a.wav");
    let err = World::default()
        .run(&["-headless", "-wav", &bad, &at(&root, "p.asm")])
        .err();
    assert_eq!(
        err.unwrap(),
        format!("-wav: open {bad}: no such file or directory")
    );
}

fn session_sound(input: &str, more: &[&str]) -> usize {
    let dir = Root::empty();
    let path = at(&dir, "a.wav");
    let world = World::typing(input);
    world
        .run(&[&["-headless", "-wav", &path], more].concat())
        .unwrap();
    loud(&wav(path))
}

/// The machine beeps once when it boots: not again for mon, and not before a
/// file run.
#[test]
fn a_session_beeps_once() {
    let root = Root::with_shell(&[("p.asm", returning(TONE))]);
    let path = text(root.path()).to_owned();
    tenths(session_sound("", &[]), 1);
    tenths(session_sound("exit\n", &["-root", &path]), 1);
    tenths(session_sound("mon\nX\nexit\n", &["-root", &path]), 1);
    assert_eq!(session_sound("X\n", &["-nobeep"]), 0);
    assert_eq!(session_sound("exit\n", &["-nobeep", "-root", &path]), 0);
    tenths(
        session_sound("./p.asm\nexit\n", &["-nobeep", "-root", &path]),
        1,
    );
    assert_eq!(
        session_sound("", &[&at(&program("* = $A000\nRTS\n"), "p.asm")]),
        0
    );
}

/// The tone a program leaves on is heard to its end and then stops, whether it
/// returns, crashes, or was run by the monitor's GO.
#[test]
fn a_tone_stops_when_the_program_does() {
    let silent = "* = $A000\n  LDA $0900\n  STA $3000\n  LDA #12\n  JSR $FCA8\n  RTS\n";
    for end in ["  RTS\n", "  .byte $02\n"] {
        let root = Root::with_shell(&[("p.asm", format!("{TONE}{end}")), ("q.asm", silent.into())]);
        tenths(
            session_sound("./p.asm\n./q.asm\nexit\n", &["-root", text(root.path())]),
            2,
        );
    }
    let go = "0A00: A9 15 8D 02 09 A9 09 8D 03 09 A9 41 8D 00 09 A9 06 20 A8 FC 60\n0A00G\n0900\n";
    tenths(session_sound(go, &[]), 2);
}

/// examples/beep.asm plays A4, C sharp 5 and E5 for a quarter second each.
#[test]
fn the_beep_example_plays_its_notes() {
    let dir = Root::empty();
    let path = at(&dir, "a.wav");
    let beep = repository().join("examples/beep.asm");
    World::default()
        .run(&["-headless", "-wav", &path, text(&beep)])
        .unwrap();
    let got = wav(path);
    let n = loud(&got);
    assert!(
        (RATE_ * 74 / 100..RATE_ * 77 / 100).contains(&n),
        "{n} loud samples"
    );
    assert_eq!(got.last(), Some(&0), "the last note is cut off");
    let start = got.iter().position(|&v| v != 0).unwrap();
    let quarter = RATE_ / 4;
    for (i, hz) in [440, 554, 659].into_iter().enumerate() {
        // The waves of the middle fifth of a second.
        let note = &got[start + i * quarter + quarter / 10..][..quarter * 8 / 10];
        let waves = note.windows(2).filter(|w| w[0] <= 0 && w[1] > 0).count();
        assert!(
            (waves * 5).abs_diff(hz) <= 6,
            "note {i} is about {} Hz",
            waves * 5
        );
    }
}

#[test]
fn video_keeps_picture_and_sound_in_step() {
    let root = program(BITMAP_AND_TONE);
    let films = [(); 2].map(|()| {
        let world = World::default();
        world
            .run(&["-headless", "-video", "a.mp4", &at(&root, "p.asm")])
            .unwrap();
        world.film.borrow().clone()
    });
    assert_eq!(films[0], films[1]);
    let film = &films[0];
    assert!(film.finished);
    let picture = film.shows.iter().find(|s| s.height == 400).unwrap().at;
    let tone = film.samples.iter().position(|&v| v != 0).unwrap();
    assert!(tone.abs_diff(RATE_) < RATE_ / 50, "tone at sample {tone}");
    assert!(
        picture.abs_diff(tone) <= 735,
        "picture at {picture}, tone at {tone}"
    );
}

#[test]
fn video_of_a_session() {
    let root = Root::with_shell(&[("p.asm", BITMAP_AND_TONE)]);
    let world = World::typing("./p.asm\n");
    let path = at(&root, "a.wav");
    world
        .run(&[
            "-headless",
            "-video",
            "a.mp4",
            "-wav",
            &path,
            "-cycles",
            "10000000",
            "-root",
            text(root.path()),
        ])
        .unwrap();
    let film = world.film.borrow();
    let mut heights: Vec<_> = film.shows.iter().map(|s| s.height).collect();
    heights.dedup();
    // The shell goes back to text when the program returns.
    assert_eq!(heights, [384, 400, 384]);
    assert!(film.finished && wav(path) == film.samples);
}

#[test]
fn video_draws_only_changes() {
    for (source, shows) in [
        // The first screen and the last.
        ("* = $A000\nlp:\nBRK\nJMP lp\n", 2),
        // Memory-manager writes change the picture without a store to it.
        (
            "* = $A000\nBRK\nLDA #$17\nSTA $26\nJSR $FFE7\nBRK\nRTS\n",
            3,
        ),
    ] {
        let world = World::default();
        world
            .run(&[
                "-headless",
                "-cycles",
                "500000",
                "-video",
                "a.mp4",
                &at(&program(source), "p.asm"),
            ])
            .unwrap();
        assert_eq!(world.film.borrow().shows.len(), shows);
    }
}

#[test]
fn video_errors() {
    let root = program(&returning(TONE));
    let (path, sound) = (at(&root, "p.asm"), at(&root, "a.wav"));
    let world = World::default();
    let mut system = world.system();
    system.create_movie = Box::new(|_| Err("needs ffmpeg".into()));
    let launch = parse(&["-headless", "-video", "a.mp4", "-wav", &sound, &path])
        .unwrap()
        .unwrap();
    assert_eq!(launch.run(system).err().unwrap(), "-video: needs ffmpeg");
    assert!(!root.exists("a.wav"), "the run went on");

    // The program's own error comes first, and the video is still finished.
    let bad = program("* = $A000\nLDA #1\nSTA $93\nJMP $F7F0\n");
    for (path, want) in [
        (path, "-video: disk full"),
        (at(&bad, "p.asm"), "program stopped: pause"),
    ] {
        let world = World::default();
        world.film.borrow_mut().failure = Some("disk full".into());
        let err = world.run(&["-headless", "-video", "a.mp4", &path]).err();
        assert_eq!(err.unwrap(), want);
        assert!(world.film.borrow().finished);
    }

    // Nothing ran, so there is nothing to keep.
    let wrong = program("ZZZ\n");
    let (none, bad) = (at(&root, "no/a.wav"), at(&wrong, "p.asm"));
    for args in [&[&bad[..]][..], &["-wav", &none, "x.asm"]] {
        let world = World::default();
        assert!(
            world
                .run(&[&["-headless", "-video", "a.mp4"], args].concat())
                .is_err()
        );
        let film = world.film.borrow();
        assert!(
            film.gone && !film.finished && film.shows.is_empty(),
            "{args:?}"
        );
    }
}

#[test]
fn only_a_headless_video_is_not_paced() {
    let root = program(BITMAP_AND_TONE);
    let path = at(&root, "p.asm");
    let (headless, video) = (&["-headless"][..], &["-video", "a.mp4"][..]);
    for (args, in_tty, paced) in [
        ([headless, video], false, false),
        ([headless, video], true, true),
        ([headless, &[]], false, true),
        ([&[], video], false, true),
    ] {
        let world = World {
            in_tty,
            ..World::windowed("")
        };
        world.run(&[&args.concat()[..], &[&path]].concat()).unwrap();
        assert_eq!(world.slept.get(), paced, "{args:?}, terminal {in_tty}");
        assert_eq!(world.heard.borrow().opened, usize::from(args[0].is_empty()));
    }
}
