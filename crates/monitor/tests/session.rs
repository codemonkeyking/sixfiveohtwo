//! What the host does with keys, stops, screens, hooks and requests.

mod common;

use std::cell::{Cell, RefCell};
use std::io::{Cursor, Write, pipe};
use std::rc::Rc;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use common::*;
use six_computer::Computer;
use six_computer::filedev::*;
use six_computer::pad::{JOY_FIRE, JOY_HIT, JOY_STK};
use six_computer::timer::TMR_CTL;
use six_keyboard::Try;
use six_monitor::*;
use six_testroot::Root;

#[test]
fn a_session_waits_until_its_input_ends() {
    let (reader, writer) = pipe().unwrap();
    let (done, ended) = channel();
    thread::spawn(move || {
        let out = output();
        let h = start(
            Computer::new().unwrap(),
            reader,
            out.clone(),
            Options::default(),
        );
        done.send((text_of(&out), h.closed())).unwrap();
    });
    assert!(ended.recv_timeout(Duration::from_millis(150)).is_err());
    drop(writer);
    let (out, closed) = ended.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(out.contains('*') && !closed, "{out:?}");
}

/// Runs keys through a window session.
fn window(keys: &str, mut options: Options) -> Computer {
    options.keyboard = typed(keys);
    start_window(Computer::new().unwrap(), options).computer
}

fn rows(computer: &Computer) -> [String; 4] {
    [0, 1, 2, 3].map(|r| row(computer, r))
}

#[test]
fn a_window_shows_errors_and_corrections() {
    let got = rows(&window("zz\r", Options::default()));
    assert_eq!(got, ["* zz", "invalid command: zz", "*", ""]);
    let got = rows(&window("10X\x7f\r", Options::default()));
    assert!(
        got[0] == "* 10" && got[1].starts_with("$0010:") && got[2] == "*",
        "{got:?}"
    );
}

#[test]
fn a_terminal_erases_with_backspace() {
    let got = monitor().keys("10X\x7f\r");
    assert!(got.starts_with("10X\x08 \x08\n$0010:"), "{got:?}");
}

/// The cells of a shot that have the color of the cursor.
fn cursors(shot: &[u8]) -> Vec<usize> {
    (0..shot.len()).filter(|&i| shot[i] == 0x07).collect()
}

#[test]
fn the_cursor_follows_typing() {
    let screen = FakeScreen::default();
    window("12\x7f\r", screen.options());
    let shots = screen.shots.borrow();
    // "1" dumps $0001 on row 1.
    for (shot, want) in shots.iter().zip([2, 3, 4, 3, 162]) {
        assert_eq!(cursors(shot), [want]);
    }
    assert!(shots.len() >= 5);
    assert_eq!((shots[1][2], shots[4][4]), (0x70, 0x70));
}

#[test]
fn the_cursor_scrolls_after_a_wrap() {
    let screen = FakeScreen::default();
    let keys = format!("{}{}\x7f", "\r".repeat(23), "x".repeat(78));
    let computer = window(&keys, screen.options());
    let shots = screen.shots.borrow();
    assert_eq!(cursors(&shots[23 + 78]), [23 * 80]);
    assert_eq!(cursors(&shots[23 + 79]), [22 * 80 + 79]);
    assert_eq!(row(&computer, 22), format!("* {}", "x".repeat(77)));
}

#[test]
fn a_program_that_waits_for_a_key_has_no_cursor() {
    let root = root_with(&[("k.asm", "* = $A000\n  JSR $FD0C\n  RTS\n")]);
    let screen = FakeScreen::default();
    let options = Options {
        fs: Some(mount(root.path())),
        start: Some(SHELL),
        ..screen.options()
    };
    window("./k.asm\rq", options);
    let shots = screen.shots.borrow();
    assert_eq!(cursors(&shots["./k.asm\r".len()]), [0; 0]);
}

#[test]
fn the_firmware_draws_the_first_page_of_a_window() {
    let mut computer = Computer::new().unwrap();
    let text = computer.cpu.bus.text_mut();
    text[0x0400..0x0b80].fill(b'X');
    text[0x0b80..0x1300].fill(0x1e);
    computer.cpu.core.memory[0x24..0x26].copy_from_slice(&[5, 7]);
    let screen = FakeScreen::default();
    let options = Options {
        keyboard: typed(""),
        ..screen.options()
    };
    let h = start_window(computer, options);
    let shots = screen.shots.borrow();
    let other = shots[0]
        .iter()
        .enumerate()
        .find(|&(i, &b)| b != 0x70 && i != 2);
    assert_eq!(other, None);
    assert_eq!(row(&h.computer, 0), "*");
    assert!((1..24).all(|r| row(&h.computer, r).is_empty()));
    assert_eq!(h.computer.cpu.core.memory[0x26], 0x70);
}

#[test]
fn clearing_the_page_keeps_the_registers() {
    let mut computer = Computer::new().unwrap();
    (computer.cpu.core.a, computer.cpu.core.cycles) = (0x42, 99);
    clear_page(&mut computer);
    let h = Host::new(computer, output(), Options::default());
    assert_eq!((h.registers().a, h.registers().cycles), (0x42, 99));
}

#[test]
fn a_terminal_screen_is_painted_with_escapes() {
    let out = output();
    let mut screen = AnsiScreen { out: out.clone() };
    screen.enter();
    screen.paint(&Computer::new().unwrap());
    screen.leave();
    let got = text_of(&out);
    assert!(got.starts_with("\x1b[2J\x1b[H\x1b[H\x1b[38;2;"), "{got:?}");
    assert!(got.ends_with("\x1b[0m\x1b[2J\x1b[H"), "{got:?}");
}

/// About 33,000 instructions.
const LONG_LOOP: &str =
    "  LDY #$40\nouter:\n  LDX #0\ninner:\n  DEX\n  BNE inner\n  DEY\n  BNE outer\n";

#[test]
fn hooks_pace_and_break_programs() {
    let hooks = Counts::default();
    let options = Options {
        hooks: Some(Box::new(hooks.clone())),
        ..polled(|| Try::Key(b'q'))
    };
    let files = [
        ("bin/quick.asm", "* = $A000\n  BRK\n  RTS\n"),
        ("bin/spin.asm", "* = $A000\nspin:\n  JMP spin\n"),
    ];
    let mut s = os_with(&files, options);
    s.enter("quick");
    assert_eq!((hooks.starts(), hooks.syncs()), (1, 1));
    hooks.break_after(3);
    s.want("spin", "spin: interrupted\n");
}

#[test]
fn a_program_polls_for_a_key_at_each_brk() {
    let polls = Rc::new(Cell::new(0));
    let count = polls.clone();
    let options = polled(move || {
        count.update(|n| n + 1);
        if count.get() == 3 {
            Try::Key(b'q')
        } else {
            Try::Empty
        }
    });
    let mut s = os_with(&[("bin/frames.asm", FRAMES)], options);
    // A typed line does not wait, so each call goes on for one poll.
    assert_eq!(s.enter("frames"), "frames\n");
    assert_eq!(s.keys(""), "");
    assert_eq!(s.keys(""), "/$ ");
    assert_eq!(polls.get(), 3);
}

#[test]
fn the_end_of_the_keys_stops_a_program() {
    let mut s = os_with(&[("bin/frames.asm", FRAMES)], polled(|| Try::Closed));
    s.want("frames", "frames: interrupted\n");
}

#[test]
fn a_program_waits_for_a_key() {
    let source = format!("* = $A000\n{LONG_LOOP}  JSR $FD0C\n  STA $3000\n  RTS\n");
    let mut s = os(&[("bin/key.asm", source)]);
    assert_eq!(s.enter("key"), "key\n");
    assert_eq!(s.keys("x"), "/$ ");
    assert_eq!(s.memory(0x3000) & 0x7f, b'x');
}

#[test]
fn hooks_hear_the_end_of_each_program_once() {
    let hooks = Counts::default();
    let files = [
        ("bin/quick.asm", &b"* = $A000\n  RTS\n"[..]),
        ("bin/crash", b"\x00\xa0\xea\x02"),
        ("bin/frames.asm", FRAMES.as_bytes()),
    ];
    let mut s = os_with(&files, hooks.options());
    for (line, ended) in [("cd", 0), ("quick", 1), ("crash", 2)] {
        s.enter(line);
        assert_eq!((hooks.dones(), hooks.starts()), (ended, ended), "{line}");
    }
    s.enter("frames");
    assert_eq!(hooks.dones(), 2);
    s.keys("\x03");
    assert_eq!(hooks.dones(), 3);
    for line in ["quick | quick", "cd"] {
        s.enter(line);
        assert_eq!((hooks.dones(), hooks.starts()), (5, 5), "{line}");
    }
}

#[test]
fn a_line_can_be_typed_before_all_keys() {
    let options = Options {
        typed: b"one\r".into(),
        ..Options::default()
    };
    let mut s = os_with(
        &[("bin/one.asm", "* = $A000\n  INC $3000\n  RTS\n")],
        options,
    );
    assert_eq!((s.output().as_str(), s.memory(0x3000)), ("/$ one\n/$ ", 1));
    s.want("one", "");
}

/// A slice renders sound but must not pace: programs that never stop run as
/// fast as before.
#[test]
fn a_slice_advances_sound_without_pacing() {
    let hooks = Counts::default();
    let slices = Rc::new(RefCell::new(Vec::new()));
    let log = slices.clone();
    let options = Options {
        advance_sound: Some(Box::new(move |cycles| log.borrow_mut().push(cycles))),
        ..hooks.options()
    };
    let mut s = os_with(
        &[("bin/spin.asm", "* = $A000\nspin:\n  JMP spin\n")],
        options,
    );
    hooks.break_after(3);
    s.enter("spin");
    let slices = slices.borrow();
    assert!(
        slices.len() >= 2 && slices.is_sorted_by(|a, b| a < b),
        "{slices:?}"
    );
    assert_eq!(hooks.syncs(), 0);
}

/// Runs a whole session on input that ends, as piped input does.
fn piped<B: AsRef<[u8]>>(files: &[(&str, B)], input: &str, options: Options) -> (Host, String) {
    let root = root_with(files);
    let options = Options {
        fs: Some(mount(root.path())),
        start: Some(SHELL),
        ..options
    };
    let out = output();
    let input = Cursor::new(input.to_owned());
    let h = start(Computer::new().unwrap(), input, out.clone(), options);
    (h, text_of(&out))
}

fn limit(cycle_limit: u64) -> Options {
    Options {
        cycle_limit,
        ..Options::default()
    }
}

/// Counts frames at $3000 until a key comes, then says so.
const UNTIL_KEY: &str = "* = $A000\nlp:\n  INC $3000\n  BRK\n  LDA $27\n  BPL lp\n  LDA #0\n  STA $27\n  LDA #'K'\n  JMP $FDED\n";

#[test]
fn a_cycle_limit_ends_a_session_in_a_program() {
    for source in [
        "* = $A000\nlp:\n  JMP lp\n",
        UNTIL_KEY,
        "* = $A000\nlp:\n  STA $0896\n  JMP lp\n",
    ] {
        let (h, out) = piped(&[("bin/p.asm", source)], "p\n", limit(3_000_000));
        let cycles = h.computer.cpu.core.cycles;
        assert!((3_000_000..3_200_000).contains(&cycles), "{cycles}");
        assert!(h.closed() && out.ends_with("p\n"), "{out:?}");
        assert!(!out.contains("interrupted"), "{out:?}");
    }
}

#[test]
fn the_end_of_the_input_stops_a_program_only_without_a_limit() {
    let files = [("bin/p.asm", UNTIL_KEY)];
    let (_, out) = piped(&files, "p\n", Options::default());
    assert!(out.contains("p: interrupted"), "{out:?}");
    let (h, out) = piped(&files, "p\n", limit(1_000_000));
    assert!(
        !out.contains("interrupted") && !out.contains('K'),
        "{out:?}"
    );
    assert_ne!(h.computer.cpu.core.memory[0x3000], 0);
}

#[test]
fn a_session_with_a_limit_ends_at_a_prompt_and_takes_keys() {
    let (h, out) = piped(
        &[("bin/p.asm", "* = $A000\n  RTS\n")],
        "p\n",
        limit(1 << 40),
    );
    assert!(
        out.ends_with("/$ ") && h.computer.cpu.core.cycles < 1 << 30,
        "{out:?}"
    );
    let files = [("bin/p.asm", UNTIL_KEY)];
    let (_, out) = piped(&files, "p\nx", limit(1 << 40));
    assert!(out.contains('K'), "{out:?}");
    let (_, out) = piped(&files, "p\n\x03", limit(1 << 40));
    assert!(out.contains("p: interrupted"), "{out:?}");
}

/// Starts a timer and halts so many times.
fn halts(n: u32) -> String {
    format!(
        "* = $A000\n  LDA #100\n  STA $0892\n  LDA #0\n  STA $0893\n  LDA #1\n  STA $0890\n  LDX #{n}\nlp:\n  STA $0896\n  DEX\n  BNE lp\n  RTS\n"
    )
}

/// A frame is reported where a window would repaint: at a BRK, a timer halt and
/// a wait for a key, and not at a slice.
#[test]
fn frames_are_reported_where_a_window_repaints() {
    let long = "* = $A000\n  LDX #0\n  LDY #0\n  LDA #8\n  STA $3000\nlp:\n  INX\n  BNE lp\n  INY\n  BNE lp\n  DEC $3000\n  BNE lp\n  RTS\n";
    // The limit cuts the long one into many slices; its frames are the waits
    // for its name, Return and the end of input.
    for (source, want) in [
        (long.to_owned(), 6),
        ("* = $A000\n  BRK\n  BRK\n  RTS\n".to_owned(), 6 + 2),
        (halts(3), 6 + 3),
    ] {
        let frames = Rc::new(RefCell::new(Vec::new()));
        let log = frames.clone();
        let options = Options {
            frame: Some(Box::new(move |c| log.borrow_mut().push(c.cpu.core.cycles))),
            ..limit(1 << 40)
        };
        piped(&[("bin/prog.asm", source)], "prog\n", options);
        let frames = frames.borrow();
        assert!(
            frames.len() == want && frames.is_sorted(),
            "{want}: {frames:?}"
        );
    }
}

#[test]
fn a_halt_paces_and_takes_no_key() {
    let hooks = Counts::default();
    let polls = Rc::new(Cell::new(0));
    let count = polls.clone();
    let options = Options {
        hooks: Some(Box::new(hooks.clone())),
        ..polled(move || {
            count.update(|n| n + 1);
            Try::Key(b'q')
        })
    };
    let mut s = os_with(&[("bin/nap.asm", halts(3))], options);
    // ls was typed ahead.
    assert!(s.keys("nap\rls\r").contains("bin/"));
    assert_eq!((hooks.syncs(), polls.get()), (3, 0));
}

#[test]
fn a_halt_paints_a_full_screen_program() {
    let screen = FakeScreen::default();
    let source = "* = $A000\n  LDA #1\n  JSR $D91B\n  STA $0896\n  STA $0896\n  RTS\n";
    os_with(&[("bin/full.asm", source)], screen.options()).enter("full");
    let calls = screen.calls.borrow();
    assert!(
        calls.iter().filter(|&&call| call == "paint").count() >= 2,
        "{calls:?}"
    );
}

/// Starts a timer with an IRQ and no handler.
const START_IRQ: &str =
    "* = $A000\n  LDA #200\n  STA $0892\n  LDA #0\n  STA $0893\n  LDA #3\n  STA $0890\n";

#[test]
fn the_timer_stops_with_the_program() {
    let hooks = Counts::default();
    let program = |end: &str| format!("{START_IRQ}{end}");
    let files = [
        ("bin/ret.asm", program("  RTS\n")),
        ("bin/loop.asm", program("lp:\n  JMP lp\n")),
        ("bin/crash.asm", program("  .byte $02\n")),
        (
            "bin/doze.asm",
            "* = $A000\nlp:\n  STA $0896\n  JMP lp\n".into(),
        ),
    ];
    let mut s = os_with(&files, hooks.options());
    for (line, breaks) in [("ret", 0), ("crash", 0), ("loop", 3), ("doze", 50)] {
        hooks.break_after(breaks);
        let got = s.enter(line);
        assert!(got.ends_with("/$ "), "{got:?}");
        assert_eq!(got.contains("interrupted"), breaks != 0, "{got:?}");
        assert_eq!(s.h.computer.load(TMR_CTL), 0, "{line}");
    }
}

#[test]
fn the_timer_stops_after_a_go() {
    let mut s = monitor();
    s.enter("A00: A9 03 8D 90 08 8D 00 0B 60"); // LDA #3, STA TMRCTL, STA $0B00, RTS
    s.enter("G A00");
    assert_eq!((s.memory(0x0b00), s.h.computer.load(TMR_CTL)), (3, 0));
}

#[test]
fn the_stick_is_typed_again_after_a_program() {
    let only = "* = $A000\n  LDA #1\n  STA $08E2\n  RTS\n";
    let mut s = os(&[("bin/game.asm", only)]);
    let pad = s.h.computer.cpu.bus.pad();
    pad.press_stick(JOY_FIRE);
    s.enter("game");
    assert!(!pad.only());
    assert_eq!(
        (s.h.computer.load(JOY_STK), s.h.computer.load(JOY_HIT)),
        (JOY_FIRE, 0)
    );
}

/// The program prints through a file of /dev, whose routine is in the ROM.
#[test]
fn the_rom_is_back_after_a_program_and_for_the_host() {
    let program = "* = $A000\n  STA $080B\n  STA $0809\n\
        \x20 LDA #<path\n  STA $08C4\n  LDA #>path\n  STA $08C5\n  LDA #1\n  STA $08C3\n  STA $08C0\n\
        \x20 LDA #<text\n  STA $08C6\n  LDA #>text\n  STA $08C7\n  LDA #2\n  STA $08C8\n  LDA #0\n  STA $08C9\n\
        \x20 LDA #3\n  STA $08C0\n  LDA $0811\n  STA $0B00\n  STA $0808\n  RTS\n\
        path:\n  .byte $2F, $64, $65, $76, $2F, $74, $74, $79, 0\ntext:\n  .byte $48, $49\n";
    let mut s = os(&[("bin/high.asm", program)]);
    let got = s.enter("high");
    assert!(got.contains("HI") && got.ends_with("/$ "), "{got:?}");
    assert_eq!(s.memory(0x0b00), 0x80);
    let computer = &mut s.h.computer;
    assert_eq!((computer.load(0x0811), computer.load(0x0812)), (0, 0));
}

#[test]
fn the_rom_is_back_after_a_program_that_was_stopped() {
    let hooks = Counts::default();
    let on = "* = $A000\n  STA $080B\n  STA $0809\n";
    let files = [
        ("bin/loop.asm", format!("{on}lp:\n  JMP lp\n")),
        ("bin/crash.asm", format!("{on}  .byte $02\n")),
    ];
    let mut s = os_with(&files, hooks.options());
    for (line, breaks) in [("loop", 3), ("crash", 0)] {
        hooks.break_after(breaks);
        let got = s.enter(line);
        assert!(got.ends_with("/$ "), "{line}: {got:?}");
        let computer = &mut s.h.computer;
        assert_eq!((computer.load(0x0811), computer.load(0x0812)), (0, 0));
    }
}

/// A character must not repeat when an IRQ lands on COUT.
#[test]
fn output_under_a_fast_irq() {
    let source = "* = $A000\n  LDA #37\n  STA $0892\n  LDA #0\n  STA $0893\n  STA $0899\n  LDA #3\n  STA $0890\n  CLI\n  LDX #0\nlp:\n  LDA msg,X\n  BEQ done\n  JSR $FDED\n  INX\n  BNE lp\ndone:\n  RTS\nmsg:\n  .text \"HELLOWORLD\"\n  .byte 0\n";
    let got = os(&[("bin/say.asm", source)]).enter("say");
    assert!(
        got == "say\nHELLOWORLD/$ " || got == "say\nHELLOWORLD\n/$ ",
        "{got:?}"
    );
}

/// Runs a command of the file port as a program does.
fn file_command(h: &mut Host, cmd: u8, path: &str, buf: u16, count: u16) -> u8 {
    let core = &mut h.computer.cpu.core;
    core.memory[0x0300..0x0300 + path.len()].copy_from_slice(path.as_bytes());
    core.memory[0x0300 + path.len()] = 0;
    for (addr, value) in [(FILE_PATH, 0x0300), (FILE_BUF, buf), (FILE_CNT, count)] {
        let [low, high] = value.to_le_bytes();
        h.computer.store(addr, low);
        h.computer.store(addr + 1, high);
    }
    h.computer.store(FILE_CMD, cmd);
    h.computer.load(FILE_ERR)
}

const IO_BUF: usize = 0x0400;

#[test]
fn the_file_port_serves_the_root() {
    let mut s = os(&[("a.txt", "hi")]);
    let time = s.root.join("a.txt").metadata().unwrap().modified().unwrap();
    let time = time
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let h = &mut s.h;
    assert_eq!(file_command(h, F_STAT, "a.txt", 0x0400, 0), 0);
    assert_eq!(h.computer.load(FILE_SIZE), 2);
    let memory = &mut h.computer.cpu.core.memory;
    assert_eq!(memory[IO_BUF..IO_BUF + 4], (time as u32).to_le_bytes());
    memory[IO_BUF..IO_BUF + 6].copy_from_slice(b"b.txt\0");
    assert_eq!(file_command(h, F_RENAME, "a.txt", 0x0400, 0), 0);
    assert_eq!(file_command(h, F_STAT, "a.txt", 0x0400, 0), 2);
    h.computer.cpu.core.memory[IO_BUF..IO_BUF + 256].fill(b'x');
    assert_eq!(file_command(h, F_RENAME, "b.txt", 0x0400, 0), 2);
    assert_eq!(file_command(h, F_MKDIR, "d", 0, 0), 0);
    assert_eq!(file_command(h, F_CHDIR, "d", 0, 0), 0);
    assert_eq!(file_command(h, F_GETCWD, "", 0x0400, 0), 0);
    assert_eq!(h.computer.cpu.core.memory[IO_BUF..IO_BUF + 3], *b"/d\0");
    assert_eq!(file_command(h, F_OPEN, "../b.txt", 0, 0), 0);
    assert_eq!(file_command(h, F_READ, "", 0x0400, 9), 0);
    assert_eq!(h.computer.cpu.core.memory[IO_BUF..IO_BUF + 2], *b"hi");
    assert_eq!(file_command(h, F_CLOSE, "", 0, 0), 0);
    assert_eq!(file_command(h, F_CLOSE, "", 0, 0), 9);
    assert_eq!(file_command(h, F_REMOVE, "/b.txt", 0, 0), 0);
    assert_eq!(file_command(h, F_CLOSE_ALL, "", 0, 0), 0);
    assert!(!s.root.exists("b.txt") && s.root.exists("d"));
}

/// The ROM runs in the middle of a store. It keeps the registers, runs none of
/// the program's interrupts, and its output bypasses a redirect.
#[test]
fn devices_run_the_rom() {
    let mut s = os(&[("a", "")]);
    let h = &mut s.h;
    let core = &mut h.computer.cpu.core;
    // The handler: INC $80, STA $0891, RTI.
    core.memory[0x3000..0x3006].copy_from_slice(&[0xe6, 0x80, 0x8d, 0x91, 0x08, 0x40]);
    core.memory[0x80] = 0;
    for (addr, value) in [
        (0x0898, 0x00),
        (0x0899, 0x30),
        (0x0892, 0x01),
        (0x0890, 0x03),
    ] {
        h.computer.store(addr, value);
    }
    h.computer.store(FILE_MODE, 0);
    assert_eq!(file_command(h, F_OPEN, "/dev/random", 0, 0), 0);
    let core = &mut h.computer.cpu.core;
    (core.a, core.x, core.y, core.pc) = (0x11, 0x22, 0x33, 0x4321);
    (core.c, core.z, core.i) = (true, true, false);
    let before = Registers::of(core);
    assert_eq!(file_command(h, F_READ, "", 0x3100, 16), 0);
    let memory = &h.computer.cpu.core.memory;
    let mut bytes = memory[0x3100..0x3110].to_vec();
    bytes.sort_unstable();
    bytes.dedup();
    assert!(bytes.len() > 1, "{bytes:?}");
    h.computer.store(FILE_MODE, 1);
    assert_eq!(file_command(h, F_OPEN, "/dev/stderr", 0, 0), 0);
    h.computer.cpu.core.memory[0x3100..0x3102].copy_from_slice(b"ok");
    let row = row(&h.computer, 0);
    assert_eq!(file_command(h, F_WRITE, "", 0x3100, 2), 0);
    assert_eq!(common::row(&h.computer, 0), format!("{row} ok"));
    let core = &h.computer.cpu.core;
    let after = Registers::of(core);
    assert!(after.cycles > before.cycles);
    let cycles = before.cycles;
    assert_eq!(Registers { cycles, ..after }, before);
    assert_eq!((core.memory[0x80], h.computer.cpu.bus.hold()), (0, false));
}

/// Reads /dev/tty from a session with these keys.
fn read_tty(options: Options, queued: &str) -> Vec<u8> {
    let source = "OPEN = $08C0\n* = $A000\n  LDA #<tty\n  STA $08C4\n  LDA #>tty\n  STA $08C5\n  LDA #0\n  STA $08C3\n  LDA #1\n  STA OPEN\n  LDA #$00\n  STA $08C6\n  STA $08C9\n  LDA #$30\n  STA $08C7\n  LDA #3\n  STA $08C8\n  LDA #2\n  STA OPEN\n  LDA $08C8\n  STA $30FF\n  RTS\ntty:\n  .text \"/dev/tty\"\n  .byte 0\n";
    let root = root_with(&[("bin/t.asm", source)]);
    let options = Options {
        fs: Some(mount(root.path())),
        start: Some(SHELL),
        typed: format!("t\r{queued}").into(),
        ..options
    };
    let h = start_window(Computer::new().unwrap(), options);
    let memory = &h.computer.cpu.core.memory;
    memory[0x3000..0x3000 + usize::from(memory[0x30ff])].to_vec()
}

#[test]
fn the_tty_reads_keys() {
    let with = |poll: fn() -> Try, keys: &str| {
        let mut keys = keys.to_owned().into_bytes().into_iter();
        Options {
            keyboard: Some(Box::new(Keys(poll, move || keys.next()))),
            ..Options::default()
        }
    };
    assert_eq!(read_tty(with(|| Try::Empty, "w"), ""), b"w");
    assert_eq!(read_tty(with(|| Try::Empty, "w"), "qr"), b"qr");
    assert_eq!(read_tty(with(|| Try::Key(b'\n'), "w"), "q"), b"q\r\r");
    assert_eq!(read_tty(with(|| Try::Closed, "w"), ""), b"");
    assert_eq!(read_tty(with(|| Try::Empty, "\x03"), ""), b"");
    assert_eq!(read_tty(with(|| Try::Empty, ""), ""), b"");
}

#[test]
fn a_shell_needs_a_root() {
    let out = output();
    let options = Options {
        start: Some(SHELL),
        ..Options::default()
    };
    let mut h = Host::new(Computer::new().unwrap(), out.clone(), options);
    h.keys(b"");
    assert_eq!(text_of(&out), "no /bin/sh\n* ");
}

#[test]
fn a_broken_shell_drops_to_the_monitor() {
    let s = os(&[("bin/sh.asm", "  BOGUS\n")]);
    let got = s.output();
    assert!(
        got.starts_with("no /bin/sh: ") && got.ends_with("\n* "),
        "{got:?}"
    );
}

/// Makes a request from the monitor, and gives its error number and text.
fn request(s: &mut Session, number: u8, mode: u8) -> (u8, String) {
    s.poke(0xa3, &[mode]);
    // LDA #number, STA $93, JSR $F7F0, BRK
    s.poke(0x0a00, &[0xa9, number, 0x85, 0x93, 0x20, 0xf0, 0xf7, 0x00]);
    s.h.computer.cpu.core.pc = 0x0a00;
    s.h.keys(b"");
    let text = s.bytes(IO_BUF, 255);
    let end = text.iter().position(|&b| b == 0).unwrap();
    (s.memory(0xa6), String::from_utf8_lossy(&text[..end]).into())
}

#[test]
fn requests_without_a_root() {
    let mut s = monitor();
    assert_eq!(request(&mut s, 27, 8), (22, "".into()));
    for number in [16, 21, 24] {
        assert_eq!(request(&mut monitor(), number, 0).0, 38, "{number}");
    }
}

#[test]
fn a_root_without_a_shell() {
    let root = Root::new(&[("a", "x")]);
    let options = Options {
        fs: Some(mount(root.path())),
        start: Some(SHELL),
        ..Options::default()
    };
    let out = output();
    let mut h = Host::new(Computer::new().unwrap(), out.clone(), options);
    h.keys(b"");
    assert_eq!(text_of(&out), "no /bin/sh\n* ");
}

#[test]
fn a_session_can_be_dropped_with_open_files() {
    let root = Root::new(&[("x", "")]);
    let mut writer = pipe().unwrap().1;
    // Nobody reads: a session does not care.
    assert!(writer.write_all(b"x").is_err());
    let options = Options {
        fs: Some(mount(root.path())),
        ..Options::default()
    };
    let out = Rc::new(RefCell::new(writer));
    let mut h = Host::new(Computer::new().unwrap(), out, options);
    h.type_line("0.F");
    assert!(row(&h.computer, 1).starts_with("$0000:"));
}
