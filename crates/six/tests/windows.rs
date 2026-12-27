//! Runs with a window. Its operator types; the window itself is not there.
mod common;

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::time::Duration;

use common::*;
use six_computer::Computer;
use six_testroot::{Root, repository};
use six_window::Picture;

const LATCHED: usize = 0x27;

/// Draws a bitmap, sounds a tone, and never looks at a key.
const DEAF: &str = "* = $A000\n  LDA #$15\n  STA $0902\n  LDA #$09\n  STA $0903\n  LDA #$41\n  STA $0900\n\
    LDA #1\n  STA $28\n  BRK\nloop:\n  JMP loop\n";

fn run_file(world: &World, source: &str) -> Computer {
    let root = program(&format!("* = $A000\n{source}"));
    world.run(&[&at(&root, "p.asm")]).unwrap()
}

/// Boots the shell without the beep.
fn shell(world: &World, root: &Root, args: &[&str]) -> Computer {
    let boot = ["-nobeep", "-root", text(root.path())];
    world.run(&[args, &boot].concat()).unwrap()
}

#[test]
fn a_file_run_paints_the_window_and_not_the_terminal() {
    let world = World {
        in_tty: true,
        out_tty: true,
        ..World::windowed("")
    };
    run_file(&world, "LDA #$41\nJSR $FFD2\nBRK\nRTS\n");
    assert_eq!(world.output(), "");
    assert_eq!(world.desk().pages()[0][0].chars().next(), Some('A'));
    assert!(world.raw.get());
}

#[test]
fn keys_of_the_window_reach_the_program() {
    // Once without waiting and once waiting, with standard input at its end.
    let latched = run_file(&World::windowed(""), "BRK\nLDA $27\nRTS\n");
    assert_eq!(latched.cpu.core.a, 0);
    let world = World::windowed("1");
    let waited = run_file(&world, "LDA #$41\nJSR $FFD2\nJSR $FD0C\nRTS\n");
    assert_eq!(waited.cpu.core.a, 0x31);
    assert_eq!(world.desk().pages()[0][0].chars().next(), Some('A'));
    let polled = run_file(
        &World::windowed("1"),
        "loop:\nBRK\nLDA $27\nBPL loop\nRTS\n",
    );
    assert_eq!(polled.cpu.core.a, 0xb1);
    assert_eq!(polled.cpu.core.memory[LATCHED], 0xb1);
}

#[test]
fn the_first_file_names_the_window() {
    let returns = "* = $A000\nRTS\n";
    let root = Root::new(&[("orbits.b.asm", returns), ("extra.asm", "* = $B000\nRTS\n")]);
    let world = World::windowed("");
    let files = [at(&root, "orbits.b.asm"), at(&root, "extra.asm")];
    world.run(&[&files[0], &files[1]]).unwrap();
    let titles = world.desk().titles.lock().unwrap();
    assert_eq!(*titles, ["sixfiveohtwo - orbits.b"]);
}

#[test]
fn a_file_that_cannot_run_opens_no_window() {
    let world = World::windowed("");
    let root = program("  NOPE\n");
    assert!(world.run(&[&at(&root, "p.asm")]).is_err());
    assert_eq!(world.heard.borrow().opened, 0);
    assert!(world.desk().titles.lock().unwrap().is_empty());
}

#[test]
fn a_headless_run_opens_nothing() {
    let root = program(PRINT_A);
    let path = at(&root, "p.asm");
    for (args, env) in [(&["-headless", &path][..], ""), (&[&path], "1")] {
        let world = World {
            env: vec![("SIX_NO_WINDOW", env.into())],
            ..World::windowed("")
        };
        world.run(args).unwrap();
        assert_eq!(world.heard.borrow().opened, 0);
        assert!(world.desk().pages().is_empty() && world.output().starts_with('A'));
    }
}

#[test]
fn the_shell_edits_a_file_in_the_window() {
    let vi = fs::read_to_string(repository().join("examples/bin/vi.asm")).unwrap();
    let include = format!("\"{}/", text(&repository().join("include")));
    // An include that starts at the root would be read from there.
    let relative = "../".repeat(20) + &include[2..];
    let vi = vi.replace("\"../../include/", &format!("\"{relative}"));
    let root = Root::with_shell(&[("bin/vi.asm", vi.as_str()), ("w.asm", "NOP\n")]);
    let world = World {
        in_tty: true,
        ..World::windowed("vi w.asm\r\u{e}ORTS\u{1b}:wq\rexit\r")
    };
    shell(&world, &root, &["-build", "host"]);
    assert_eq!(world.output(), "");
    // The terminal is not used, so it stays as it is.
    assert!(!world.raw.get());
    assert_eq!(
        fs::read_to_string(root.join("w.asm")).unwrap(),
        "RTS\nNOP\n"
    );
    let pages = world.desk().pages();
    assert_eq!(pages[0][0], "/$");
    assert!(pages.iter().any(|page| page[0] == "NOP"));
}

#[test]
fn a_shell_program_draws_frames_and_names_the_window() {
    let source = "* = $A000\nloop:\n  INC $3000\n  BRK\n  LDA $27\n  BPL loop\n  RTS\n";
    let root = Root::with_shell(&[("frames.asm", source), ("bad.asm", "  NOPE\n")]);
    let world = World::windowed("./frames.asm\rx./bad.asm\rexit\r");
    let computer = shell(&world, &root, &["-build", "host"]);
    assert_ne!(computer.cpu.core.memory[0x3000], 0);
    let pages = world.desk().pages();
    assert!(
        pages.last().unwrap()[1].starts_with("/$"),
        "{:?}",
        pages.last()
    );
    let titles = world.desk().titles.lock().unwrap();
    assert_eq!(*titles, ["sixfiveohtwo", "sixfiveohtwo - frames"]);
}

#[test]
fn examples_draw_in_the_window() {
    let world = World::windowed("./life.asm\rx./orbits.asm\rxexit\r");
    let examples = repository().join("examples");
    let args = [
        "-nobeep",
        "-nosplash",
        "-build",
        "host",
        "-root",
        text(&examples),
    ];
    world.run(&args).unwrap();
    let board = |row: &String| row.contains('O') && row.contains('|');
    assert!(
        world
            .desk()
            .pages()
            .iter()
            .any(|page| page[1..].iter().any(board))
    );
    let pictures = world.desk().pictures.lock().unwrap();
    let bitmap = |picture: &std::sync::Arc<Picture>| match &**picture {
        Picture::Bitmap(image) => Some((image.width, image.height)),
        Picture::Text(_) => None,
    };
    assert!(
        pictures
            .iter()
            .filter_map(bitmap)
            .any(|size| size == (320, 200))
    );
}

#[test]
fn ctrl_c_in_the_window_stops_the_program_of_the_shell() {
    let after = "* = $A000\n  LDA #0\n  STA $28\n  INC $3000\n  RTS\n";
    let root = Root::with_shell(&[("deaf.asm", DEAF), ("after.asm", after)]);
    let world = World::windowed("./deaf.asm\r\u{3}./after.asm\rexit\r");
    let computer = shell(&world, &root, &["-build", "host"]);
    assert_eq!(computer.cpu.core.memory[0x3000], 1);
    let last = world.desk().pages().pop().unwrap();
    assert!(
        last.contains(&"./deaf.asm: interrupted".to_owned()),
        "{last:?}"
    );
}

/// A program that never looks at a key ends with its window, and its files are
/// complete.
#[test]
fn closing_the_window_ends_the_run() {
    let halts = "* = $A000\n  LDA #$E8\n  STA $0892\n  LDA #$03\n  STA $0893\n  LDA #1\n  STA $0890\n\
        STA $28\nlp:\n  STA $0896\n  JMP lp\n";
    for source in [DEAF, halts] {
        let root = Root::with_shell(&[("p.asm", source)]);
        let (path, sound) = (at(&root, "p.asm"), at(&root, "a.wav"));
        for (keys, args) in [
            ("\u{4}", &[path.as_str()][..]),
            (
                "./p.asm\r\u{4}",
                &["-build", "host", "-root", text(root.path())],
            ),
        ] {
            let world = World::windowed(keys);
            let computer = world
                .run(&[&["-nobeep", "-cycles", "100000000", "-wav", &sound], args].concat())
                .unwrap();
            assert!(computer.cpu.core.cycles < 100_000_000, "it ran on");
            assert_eq!(wav(&sound), world.heard.borrow().samples);
            assert_eq!(loud(&wav(&sound)) > 0, source == DEAF);
            assert!(world.heard.borrow().closed);
        }
    }
}

#[test]
fn a_window_run_is_heard() {
    let world = World::windowed("");
    let root = program(&format!("{TONE}  RTS\n"));
    world.run(&[&at(&root, "p.asm")]).unwrap();
    let heard = world.heard.borrow();
    assert!(heard.opened == 1 && heard.closed);
    tenths(loud(&heard.samples), 1);
}

/// The tone a program leaves on stops with it, however it ends. The next one
/// finds the device off.
#[test]
fn a_tone_stops_with_the_program() {
    for (end, keys) in [
        ("RTS\n", "./p.asm\r./q.asm\rexit\r"),
        (".byte $02\n", "./p.asm\r./q.asm\rexit\r"),
        (
            "LDA #1\nSTA $28\nloop:\nBRK\nJMP loop\n",
            "./p.asm\r\u{3}./q.asm\rexit\r",
        ),
    ] {
        let q = "* = $A000\n  LDA $0900\n  STA $3000\n  LDA #1\n  STA $3001\n  LDA #12\n  JSR $FCA8\n  RTS\n";
        let root = Root::with_shell(&[("p.asm", format!("{TONE}{end}")), ("q.asm", q.into())]);
        let world = World::windowed(keys);
        let computer = shell(&world, &root, &["-build", "host"]);
        assert_eq!(computer.cpu.core.memory[0x3000..0x3002], [0, 1], "{end}");
        let sound = loud(&world.heard.borrow().samples);
        // One that is interrupted sounds until then.
        if keys.contains('\u{3}') {
            assert!(sound > RATE_ / 11);
        } else {
            tenths(sound, 1);
        }
    }
}

#[test]
fn a_boot_beeps_unless_told_not_to() {
    let root = Root::with_shell::<&str>(&[]);
    for (args, want) in [(&[][..], 1), (&["-nobeep"], 0)] {
        let world = World::windowed("exit\r");
        let boot = ["-root", text(root.path())];
        world.run(&[args, &boot].concat()).unwrap();
        let sound = loud(&world.heard.borrow().samples);
        if want == 0 {
            assert_eq!(sound, 0);
        } else {
            tenths(sound, want);
        }
    }
}

#[test]
fn a_video_has_what_the_window_shows_and_the_speaker_plays() {
    let root = Root::with_shell(&[("p.asm", DEAF.replace("JMP loop", "RTS"))]);
    let path = at(&root, "p.asm");
    for (keys, args) in [
        ("", &[path.as_str()][..]),
        ("exit\r", &["-root", text(root.path())]),
    ] {
        let world = World::windowed(keys);
        world.run(&[&["-video", "a.mp4"], args].concat()).unwrap();
        let film = world.film.borrow();
        assert!(
            film.finished && film.shows.len() >= 2,
            "{}",
            film.shows.len()
        );
        assert_eq!(film.samples, world.heard.borrow().samples);
        assert!(!world.desk().pictures.lock().unwrap().is_empty());
    }
}

/// The startup screen runs once, before the first line, and only when the
/// shell boots in a window (ADR 0129).
#[test]
fn the_startup_screen() {
    let counts = "* = $A000\n  INC $3000\n  RTS\n";
    let look = "* = $A000\n  LDA $3000\n  STA $3001\n  RTS\n";
    for (file, args, window, want) in [
        ("bin/splash.asm", &[][..], true, 1),
        ("bin/splash.asm", &["-build", "native"], true, 1),
        ("bin/splash.asm", &["-nosplash"], true, 0),
        ("bin/other.asm", &[], true, 0),
        ("bin/splash/x", &[], true, 0),
        ("bin/splash.asm", &["-headless"], false, 0),
    ] {
        // The program that looks is an image, so that a native build needs no
        // tools.
        let root = Root::with_shell(&[(file, counts)]);
        let mut looks = six_computer::Computer::new();
        fs::write(root.join("look.src"), look).unwrap();
        six_load::file(&mut looks.cpu, &root.join("look.src")).unwrap();
        let mut body = vec![0x00, 0xa0];
        body.extend(&looks.cpu.core.memory[0xa000..0xa007]);
        fs::write(root.join("bin/look"), body).unwrap();
        let world = if window {
            World::windowed("look\rexit\r")
        } else {
            World::typing("look\nexit\n")
        };
        let computer = shell(&world, &root, args);
        let memory = &computer.cpu.core.memory;
        assert_eq!(memory[0x3000..0x3002], [want, want], "{file} {args:?}");
        let page = six_display::format_plain_page(computer.cpu.bus.text());
        assert!(!page.contains("not found"), "{page}");
    }
}

#[test]
fn the_monitor_has_no_startup_screen() {
    let world = World::windowed("X\r");
    world.run(&["-nobeep"]).unwrap();
    let pages = world.desk().pages();
    assert!(!pages.concat().concat().contains("splash"));
}

/// Shows a bitmap and ends when fire is held.
const WAIT_FIRE: &str = "* = $A000\n  LDA #1\n  STA $28\nloop:\n  BRK\n  LDA $08E0\n  BEQ loop\n\
    STA $0B00\n  LDA #0\n  STA $28\n  RTS\n";

#[test]
fn the_stick_of_the_window_reaches_the_program() {
    let keys = FIRE.to_string();
    let root = program(WAIT_FIRE);
    let world = World::windowed(&keys);
    let file = world.run(&[&at(&root, "p.asm")]).unwrap();
    assert_eq!(file.cpu.core.memory[0x0b00], 0x10);
    let root = Root::with_shell(&[("p.asm", WAIT_FIRE)]);
    let world = World::windowed(&format!("./p.asm\r{FIRE}exit\r"));
    let session = shell(&world, &root, &["-build", "host"]);
    assert_eq!(session.cpu.core.memory[0x0b00], 0x10);
}

/// A run that does not end fails its test, and leaves no process that waits.
#[test]
fn a_run_that_hangs_is_ended() {
    let impatient = |keys: &str| {
        let mut desk = Desk::typing(keys);
        desk.patience = Some(Duration::from_millis(300));
        World {
            desk: Some(Rc::new(desk)),
            ..World::default()
        }
    };
    let ended = |run: &dyn Fn()| {
        let err = catch_unwind(AssertUnwindSafe(run)).expect_err("it is late");
        assert_eq!(err.downcast_ref(), Some(&"the run did not end"));
    };
    let root = program(WAIT_FIRE);
    ended(&|| {
        let _ = impatient("").run(&[&at(&root, "p.asm")]);
    });
    // One in the shell, and a shell that waits for a key.
    let root = Root::with_shell(&[("p.asm", WAIT_FIRE)]);
    for keys in ["./p.asm\r", "", &format!("{FIRE}")] {
        ended(&|| {
            shell(&impatient(keys), &root, &["-build", "host"]);
        });
    }
}
