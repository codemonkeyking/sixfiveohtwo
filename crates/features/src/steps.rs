//! What each step of the feature files does. A step that fails panics.

use std::fs::File;
use std::time::{Duration, SystemTime};

use six_clock::DEFAULT_HZ;
use six_computer::rtc::LocalTime;
use six_computer::sound::SMP_CTL;
use six_cpu::parse_hex_bytes;
use six_soundtest::WavFile;

use crate::gherkin::Step;
use crate::pattern::matches;
use crate::world::World;

/// The parts a pattern left open, and the doc string.
struct Args<'a> {
    parts: Vec<&'a str>,
    doc: Option<&'a str>,
}

impl Args<'_> {
    fn text(&self, at: usize) -> &str {
        self.parts[at]
    }

    fn number(&self, at: usize) -> usize {
        self.parts[at].parse().unwrap()
    }

    fn byte(&self, at: usize) -> u8 {
        assert_eq!(self.parts[at].len(), 2, "a byte has two digits");
        u8::from_str_radix(self.parts[at], 16).unwrap()
    }

    fn word(&self, at: usize) -> u16 {
        assert_eq!(self.parts[at].len(), 4, "a word has four digits");
        u16::from_str_radix(self.parts[at], 16).unwrap()
    }

    fn address(&self, at: usize) -> usize {
        self.word(at).into()
    }

    fn keys(&self, at: usize) -> String {
        unescape(self.parts[at])
    }

    fn doc(&self) -> &str {
        self.doc.expect("the step needs a doc string")
    }
}

/// A quote, which a step cannot have inside its own.
const QUOTE: &str = "\"";

/// Writes out the names that the feature files have for control characters.
fn unescape(text: &str) -> String {
    let names = [
        ("\\e", "\x1b"),
        ("\\r", "\r"),
        ("\\n", "\n"),
        ("\\b", "\x7f"),
        ("\\t", "\t"),
        ("^F", "\x06"),
        ("^B", "\x02"),
        ("^D", "\x04"),
        ("^Q", QUOTE),
    ];
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let name = names.iter().find(|(name, _)| rest.starts_with(name));
        match name {
            Some((name, key)) => {
                out += key;
                rest = &rest[name.len()..];
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    out
}

#[track_caller]
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "{text:?} does not contain {part:?}");
}

#[track_caller]
fn lacks(text: &str, part: &str) {
    assert!(!text.contains(part), "{text:?} contains {part:?}");
}

/// What the monitor printed, with one kind of line end.
fn printed(w: &mut World) -> String {
    w.output().replace("\r\n", "\n").replace('\r', "\n")
}

/// Macro i's text, which ends in its number.
fn macro_text(i: usize, size: usize) -> String {
    let number = format!("+{i}");
    format!("{number:9>size$}")
}

fn parse_time(text: &str) -> LocalTime {
    let parts: Vec<u16> = text
        .split(['-', ' ', ':'])
        .map(|part| part.parse().unwrap())
        .collect();
    let &[year, month, day, hour, minute, second] = &parts[..] else {
        panic!("not a time: {text}");
    };
    let [month, day, hour, minute, second] = [month, day, hour, minute, second].map(|n| n as u8);
    LocalTime {
        year,
        month,
        day,
        hour,
        minute,
        second,
    }
}

/// The first address below $C0 that a line of assembly writes in the zero page.
fn low_zero_page(line: &str) -> Option<&str> {
    const WRITES: [&str; 9] = [
        "STA", "STX", "STY", "INC", "DEC", "ASL", "LSR", "ROL", "ROR",
    ];
    let mut words = line.split_whitespace();
    let op = words.next()?;
    let operand = words.next()?.strip_prefix('$')?;
    let digits = operand.split([',', ';']).next()?;
    let address = u8::from_str_radix(digits, 16).ok()?;
    let writes = WRITES.iter().any(|name| op.eq_ignore_ascii_case(name));
    (writes && digits.len() == 2 && address < 0xc0).then_some(digits)
}

type Action = fn(&mut World, &Args);

const STEPS: &[(&str, Action)] = &[
    ("a reset processor", |w, _| *w = World::default()),
    // Memory and registers
    ("I poke ${x} into memory ${x}", |w, a| {
        w.computer().cpu.core.memory[a.address(1)] = a.byte(0);
    }),
    ("I poke ${x} into text bank ${x}", |w, a| {
        w.bank(1)[a.address(1)] = a.byte(0);
    }),
    ("I poke ${x} into bank {d} offset ${x}", |w, a| {
        w.bank(a.number(1) as u8)[a.address(2)] = a.byte(0);
    }),
    ("I execute the hex bytes \"{s}\"", |w, a| {
        let bytes = parse_hex_bytes(a.text(0)).unwrap();
        w.computer().cpu.execute_bytes(&bytes).unwrap();
    }),
    ("the accumulator is ${x}", |w, a| {
        assert_eq!(w.registers().a, a.byte(0));
    }),
    ("X is ${x}", |w, a| assert_eq!(w.registers().x, a.byte(0))),
    ("Y is ${x}", |w, a| assert_eq!(w.registers().y, a.byte(0))),
    ("the program counter is ${x}", |w, a| {
        assert_eq!(w.registers().pc, a.word(0));
    }),
    ("the cycle total is {d}", |w, a| {
        assert_eq!(w.registers().cycles, a.number(0) as u64);
    }),
    ("the {w} flag is {w}", |w, a| {
        let core = &w.computer().cpu.core;
        let flag = match a.text(0) {
            "carry" => core.c,
            "zero" => core.z,
            "negative" => core.n,
            "overflow" => core.v,
            "decimal" => core.d,
            other => panic!("no {other} flag"),
        };
        let want = match a.text(1) {
            "set" => true,
            "clear" => false,
            other => panic!("a flag is not {other}"),
        };
        assert_eq!(flag, want);
    }),
    ("memory ${x} is ${x}", |w, a| {
        assert_eq!(w.computer().cpu.core.memory[a.address(0)], a.byte(1));
    }),
    ("text bank ${x} is ${x}", |w, a| {
        assert_eq!(w.bank(1)[a.address(0)], a.byte(1));
    }),
    ("bank {d} offset ${x} is ${x}", |w, a| {
        assert_eq!(w.bank(a.number(0) as u8)[a.address(1)], a.byte(2));
    }),
    (
        "bank {d} has pixels of color {d} in rows {d} to {d}",
        |w, a| {
            let rows = a.number(2) * 320..(a.number(3) + 1) * 320;
            let color = a.number(1) as u8;
            assert!(w.bank(a.number(0) as u8)[rows].contains(&color));
        },
    ),
    // The monitor
    ("I enter the monitor command \"{s}\"", |w, a| {
        w.host().type_line(a.text(0));
    }),
    ("the operator entered \"{s}\"", |w, a| {
        w.host().type_line(a.text(0));
    }),
    ("the operator enters an empty line", |w, _| {
        w.host().type_line("");
    }),
    ("the monitor is at the * prompt", |w, _| {
        assert_eq!(w.computer().cpu.core.memory[0x1f], 0);
    }),
    ("the monitor output is \"{s}\"", |w, a| {
        has(&printed(w), &a.text(0).replace("\\n", "\n"));
    }),
    ("the monitor reports \"{s}\"", |w, a| {
        has(&printed(w), &a.text(0).replace("\\n", "\n"));
    }),
    ("the monitor reports an error", |w, _| {
        let text = printed(w);
        let errors = ["invalid command", "no such file"];
        assert!(errors.iter().any(|err| text.contains(err)), "{text:?}");
    }),
    // Files
    ("a file workspace", |w, _| w.workspace()),
    (
        "I write a C file of {d} macros of {d} characters to \"{s}\"",
        |w, a| {
            let count = a.number(0);
            let define = |i| format!("#define M{i} {}\n", macro_text(i, a.number(1)));
            let text: String = (0..count).map(define).collect();
            let uses: String = (0..count).map(|i| format!("x{i} M{i};\n")).collect();
            w.root().write(a.text(2), text + &uses);
        },
    ),
    (
        "the file \"{s}\" expands all {d} macros of {d} characters",
        |w, a| {
            let text = w.text(a.text(0));
            for i in 0..a.number(1) {
                has(&text, &format!("x{i} {}", macro_text(i, a.number(2))));
            }
        },
    ),
    (
        "I write a C function of {d} statements to \"{s}\"",
        |w, a| {
            let body = "    x = x + 1;\n".repeat(a.number(0));
            let text =
                format!("int main(void)\n{{\n    int x;\n    x = 0;\n{body}    return x;\n}}\n");
            w.root().write(a.text(1), text);
        },
    ),
    (
        "I write a C file of {d} functions and {d} globals to \"{s}\"",
        |w, a| {
            // main is the last function. It calls the one before it, which
            // reads the last global, and leaves the result at $BAF0.
            let (last, globals) = (a.number(0) - 2, a.number(1));
            let vars: String = (0..globals).map(|i| format!("int g{i};\n")).collect();
            let f = |i| format!("int f{i}(void) {{ return g{}; }}\n", i % (globals - 1));
            let functions: String = (0..last).map(f).collect();
            let end = globals - 1;
            let text = format!(
                "{vars}{functions}int f{last}(void) {{ return g{end}; }}\n\
                 int main(void) {{ g{end} = 77; *(char*)0xBAF0 = f{last}(); return 0; }}\n"
            );
            w.root().write(a.text(2), text);
        },
    ),
    ("I write text \"{s}\" to \"{s}\"", |w, a| {
        w.root().write(a.text(1), a.keys(0));
    }),
    ("I write {d} numbered lines to \"{s}\"", |w, a| {
        let lines = (1..=a.number(0)).map(|i| format!("line {i}\n"));
        w.root().write(a.text(1), lines.collect::<String>());
    }),
    ("I write the file \"{s}\":", |w, a| {
        // <TAB> stands for a tab, which an editor may turn into blanks.
        let text = a.doc().replace("<TAB>", "\t") + "\n";
        w.root().write(a.text(0), text);
    }),
    ("I write the file \"{s}\" with the bytes \"{s}\"", |w, a| {
        w.root()
            .write(a.text(0), parse_hex_bytes(a.text(1)).unwrap());
    }),
    ("the file \"{s}\" contains:", |w, a| {
        has(&w.text(a.text(0)), a.doc());
    }),
    ("the file \"{s}\" contains \"{s}\"", |w, a| {
        has(&w.text(a.text(0)), &a.keys(1));
    }),
    ("the file \"{s}\" does not contain \"{s}\"", |w, a| {
        lacks(&w.text(a.text(0)), &a.keys(1));
    }),
    ("the file \"{s}\" holds text \"{s}\"", |w, a| {
        assert_eq!(w.text(a.text(0)), a.keys(1));
    }),
    ("the file \"{s}\" holds the bytes \"{s}\"", |w, a| {
        assert_eq!(w.bytes(a.text(0)), parse_hex_bytes(a.text(1)).unwrap());
    }),
    ("the file \"{s}\" is the same as \"{s}\"", |w, a| {
        let (one, other) = (w.bytes(a.text(0)), w.bytes(a.text(1)));
        assert!(one == other, "{} and {} bytes", one.len(), other.len());
    }),
    ("the file \"{s}\" is from {d} seconds ahead", |w, a| {
        let time = SystemTime::now() + Duration::from_secs(a.number(1) as u64);
        let file = File::options().append(true).open(w.path(a.text(0)));
        file.unwrap().set_modified(time).unwrap();
    }),
    ("the file \"{s}\" is {d} seconds old", |w, a| {
        // make sees an order that times in whole seconds would hide (ADR 0095).
        let time = SystemTime::now() - Duration::from_secs(a.number(1) as u64);
        let file = File::options().append(true).open(w.path(a.text(0)));
        file.unwrap().set_modified(time).unwrap();
    }),
    ("the file \"{s}\" is a {d} Hz tone of {d} ms", |w, a| {
        let wav = WavFile {
            rate: 22050,
            ..WavFile::default()
        };
        let samples = 22050 * a.number(2) as u32 / 1000;
        let wav = wav.tone(a.number(1) as f64, 0.5, samples);
        w.root().write(a.text(0), wav.bytes());
    }),
    ("the file \"{s}\" writes no zero page below $C0", |w, a| {
        let text = w.text(a.text(0));
        assert_eq!(text.lines().find_map(low_zero_page), None);
    }),
    (
        "the file \"{s}\" writes no zero page below $C0 but $60 to $6F",
        |w, a| {
            let text = w.text(a.text(0));
            let mut low = text.lines().filter_map(low_zero_page);
            assert_eq!(low.find(|at| !at.starts_with('6')), None);
        },
    ),
    (
        "the image \"{s}\" matches the host assembler on \"{s}\"",
        |w, a| w.image_is_of(a.text(0), a.text(1)),
    ),
    ("there is a file \"{s}\"", |w, a| {
        assert!(w.root().exists(a.text(0)));
    }),
    ("there is no file \"{s}\"", |w, a| {
        assert!(!w.root().exists(a.text(0)));
    }),
    ("the directory \"{s}\" exists", |w, a| {
        assert!(w.path(a.text(0)).is_dir());
    }),
    (
        "the directory \"{s}\" holds no file that starts with \"{s}\"",
        |w, a| {
            for file in w.path(a.text(0)).read_dir().unwrap() {
                let name = file.unwrap().file_name().into_string().unwrap();
                assert!(!name.starts_with(a.text(1)), "{name} exists");
            }
        },
    ),
    // What the root has
    ("a mounted root", |w, _| w.mount()),
    ("the root has the file \"{s}\" from \"{s}\"", |w, a| {
        w.root().copy(a.text(1), a.text(0));
    }),
    ("the root has the example program \"{s}\"", |w, a| {
        let name = format!("{}.asm", a.text(0));
        w.program(&format!("examples/{name}"), "../include/", &name);
    }),
    ("the root has the sample program \"{s}\"", |w, a| {
        sample(w, a.text(0));
    }),
    ("the root has the mini-C compiler", |w, _| w.mini_c()),
    ("the root has make and the mini-C compiler", |w, _| w.make()),
    ("the root has the assembler", |w, _| w.assembler()),
    ("the root has the system includes", |w, _| {
        w.system_includes();
    }),
    ("the root has the compiler source under \"{s}\"", |w, a| {
        w.mini_c_source(&format!("{}/", a.text(0)));
    }),
    ("the root has the C tools", |w, _| w.c_programs()),
    ("the root has the debugger", |w, _| w.dbx()),
    ("native build is on with the toolchain installed", |w, _| {
        w.native_build();
    }),
    ("native build is on", |w, _| w.native_on()),
    // The shell
    ("I enter the shell command \"{s}\"", |w, a| {
        w.command(&a.text(0).replace("^Q", QUOTE));
    }),
    (
        "I enter the shell command \"{s}\" and press Ctrl+C",
        |w, a| w.interrupted_command(a.text(0)),
    ),
    // The program finds the keys when it starts.
    (
        "I enter the shell command \"{s}\" and type \"{s}\"",
        |w, a| w.command(&format!("{}\r{}", a.text(0), a.keys(1))),
    ),
    (
        "a shell session limited to {d} cycles reads \"{s}\"",
        |w, a| w.limited_session(a.number(0) as u64, a.keys(1)),
    ),
    ("the program runs to its end", |w, _| w.finish()),
    ("the program runs for {d} seconds", |w, a| {
        w.go_on(a.number(0) as u64 * DEFAULT_HZ as u64);
    }),
    ("at least {d} cycles pass", |w, a| {
        let passed = w.cycles() - w.since;
        assert!(passed >= a.number(0) as u64, "only {passed}");
    }),
    ("the shell shows \"{s}\"", |w, a| {
        has(&w.shown(), &a.keys(0))
    }),
    ("the shell does not show \"{s}\"", |w, a| {
        lacks(&w.shown(), &a.keys(0));
    }),
    ("the shell prompt is \"{s}\"", |w, a| {
        let text = w.output();
        assert!(text.ends_with(a.text(0)), "{text:?}");
    }),
    // The screen
    ("I edit \"{s}\"", |w, a| {
        sample(w, "vi");
        w.command(&format!("vi {}", a.text(0)));
    }),
    ("I press \"{s}\"", |w, a| {
        w.host().keys(a.keys(0).as_bytes());
    }),
    ("editor row {d} is \"{s}\"", row_is),
    ("screen row {d} is \"{s}\"", row_is),
    ("screen row {d} contains \"{s}\"", |w, a| {
        has(&w.screen_row(a.number(0)), a.text(1));
    }),
    ("the editor status shows \"{s}\"", |w, a| {
        has(&w.screen_row(23), a.text(0));
    }),
    ("the editor is {w}", |w, a| {
        let want = match a.text(0) {
            "open" => true,
            "closed" => false,
            other => panic!("an editor is not {other}"),
        };
        assert_eq!(w.host().full_screen(), want);
    }),
    // Time and sound
    ("the host time is \"{s}\"", |w, a| {
        let time = parse_time(a.text(0));
        w.computer().cpu.bus.set_now(move || time);
    }),
    ("the sound is recorded", |w, _| w.record(false)),
    ("the samples are recorded", |w, _| w.record(true)),
    ("note {d} is {d} Hz for {d} ms", |w, a| {
        let notes = w.recorder.as_ref().unwrap().borrow().notes();
        let (hz, ms) = notes[a.number(0) - 1];
        assert_eq!(hz, a.number(1) as u64);
        // A note is timed in whole ticks, give or take the code around it.
        assert!(ms.abs_diff(a.number(2) as u64) <= 2, "it lasts {ms} ms");
    }),
    ("{d} notes were played", |w, a| {
        let recorder = w.recorder.as_ref().unwrap().borrow();
        let notes = recorder.notes();
        assert_eq!(notes.len(), a.number(0), "{notes:?}");
        assert!(!recorder.ear.on[0], "the tone was left on");
    }),
    ("both voices played and are off", |w, _| {
        let ear = &w.recorder.as_ref().unwrap().borrow().ear;
        assert!(!ear.notes[0].is_empty() && !ear.notes[1].is_empty());
        assert_eq!(ear.on[..2], [false; 2]);
    }),
    ("{d} Hz is heard for {d} ms", |w, a| {
        let cycle = w.cycles();
        let mut recorder = w.recorder.as_ref().unwrap().borrow_mut();
        let ms = recorder.heard(cycle, a.number(0) as u64);
        assert!(ms.abs_diff(a.number(1) as u64) <= 20, "for {ms} ms");
    }),
    ("the samples stop within {d} ms", |w, a| {
        let cycle = w.cycles();
        let mut recorder = w.recorder.as_ref().unwrap().borrow_mut();
        let ms = recorder.lasts(cycle);
        assert!(ms <= a.number(0) as u64, "they last {ms} ms");
    }),
    ("the recording is {w}", |w, a| {
        let want = match a.text(0) {
            "playing" => true,
            "over" => false,
            other => panic!("a recording is not {other}"),
        };
        assert_eq!(w.computer().load(SMP_CTL) & 0x80 != 0, want);
    }),
];

fn sample(w: &World, name: &str) {
    let path = format!("bin/{name}.asm");
    w.program(&format!("examples/{path}"), "../../include/", &path);
}

fn row_is(w: &mut World, a: &Args) {
    assert_eq!(w.screen_row(a.number(0)), a.text(1));
}

/// Does what a step says.
pub fn take(world: &mut World, step: &Step) {
    let mut fitting = STEPS.iter().filter_map(|(pattern, action)| {
        let parts = matches(pattern, &step.text)?;
        Some((pattern, action, parts))
    });
    let (pattern, action, parts) = fitting.next().expect("no step has this text");
    if let Some((other, ..)) = fitting.next() {
        panic!("both {pattern:?} and {other:?} have this text");
    }
    let doc = step.doc.as_deref();
    assert_eq!(
        doc.is_some(),
        pattern.ends_with(':'),
        "a doc string goes with a step that ends in a colon"
    );
    action(world, &Args { parts, doc });
}
