//! The Rust side of `make parity` for files, sessions and C programs (ADR 0138).
//! `internal/parity/sessiontrace` does the same in Go; see `cputrace` for the
//! rules.
//!
//! ```text
//! sessiontrace [-block name] [-cc toolchain] examples
//! sessiontrace -cache dir -cc toolchain source.c
//! ```
//!
//! The second form compiles with a cache and prints the image, for a check that
//! both versions can use the same cache.

use std::cell::RefCell;
use std::fs::{self, File, Permissions};
use std::io::{self, Cursor, Read, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, UNIX_EPOCH};
use std::{env, mem};

use go65_assemble::hostfile::TempDir;
use go65_cc::Toolchain;
use go65_computer::Computer;
use go65_computer::filedev::FileInfo;
use go65_computer::rtc::LocalTime;
use go65_cpu::Core;
use go65_keyboard::Try;
use go65_monitor::*;
use go65_osfs::*;
use go65_trace::{FNV_BASIS, Line, Random, digest};

const FILE_BLOCKS: u32 = 40;
const FILE_STEPS: u32 = 400;
const LOAD_BLOCKS: u32 = 10;
const LOAD_CASES: u32 = 60;
const SHELL_BLOCKS: u32 = 24;
const SHELL_LINES: u32 = 40;
const MONITOR_BLOCKS: u32 = 8;
const MONITOR_LINES: u32 = 80;
/// The time of the files a root starts with.
const OLD: u64 = 1_700_000_000;

const NOW: LocalTime = LocalTime {
    year: 2026,
    month: 12,
    day: 24,
    hour: 18,
    minute: 5,
    second: 9,
};

fn sum(b: &[u8]) -> String {
    format!("{}:{:016X}", b.len(), digest(FNV_BASIS, b))
}

fn pick<'a>(r: &mut Random, from: &[&'a str]) -> &'a str {
    from[r.below(from.len() as u64) as usize]
}

fn some(r: &mut Random, n: u64) -> Vec<u8> {
    let byte = |_| {
        // Some bytes that mean something in a redirect.
        let v = r.draw();
        match v % 16 {
            0 => b'\r',
            1 => b'\n',
            _ => (v >> 32) as u8,
        }
    };
    (0..n).map(byte).collect()
}

/// Puts spaces for what would not show.
fn printable(b: &[u8]) -> String {
    let shown = |&c: &u8| char::from(if matches!(c, b' '..=b'~') { c } else { b' ' });
    b.iter().map(shown).collect()
}

/// A directory with a root and what is around it.
struct Place(TempDir);

impl Place {
    fn new() -> Self {
        let place = Place(TempDir::new("go65-parity-").unwrap());
        for dir in ["root", "outside", "include", "tmp"] {
            fs::create_dir(place.join(dir)).unwrap();
        }
        place
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }

    fn write(&self, name: &str, body: impl AsRef<[u8]>) {
        let path = self.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
        let file = File::options().append(true).open(&path).unwrap();
        file.set_modified(UNIX_EPOCH + Duration::from_secs(OLD))
            .unwrap();
    }

    fn link(&self, to: impl AsRef<Path>, name: &str) {
        symlink(to, self.join(name)).unwrap();
    }

    /// Takes the place's own path out of a text.
    fn hide(&self, text: &str) -> String {
        text.replace(self.0.path().to_str().unwrap(), "PLACE")
    }

    fn mount(&self) -> Fs {
        let mut f = Fs::open(&self.join("root")).unwrap();
        f.include_dir = Some(self.join("include"));
        f.temp_dir = self.join("tmp");
        f.now = Box::new(|| NOW);
        f
    }

    /// Digests the names, kinds and contents of all that is below the place.
    fn tree(&self) -> u64 {
        let mut pipes = 0;
        self.walk(FNV_BASIS, self.0.path(), &mut pipes)
            .wrapping_add(pipes)
    }

    fn walk(&self, mut h: u64, dir: &Path, pipes: &mut u64) -> u64 {
        let entries = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path());
        let mut entries: Vec<_> = entries.collect();
        entries.sort();
        for path in entries {
            let name = path.strip_prefix(self.0.path()).unwrap().to_str().unwrap();
            if name.starts_with("tmp/") {
                // The names of pipes are random, and so is their order.
                let body = fs::read(&path).unwrap();
                *pipes = pipes.wrapping_add(digest(FNV_BASIS, &body));
                continue;
            }
            if path.is_symlink() {
                let to = fs::read_link(&path).unwrap();
                let to = self.hide(to.to_str().unwrap());
                h = digest(h, format!("l {name} {to}\n").as_bytes());
            } else if path.is_dir() {
                h = self.walk(digest(h, format!("d {name}\n").as_bytes()), &path, pipes);
            } else {
                let body = fs::read(&path).unwrap_or(b"closed".to_vec());
                h = digest(digest(h, format!("f {name}\n").as_bytes()), &body);
            }
        }
        h
    }

    fn files(&self, r: &mut Random) {
        self.write("root/a", "first\nsecond\r\nthird");
        self.write("root/big", some(r, 9000));
        self.write("root/d/x", some(r, 300));
        self.write("root/d/e/y", "");
        self.write("root/dev/null", "shadowed");
        self.write("root/closed", "closed");
        self.write("outside/secret", "secret");
        self.write("include/sys.asm", "SYS = 1\n");
        self.write("include/a.asm", "A = 1\n");
        for (to, name) in [
            ("a", "in"),
            ("d", "dirlink"),
            ("../d/x", "d/e/up"),
            ("../outside/secret", "out"),
            ("../root/a", "back"),
            ("later", "broken"),
            ("loop", "loop"),
        ] {
            self.link(to, &format!("root/{name}"));
        }
        // Not the place's own, whose length differs.
        self.link("/usr/share", "root/outdir");
        self.link("/etc/hosts", "root/absolute");
        fs::set_permissions(self.join("root/closed"), Permissions::from_mode(0o000)).unwrap();
    }
}

#[rustfmt::skip]
const PATHS: [&str; 56] = [
    "a", "/a", "./a", "big", "d", "d/", "d/x", "d/e", "d/e/y", "d/e/up", "d/../a", "..", "/", ".", "../../a",
    "in", "dirlink", "dirlink/x", "dirlink/new", "out", "outdir", "outdir/secret", "outdir/new", "absolute", "back",
    "broken", "later", "loop", "closed", "a/b", "d/x/y", "new", "new2", "d/new", "n/m", "none/new", "x y",
    "/dev", "/dev/", "/dev/null", "/dev/zero", "/dev/stdin", "/dev/stdout", "/dev/stderr", "/dev/tty", "/dev/rtc",
    "/dev/random", "/dev/image", "/dev/none", "/dev/null/x", "dev/null", "../dev/tty",
    "/include/sys.asm", "/include/a.asm", "/include", "/include/",
];
const MORE_PATHS: [&str; 3] = ["/include/none", "../include/sys.asm", ""];

fn result<T>(result: Result<T, Errno>, ok: impl FnOnce(T) -> String) -> String {
    match result {
        Ok(value) => ok(value),
        Err(errno) => format!("errno {}", errno as u8),
    }
}

fn done(got: Result<(), Errno>) -> String {
    result(got, |()| "ok".into())
}

fn entry(e: &FileInfo) -> String {
    format!(
        "{} dir={} size={}",
        String::from_utf8_lossy(&e.name),
        e.dir,
        e.size
    )
}

struct Screen0 {
    screen: Vec<u8>,
    keys: Random,
}

impl Console for Screen0 {
    fn screen(&mut self, b: u8) {
        self.screen.push(b);
    }

    fn key(&mut self, wait: bool) -> Option<u8> {
        let v = self.keys.draw();
        (!v.is_multiple_of(4) || wait && !v.is_multiple_of(8)).then_some((v >> 32) as u8)
    }

    fn random(&mut self) -> Option<u8> {
        Some(self.keys.draw() as u8)
    }
}

/// Does one random operation and tells what came of it.
fn step(r: &mut Random, f: &mut Fs, console: &mut Screen0) -> String {
    let paths = [&PATHS[..], &MORE_PATHS].concat();
    let h = r.below(5) as u8;
    let name = pick(r, &paths);
    let path = name.as_bytes();
    match r.below(100) {
        0..22 => {
            let mut mode = r.below(8) as u8 / 2; // 3 is no mode
            if r.below(3) != 0 {
                mode = MODE_READ;
            }
            let got = f.open_file(path, mode);
            let got = result(got, |(h, info)| format!("{h} {}", entry(&info)));
            format!("open {name} {mode}: {got}")
        }
        22..38 => {
            let mut buf = vec![0; r.below(300) as usize];
            let n = buf.len();
            let got = f.read(h, &mut buf, console);
            format!("read {h} {n}: {}", result(got, |n| sum(&buf[..n])))
        }
        38..48 => {
            let n = r.below(200);
            let data = some(r, n);
            let got = done(f.write(h, &data, console));
            let screen = mem::take(&mut console.screen);
            format!("write {h} {n}: {got}, screen {}", sum(&screen))
        }
        48..52 => {
            let at = r.below(400) as u32;
            format!("seek {h} {at}: {}", done(f.seek(h, at)))
        }
        52..58 => format!("close {h}: {}", done(f.close(h))),
        58..62 => {
            let got = result(f.read_dir(h), |e| e.map_or("end".into(), |e| entry(&e)));
            format!("readdir {h}: {got}")
        }
        62..65 => {
            let got = done(f.chdir(path));
            format!(
                "chdir {name}: {got}, in {}",
                String::from_utf8_lossy(f.cwd())
            )
        }
        65..68 => format!("mkdir {name}: {}", done(f.mkdir(path))),
        68..71 => format!("remove {name}: {}", done(f.remove(path))),
        71..76 => {
            let to = pick(r, &paths);
            format!(
                "rename {name} {to}: {}",
                done(f.rename(path, to.as_bytes()))
            )
        }
        76..80 => {
            let got = f.stat(path);
            let told = |e: FileInfo| {
                format!(
                    "dir={} size={} old={}",
                    e.dir,
                    e.size,
                    e.mtime == OLD as i64
                )
            };
            format!("stat {name}: {}", result(got, told))
        }
        80..82 => {
            let got = result(f.take(h), |(mut file, left)| {
                let mut body = Vec::new();
                file.read_to_end(&mut body).unwrap();
                format!("{left} left, {}", sum(&body))
            });
            format!("take {h}: {got}")
        }
        82..84 => format!("< {name}: {}", done(f.redirect_in(path))),
        84..86 => format!("> {name}: {}", done(f.redirect_out(path))),
        86..88 => format!("pipe out: {}", done(f.pipe_out())),
        88..90 => format!("pipe in: {}", done(f.pipe_in())),
        90..93 => {
            let n = r.below(6000);
            some(r, n).into_iter().for_each(|b| f.put(b));
            format!("put {n}")
        }
        93..96 => {
            let got: Vec<u8> = (0..r.below(300)).map(|_| f.get()).collect();
            format!("get {}", sum(&got))
        }
        96..98 => {
            f.stage_done();
            "stage done".into()
        }
        98 => {
            f.close_all();
            "close all".into()
        }
        _ => format!("resolve {}", String::from_utf8_lossy(&f.resolve(path))),
    }
}

fn files(r: &mut Random, line: Line) {
    let p = Place::new();
    p.files(r);
    let mut f = p.mount();
    let mut console = Screen0 {
        screen: Vec::new(),
        keys: Random(r.draw()),
    };
    for _ in 0..FILE_STEPS {
        let what = p.hide(&step(r, &mut f, &mut console));
        let (out, input) = f.redirects();
        line(&format!("{what} out={out} in={input}"));
    }
    line(&format!("tree {:016X}", p.tree()));
    f.close_all();
    line(&format!("closed, tree {:016X}", p.tree()));
}

/// A source with random origins and overlays, or a binary.
fn program(r: &mut Random) -> (&'static str, Vec<u8>) {
    match r.below(8) {
        0 => {
            let n = r.below(40);
            return ("p", some(r, n));
        }
        1 => return ("p.c", "int main(void);\n".into()),
        2 => {
            let sources = [
                "",
                "  BOGUS\n",
                ".include \"/lib.asm\"\n  LDA #LIB\n",
                ".include \"../include/sys.asm\"\n  LDA #SYS\n",
                ".include \"../outside/secret\"\n",
                ".include \"none.asm\"\n",
                ".include \"link.asm\"\n",
                "* = $0A00\n.overlay 0\n  RTS\n",
            ];
            return ("p.asm", pick(r, &sources).into());
        }
        _ => {}
    }
    const ORIGINS: [u16; 15] = [
        0x0a00, 0x0a00, 0x0a00, 0x09f0, 0x0800, 0x0200, 0x00a0, 0xbaf0, 0xbb00, 0xc7ff, 0xc800,
        0xcff0, 0xd000, 0xf000, 0xfff0,
    ];
    let mut source = String::new();
    for _ in 0..1 + r.below(3) {
        let origin = ORIGINS[r.below(ORIGINS.len() as u64) as usize];
        source += &format!("* = ${origin:04X}\n");
        for _ in 0..r.below(12) {
            source += &format!("  .byte {}\n", r.below(256));
        }
    }
    for _ in 0..r.below(3) {
        let [n, a, b] = [9, 256, 256].map(|n| r.below(n));
        source += &format!(".overlay {n}\n  .byte {a}, {b}\n");
    }
    ("p.asm", source.into())
}

fn loads(r: &mut Random, line: Line) {
    let p = Place::new();
    p.write("root/lib.asm", "LIB = 7\n");
    p.write("include/sys.asm", "SYS = 1\n");
    p.write("outside/secret", "OUT = 1\n");
    p.link("../outside/secret", "root/link.asm");
    let mut f = p.mount();
    let mut memory = Box::new([0; 0x10000]);
    memory.iter_mut().for_each(|b| *b = (r.draw() >> 32) as u8);
    for _ in 0..LOAD_CASES {
        // It is not there the first time.
        let _ = fs::remove_dir_all(p.join("root/bin"));
        fs::create_dir(p.join("root/bin")).unwrap();
        let (name, body) = program(r);
        let dir = pick(r, &["", "bin/"]);
        p.write(&format!("root/{dir}{name}"), &body);
        f.compile = match r.below(3) {
            0 => Some(Box::new(move |_: &Path| Ok(body.clone()))),
            1 => Some(Box::new(|path: &Path| {
                Err(format!("no: {}", path.display()))
            })),
            _ => None,
        };
        f.native_build = r.below(2) == 0;
        for tool in ["run", "cc", "asm", "cpp", "mcc"] {
            if r.below(8) != 0 {
                p.write(&format!("root/bin/{tool}"), "\x00\x0a\x60");
            }
        }
        let names = [
            "p",
            "p.asm",
            "p.c",
            "./p",
            "/p.asm",
            "/bin/p.asm",
            "bin/p",
            "bin/p.c",
            "p.c",
            "/bin",
            "run",
            "",
            "p/q",
        ];
        let mut asked = pick(r, &names).to_owned();
        if r.below(2) == 0 {
            asked = format!("/{dir}{name}");
        }
        let load = r.below(3) == 0;
        let (what, got) = if load {
            ("load", f.load(&memory, asked.as_bytes()))
        } else {
            ("exec", f.exec(&memory, asked.as_bytes()))
        };
        let text = |path: &[u8]| String::from_utf8_lossy(path).into_owned();
        let (errno, text) = match &got {
            Ok(Program::Image(path)) => (201, text(path)),
            Ok(Program::Build(path)) => (200, text(path)),
            Err(refusal) => (refusal.errno as u8, refusal.text.clone()),
        };
        line(&p.hide(&format!("{dir}{name} {what} {asked}: {errno} {text}")));
        if let Ok(Program::Image(path)) = got {
            let opened = f.open_file(&path, MODE_READ);
            let mut buf = [0; BLOCK_SIZE];
            let (size, n) = opened.as_ref().map_or((0, 0), |(h, info)| {
                (info.size, f.read(*h, &mut buf, &mut NoConsole).unwrap_or(0))
            });
            line(&format!(
                "image {} {size} {}",
                done(opened.map(drop)),
                sum(&buf[..n])
            ));
            f.close_all();
        }
        fs::remove_file(p.join(&format!("root/{dir}{name}"))).unwrap();
    }
}

/// A program that reads 16 bytes from one device and writes what it got to
/// another.
fn devices(from: &str, to: &str) -> String {
    let open = |name: &str, mode: u8| {
        format!(
            "  LDA #<{name}\n  STA $08C4\n  LDA #>{name}\n  STA $08C5\n  LDA #{mode}\n  STA $08C3\n  LDA #1\n  STA $08C0\n  LDA $08C1\n  STA $3020\n"
        )
    };
    let (input, output) = (open("from", 0), open("to", 1));
    format!(
        "* = $0A00\n  LDA #$00\n  STA $08C6\n  STA $08C9\n  LDA #$30\n  STA $08C7\n{input}  LDA #16\n  STA $08C8\n  LDA #2\n  STA $08C0\n  LDA $08C1\n  STA $3021\n{output}  LDA #3\n  STA $08C0\n  LDA $08C1\n  STA $3022\n  RTS\nfrom:\n  .text \"{from}\"\n  .byte 0\nto:\n  .text \"{to}\"\n  .byte 0\n"
    )
}

/// Programs of the session's root, beside those of examples/bin.
fn programs() -> Vec<(&'static str, String)> {
    let mut programs = vec![
        ("rnd.asm", devices("/dev/random", "/dev/stderr")),
        ("out.asm", devices("/dev/zero", "/dev/stdout")),
        ("tty.asm", devices("/dev/tty", "/dev/stdout")),
        ("in.asm", devices("/dev/stdin", "/dev/stdout")),
        ("rtc.asm", devices("/dev/rtc", "/dev/tty")),
    ];
    let sources = [
        // Frames until a key.
        (
            "frames.asm",
            "* = $0A00\nlp:\n  INC $3000\n  BRK\n  LDA $27\n  BPL lp\n  LDA #0\n  STA $27\n  RTS\n",
        ),
        (
            "naps.asm",
            "* = $0A00\n  LDA #100\n  STA $0892\n  LDA #7\n  STA $0893\n  LDA #1\n  STA $0890\n  LDX #9\nlp:\n  STA $0896\n  DEX\n  BNE lp\n  RTS\n",
        ),
        (
            "spin.asm",
            "* = $0A00\n  LDA #$41\n  STA $0900\nlp:\n  JMP lp\n",
        ),
        ("crash.asm", "* = $0A00\n  LDX #5\n  .byte $02\n"),
        ("key.asm", "* = $0A00\n  JSR $FD0C\n  JMP $FDED\n"),
        (
            "full.asm",
            "* = $0A00\n  LDA #1\n  JSR $D91B\n  JSR $FD0C\n  JSR $FDED\n  LDA #0\n  JMP $D91B\n",
        ),
        (
            "req.asm",
            "* = $0A00\n  LDX #0\nlp:\n  LDA list,X\n  BEQ done\n  STA $93\n  STX $3000\n  JSR $F7F0\n  LDX $3000\n  LDA $A6\n  STA $3100,X\n  INX\n  BNE lp\ndone:\n  RTS\nlist:\n  .byte 13, 17, 20, 25, 26, 29, 30, 31, 99, 0\n",
        ),
        (
            "big.asm",
            "* = $0A00\n  RTS\n.overlay 0\n  .byte 1,2,3\n.overlay 7\n  .byte 4\n",
        ),
        ("bad.asm", "* = $F000\n  RTS\n"),
    ];
    programs.extend(sources.map(|(name, source)| (name, source.to_owned())));
    programs
}

/// Lines for the shell. Each % is a word drawn from `WORDS`.
#[rustfmt::skip]
const LINES: &[&str] = &[
    "ls", "ls %", "ls -l", "ls -la %", "ls -a % %", "cat %", "cat % %", "cat % > %", "cat < %", "cat < % > %", "cat % | cat",
    "cat % | cat > %", "ls | cat | cat > %", "ls -l % | more", "mkdir %", "rm %", "rm % %", "mv % %", "cd %", "cd", "cd ..",
    "clear", "echo %", "echo % > %", "echo *", "echo %* ?", "date", "nope %", "nope | cat", "rm *.none", "ls > % | cat",
    "rnd", "out", "out > %", "tty", "tty > %", "in < %", "cat % | in", "in", "rtc", "frames", "naps", "spin", "crash", "key",
    "full", "req", "big", "bad", "frames > %", "crash | cat", "/bin/echo.asm %", "./%", "/%", "mon", "mon %", "mon /bin/key.asm",
    "vi %", "more %", "ls /dev", "cat /dev/rtc", "cat /dev/null", "cat < /dev/null", "ls > /dev/null", "ls > /dev/stderr",
    "cat > %", "sleep 1", "", "   ", "ls |", "| ls", "ls >",
];

#[rustfmt::skip]
const WORDS: &[&str] = &["a", "b", "c.txt", "d", "d/x", "d/new", "long.txt", "hi.asm", "img", "none", "../a", "/a", "/bin", ".", "out", ".hid", "e f"];

/// Keys that end whatever waits for them.
#[rustfmt::skip]
const KEYS: &[&str] = &["q", "x", " ", "\r", "\x03", "\x04", "hello\r\x04", ":q!\r", "ihi\x1b:wq\r", "R\r", "X\r", "Q\r", "\x1b[A", "\x1b[6~", "ls\r", "\x7f", "300.310\r"];

#[derive(Clone, Default)]
struct Log(Rc<RefCell<Vec<String>>>);

impl Log {
    fn note(&self, text: impl Into<String>) {
        self.0.borrow_mut().push(text.into());
    }
}

struct Hooks {
    log: Log,
    asked: u32,
}

impl RunHooks for Hooks {
    fn start(&mut self, cycles: u64) {
        self.log.note(format!("start@{cycles}"));
        self.asked = 0;
    }

    fn sync(&mut self, cycles: u64) {
        self.log.note(format!("sync@{cycles}"));
    }

    fn interrupted(&mut self) -> bool {
        self.asked += 1;
        self.asked == 9
    }

    fn done(&mut self) {
        self.log.note("done");
    }
}

impl Screen for Log {
    fn enter(&mut self) {
        self.note("enter");
    }

    fn paint(&mut self, _: &Computer) {
        self.note("paint");
    }

    fn leave(&mut self) {
        self.note("leave");
    }
}

struct Poll(Random);

impl Keyboard for Poll {
    fn poll(&mut self) -> Try {
        let v = self.0.draw();
        match (v % 64, v % 8) {
            (1, _) => Try::Closed,
            (_, 0) => Try::Key((v >> 32) as u8),
            _ => Try::Empty,
        }
    }

    fn wait(&mut self) -> Option<u8> {
        None
    }
}

/// A host with a log of all that it tells.
struct Session {
    h: Host,
    out: Rc<RefCell<Vec<u8>>>,
    log: Log,
}

fn flags(c: &Core) -> String {
    let flags = [c.n, c.v, c.d, c.i, c.z, c.c];
    flags
        .map(|flag| if flag { '1' } else { '0' })
        .iter()
        .collect()
}

impl Session {
    fn new(r: &mut Random, options: Options) -> Self {
        let mut computer = Computer::new().unwrap();
        computer.cpu.bus.set_now(|| NOW);
        let log = Log::default();
        let [title, sound, frame] = [(); 3].map(|()| log.clone());
        let options = Options {
            keyboard: Some(Box::new(Poll(Random(r.draw())))),
            screen: Some(Box::new(log.clone())),
            hooks: Some(Box::new(Hooks {
                log: log.clone(),
                asked: 0,
            })),
            title: Some(Box::new(move |name| title.note(format!("title {name}")))),
            advance_sound: Some(Box::new(move |cycles| {
                sound.note(format!("sound@{cycles}"))
            })),
            frame: Some(Box::new(move |c| {
                frame.note(format!("frame@{}", c.cpu.core.cycles))
            })),
            ..options
        };
        let out = Rc::<RefCell<Vec<u8>>>::default();
        let mut h = Host::new(computer, out.clone(), options);
        h.keys(b"");
        Session { h, out, log }
    }

    /// What a line did, and the state it left.
    fn tell(&mut self, what: &str) -> String {
        let c = &self.h.computer.cpu.core;
        let bus = &self.h.computer.cpu.bus;
        let banks = [1, 2, 3].map(|n| bus.bank(n).unwrap());
        let memory = banks
            .iter()
            .fold(digest(FNV_BASIS, &c.memory[..]), |h, bank| {
                digest(h, &bank[..])
            });
        let out = self.out.take();
        let log = self.log.0.take();
        let end = printable(&out[out.len().saturating_sub(60)..]);
        let end = end.split_whitespace().collect::<Vec<_>>().join(" ");
        let user = self.h.registers();
        format!(
            "{}: {:016X} {} {end} A={:02X} X={:02X} Y={:02X} S={:02X} PC={:04X} {} @{} full={} user A={:02X} X={:02X} Y={:02X} PC={:04X} @{} memory {memory:016X} log {} {:016X}",
            printable(what.as_bytes()),
            digest(FNV_BASIS, &out),
            out.len(),
            c.a,
            c.x,
            c.y,
            c.s,
            c.pc,
            flags(c),
            c.cycles,
            self.h.full_screen(),
            user.a,
            user.x,
            user.y,
            user.pc,
            user.cycles,
            log.len(),
            digest(FNV_BASIS, log.join(" ").as_bytes()),
        )
    }
}

fn shell(examples: &Path, r: &mut Random, line: Line) {
    let p = Place::new();
    for name in ["sh.asm", "echo.asm", "date.asm", "vi.asm", "sleep.asm"] {
        let body = fs::read(examples.join("bin").join(name)).unwrap();
        p.write(&format!("root/bin/{name}"), body);
    }
    for name in ["kernal.asm", "os.asm"] {
        let body = fs::read(examples.join("../include").join(name)).unwrap();
        p.write(&format!("include/{name}"), body);
    }
    for (name, body) in programs() {
        p.write(&format!("root/bin/{name}"), body);
    }
    p.write("root/a", "one\ntwo\n");
    p.write("root/b", "");
    p.write("root/c.txt", some(r, 700));
    p.write("root/d/x", "x");
    p.write("root/.hid", "hidden");
    p.write("root/long.txt", "a line of a long file\n".repeat(60));
    p.write(
        "root/hi.asm",
        "* = $0A00\n  LDA #$48\n  JSR $FDED\n  LDA #$0D\n  JMP $FDED\n",
    );
    p.write("root/img", b"\x00\x0a\xa9\x2a\x60");
    let mut f = p.mount();
    f.native_build = r.below(4) == 0;
    // Drawn before the session's keys, as Go evaluates its options.
    let typed = pick(r, &["", "ls\r"]).into();
    let options = Options {
        fs: Some(f),
        start: Some(SHELL),
        typed,
        ..Options::default()
    };
    let mut s = Session::new(r, options);
    line(&p.hide(&s.tell("boot")));
    for i in 0..SHELL_LINES {
        let mut what = pick(r, LINES).to_owned();
        while what.contains('%') {
            what = what.replacen('%', pick(r, WORDS), 1);
        }
        s.h.type_line(&what);
        line(&p.hide(&s.tell(&what)));
        for _ in 0..r.below(4) {
            let keys = pick(r, KEYS);
            s.h.keys(keys.as_bytes());
            line(&p.hide(&s.tell(keys)));
        }
        if i % 10 == 9 {
            line(&format!("tree {:016X}", p.tree()));
        }
    }
    drop(s);
    line(&format!("tree {:016X}", p.tree()));
}

#[rustfmt::skip]
const COMMANDS: &[&str] = &[
    "R", "%", "%.&", "%: %%", "%: LDA #%%", "%: JMP %", "%: STA %", "RTS", "NOP", "D %", "D %.&", "G A00", "A00G", "G %",
    "A00: A2 05 CA D0 FD 60", "A00: EA 4C 01 0A", "A00: 00", "A00: 02", "A00: A9 01 48 60", "A00: 20 E4 FF 60", "",
    "1/%", "2/%: 01 02", "3/%.&", "0/%", "CLS", "zz", "T", "%:%", "A = $%", "PRINT", "?", "A00: 20 ED FD 60",
];

fn resident(r: &mut Random, line: Line) {
    let mut s = Session::new(r, Options::default());
    line(&s.tell("start"));
    for _ in 0..MONITOR_LINES {
        let mut what = pick(r, COMMANDS).to_owned();
        let mut n = r.below(0x10000);
        while what.contains('%') {
            n = r.below(0x1000);
            if r.below(4) == 0 {
                n = r.below(0x10000);
            }
            what = what.replacen('%', &format!("{n:X}"), 1);
        }
        // The end of a range.
        let end = (n + r.below(0x60)) & 0xffff;
        what = what.replacen('&', &format!("{end:X}"), 1);
        s.h.type_line(&what);
        line(&s.tell(&what));
    }
}

/// Runs whole sessions on input that ends.
fn piped(_: &mut Random, line: Line) {
    for (input, cycle_limit, start) in [
        ("", 0, None),
        ("300.30F\nR\nX\n", 0, None),
        ("A00: 4C 00 0A\nG A00\nR\n", 0, None),
        ("A00: 4C 00 0A\n\nG A00\nR\n0.F\n", 5_000_000, None),
        ("\x1b[A12\x7f\n", 0, None),
        ("D 0.FFFF\n", 20_000_000, None),
        ("q", 0, Some(SHELL)),
    ] {
        let out = Rc::<RefCell<Vec<u8>>>::default();
        let options = Options {
            cycle_limit,
            start,
            ..Options::default()
        };
        let h = go65_monitor::start(
            Computer::new().unwrap(),
            Cursor::new(input),
            out.clone(),
            options,
        );
        let out = out.borrow();
        let shown = (printable(input.as_bytes()), sum(&out), printable(&out));
        let cycles = h.computer.cpu.core.cycles;
        line(&format!(
            "{} {cycle_limit}: {} {} @{cycles}",
            shown.0, shown.1, shown.2
        ));
    }
}

/// Sorted by name.
const SOURCES: [(&str, &str); 10] = [
    (
        "big.c",
        "static char big[0xC000];\nint main(void) { return big[0]; }\n",
    ),
    (
        "dots.c",
        "#include \"../outside/out.h\"\nint main(void) { return 0; }\n",
    ),
    ("error.c", "#error \"stop here\"\n"),
    (
        "link.c",
        "#include \"link.h\"\nint main(void) { return 0; }\n",
    ),
    (
        "none.c",
        "#include \"none.h\"\nint main(void) { return 0; }\n",
    ),
    ("ok.c", "int main(void) { return 0; }\n"),
    (
        "stdio.c",
        "#include <stdio.h>\n#include \"sub/v.h\"\nint main(void) { printf(\"%d\\n\", V); return 0; }\n",
    ),
    ("syntax.c", "int main( {\n"),
    ("undef.c", "int f(void);\nint main(void) { return f(); }\n"),
    ("warning.c", "int main(void) { int x; return 0; }\n"),
];

fn compiles(toolchain: &Path, examples: &Path, line: Line) {
    let p = Place::new();
    p.write("root/sub/v.h", "#define V 7\n");
    p.write("outside/out.h", "secret here;\n");
    p.link("../outside/out.h", "root/link.h");
    for (name, body) in SOURCES {
        p.write(&format!("root/{name}"), body);
    }
    let mut compile = |name: &str, dir: &Path, root: Option<PathBuf>, source: &Path| {
        let dir = dir.to_owned();
        let got = match (Toolchain { dir, root }).compile(source) {
            Ok(image) => sum(&image),
            Err(err) => p.hide(&err.to_string()),
        };
        line(&format!("{name}: {got}"));
    };
    for name in SOURCES.iter().map(|(name, _)| *name).chain(["missing.c"]) {
        let source = p.join(&format!("root/{name}"));
        compile(name, toolchain, None, &source);
        compile(
            &format!("{name} confined"),
            toolchain,
            Some(p.join("root")),
            &source,
        );
    }
    compile(
        "outside",
        toolchain,
        Some(p.join("outside")),
        &p.join("root/ok.c"),
    );
    compile("nowhere", &p.join("none"), None, Path::new("x.c"));
    for name in ["hello.c", "bin/snake.c", "bin/date.c", "bin/cecho.c"] {
        compile(
            name,
            toolchain,
            Some(examples.to_owned()),
            &examples.join(name),
        );
    }
}

fn run() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let (mut only, mut toolchain, mut cache, mut rest) = (None, None, None, Vec::new());
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-block" => only = args.next(),
            "-cc" => toolchain = args.next().map(PathBuf::from),
            "-cache" => cache = args.next(),
            _ => rest.push(PathBuf::from(arg)),
        }
    }
    let [path] = &rest[..] else {
        return Err(io::Error::other(
            "usage: sessiontrace [-block name] [-cc toolchain] examples",
        ));
    };
    if let (Some(cache), Some(dir)) = (cache, &toolchain) {
        let dir = dir.clone();
        let image = Toolchain { dir, root: None }.compile_cached(path, Path::new(&cache));
        return io::stdout().write_all(&image.map_err(io::Error::other)?);
    }
    let examples = path.canonicalize()?;
    go65_trace::run(only, |t| {
        for i in 0..FILE_BLOCKS {
            t.block(&format!("files {i}"), files)?;
        }
        for i in 0..LOAD_BLOCKS {
            t.block(&format!("loads {i}"), loads)?;
        }
        for i in 0..SHELL_BLOCKS {
            t.block(&format!("shell {i}"), |r, line| shell(&examples, r, line))?;
        }
        for i in 0..MONITOR_BLOCKS {
            t.block(&format!("monitor {i}"), resident)?;
        }
        t.block("piped", piped)?;
        if let Some(toolchain) = toolchain {
            let toolchain = toolchain.canonicalize()?;
            t.block("compiles", |_, line| compiles(&toolchain, &examples, line))?;
        }
        Ok(())
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("sessiontrace: {err}");
            ExitCode::FAILURE
        }
    }
}
