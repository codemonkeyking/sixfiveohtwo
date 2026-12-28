//! Sessions on roots that the tests make.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use six_assemble::assemble_file;
use six_computer::Computer;
use six_cpu::Cpu;
use six_keyboard::Try;
use six_monitor::*;
use six_osfs::Fs;
use six_testroot::{Root, install_shell, repository};

pub const HERTZ: u64 = 1_023_000;

pub struct Session {
    pub h: Host,
    pub out: Rc<RefCell<Vec<u8>>>,
    pub root: Root,
}

/// Writes the files into a root with the shell and its commands. @INC@ is the repository's
/// include directory from the directory of a file, because an include that
/// starts with a slash is read from the root (ADR 0086).
pub fn root_with<B: AsRef<[u8]>>(files: &[(&str, B)]) -> Root {
    let root = Root::empty();
    let include = repository().join("include").display().to_string();
    for (name, body) in files {
        let depth = root.join(name).parent().unwrap().components().count() - 1;
        let include = format!("{}{include}", "../".repeat(depth));
        match str::from_utf8(body.as_ref()) {
            Ok(text) => root.write(name, text.replace("@INC@", &include)),
            Err(_) => root.write(name, body),
        }
    }
    install_shell(&root);
    root
}

pub fn mount(dir: &Path) -> Fs {
    let mut fs = Fs::open(dir).unwrap();
    fs.include_dir = Some(repository().join("include"));
    fs
}

pub fn output() -> Rc<RefCell<Vec<u8>>> {
    Rc::default()
}

pub fn text_of(out: &Rc<RefCell<Vec<u8>>>) -> String {
    String::from_utf8_lossy(&out.borrow()).into_owned()
}

/// Boots the shell on a root with these files.
pub fn os<B: AsRef<[u8]>>(files: &[(&str, B)]) -> Session {
    os_with(files, Options::default())
}

pub fn os_with<B: AsRef<[u8]>>(files: &[(&str, B)], mut options: Options) -> Session {
    let root = root_with(files);
    options.fs = Some(mount(root.path()));
    options.start = Some(SHELL);
    boot(root, options)
}

/// A session of the monitor, without files.
pub fn monitor() -> Session {
    boot(Root::empty(), Options::default())
}

pub fn boot(root: Root, options: Options) -> Session {
    let out = output();
    let mut h = Host::new(Computer::new(), out.clone(), options);
    h.keys(b"");
    Session { h, out, root }
}

impl Session {
    pub fn output(&self) -> String {
        text_of(&self.out)
    }

    /// Types a line and gives the output it made.
    pub fn enter(&mut self, line: &str) -> String {
        self.out.borrow_mut().clear();
        self.h.type_line(line);
        self.output()
    }

    /// Types keys and gives the output they made.
    pub fn keys(&mut self, raw: &str) -> String {
        self.out.borrow_mut().clear();
        self.h.keys(raw.as_bytes());
        self.output()
    }

    /// Checks what a shell line prints after its echo, and the prompt.
    #[track_caller]
    pub fn want(&mut self, line: &str, want: &str) {
        self.want_at("/", line, want);
    }

    #[track_caller]
    pub fn want_at(&mut self, dir: &str, line: &str, want: &str) {
        assert_eq!(self.enter(line), format!("{line}\n{want}{dir}$ "));
    }

    pub fn memory(&self, addr: usize) -> u8 {
        self.h.computer.cpu.core.memory[addr]
    }

    pub fn bytes(&self, addr: usize, n: usize) -> &[u8] {
        &self.h.computer.cpu.core.memory[addr..addr + n]
    }

    pub fn poke(&mut self, addr: usize, bytes: &[u8]) {
        self.h.computer.cpu.core.memory[addr..addr + bytes.len()].copy_from_slice(bytes);
    }

    pub fn text_bank(&self) -> &[u8; 0x10000] {
        self.h.computer.cpu.bus.text()
    }

    pub fn bank(&self, n: u8) -> &[u8; 0x10000] {
        self.h.computer.cpu.bus.bank(n).unwrap()
    }

    /// A row of the text page without the blanks at its end.
    pub fn row(&self, r: usize) -> String {
        row(&self.h.computer, r)
    }
}

pub fn row(computer: &Computer, r: usize) -> String {
    let at = 0x0400 + r * 80;
    let cells = &computer.cpu.bus.text()[at..at + 80];
    let text: String = cells
        .iter()
        .map(|&b| char::from(if b == 0 { b' ' } else { b }))
        .collect();
    text.trim_end().into()
}

/// A keyboard from two functions.
pub struct Keys<P, W>(pub P, pub W);

impl<P: FnMut() -> Try, W: FnMut() -> Option<u8>> Keyboard for Keys<P, W> {
    fn poll(&mut self) -> Try {
        self.0()
    }

    fn wait(&mut self) -> Option<u8> {
        self.1()
    }

    fn wait_for(&mut self, _most: Duration) -> Try {
        match self.0() {
            Try::Empty => self.1().map_or(Try::Closed, Try::Key),
            found => found,
        }
    }
}

/// Options with a keyboard that is only polled.
pub fn polled(poll: impl FnMut() -> Try + 'static) -> Options {
    Options {
        keyboard: Some(Box::new(Keys(poll, || None))),
        ..Options::default()
    }
}

/// A keyboard that is waited for, and has these keys.
pub fn typed(keys: &str) -> Option<Box<dyn Keyboard>> {
    let mut keys = keys.to_owned().into_bytes().into_iter();
    Some(Box::new(Keys(|| Try::Empty, move || keys.next())))
}

/// Counts what the hooks are told.
#[derive(Clone, Default)]
pub struct Counts(Rc<CountCells>);

#[derive(Default)]
struct CountCells {
    starts: Cell<u32>,
    syncs: Cell<u32>,
    dones: Cell<u32>,
    break_after: Cell<u32>,
}

impl Counts {
    /// Options with these hooks.
    pub fn options(&self) -> Options {
        Options {
            hooks: Some(Box::new(self.clone())),
            ..Options::default()
        }
    }

    pub fn starts(&self) -> u32 {
        self.0.starts.get()
    }

    pub fn syncs(&self) -> u32 {
        self.0.syncs.get()
    }

    pub fn dones(&self) -> u32 {
        self.0.dones.get()
    }

    /// Interrupts the program when asked for the nth time.
    pub fn break_after(&self, n: u32) {
        self.0.break_after.set(n);
    }
}

impl RunHooks for Counts {
    fn start(&mut self, _: u64) {
        self.0.starts.update(|n| n + 1);
    }

    fn sync(&mut self, _: u64) {
        self.0.syncs.update(|n| n + 1);
    }

    fn interrupted(&mut self) -> bool {
        let left = self.0.break_after.get();
        self.0.break_after.set(left.saturating_sub(1));
        left == 1
    }

    fn done(&mut self) {
        self.0.dones.update(|n| n + 1);
    }
}

/// Records what it is told, and the colors of the page at each paint.
#[derive(Clone, Default)]
pub struct FakeScreen {
    pub calls: Rc<RefCell<Vec<&'static str>>>,
    pub shots: Rc<RefCell<Vec<Vec<u8>>>>,
}

impl FakeScreen {
    pub fn options(&self) -> Options {
        Options {
            screen: Some(Box::new(self.clone())),
            ..Options::default()
        }
    }
}

impl Screen for FakeScreen {
    fn enter(&mut self) {
        self.calls.borrow_mut().push("enter");
    }

    fn paint(&mut self, computer: &Computer) {
        self.calls.borrow_mut().push("paint");
        let colors = computer.cpu.bus.text()[0x0b80..0x1300].to_vec();
        self.shots.borrow_mut().push(colors);
    }

    fn leave(&mut self) {
        self.calls.borrow_mut().push("leave");
    }
}

/// Assembles a source of the repository into a binary of /bin: the load
/// address and the bytes, whose extent is where two memories differ.
pub fn binary_of(path: &str) -> Vec<u8> {
    let [(a, origin), (b, _)] = [0x00, 0xff].map(|fill| {
        let mut c = Cpu::new();
        c.core.memory.fill(fill);
        let origin = assemble_file(&mut c, &repository().join(path)).unwrap();
        (c.core.memory, origin)
    });
    let end = (0..0xd000).rfind(|&at| a[at] == b[at]).unwrap();
    [&origin.to_le_bytes(), &a[usize::from(origin)..=end]].concat()
}

/// Draws a frame at each BRK until there is a key.
pub const FRAMES: &str = "* = $A000\nloop:\n  INC $3000\n  BRK\n  LDA $27\n  BPL loop\n  RTS\n";
