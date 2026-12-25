//! The machine, the session and the root of one scenario.

use std::cell::RefCell;
use std::fs;
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::sync::OnceLock;

use go65_assemble::{Options as Sources, assemble_overlays};
use go65_cc::Toolchain;
use go65_computer::Computer;
use go65_cpu::Cpu;
use go65_monitor::{Host, Options, Registers, SHELL, start};
use go65_osfs::{Fs, build_image};
use go65_testroot::{Root, repository, shell};

use crate::sound::{Listener, Recorder};

/// The library that mcc links programs with.
const LIBRARY: [&str; 14] = [
    "crt.asm",
    "stdio.asm",
    "stdio.h",
    "string.asm",
    "string.h",
    "stdlib.asm",
    "stdlib.h",
    "go65.asm",
    "go65.h",
    "go65.def",
    "go65sys.asm",
    "go65sys.h",
    "ovfile.asm",
    "ovnone.asm",
];
const MCC: [&str; 9] = [
    "bin/mcc.c",
    "src/mcc/bank.c",
    "src/mcc/names.c",
    "src/mcc/types.c",
    "src/mcc/lex.c",
    "src/mcc/sym.c",
    "src/mcc/gen.c",
    "src/mcc/const.c",
    "src/mcc/parse.c",
];
const ASM: [&str; 5] = [
    "bin/asm.c",
    "src/asm/optab.c",
    "src/asm/sym.c",
    "src/asm/read.c",
    "src/asm/enc.c",
];
/// The programs of a native build (ADR 0100).
const TOOLS: [&str; 5] = ["run", "cc", "asm", "cpp", "mcc"];

pub fn toolchain(dir: PathBuf) -> Toolchain {
    Toolchain { dir, root: None }
}

/// The images of the tools, which cc65 builds once.
fn tool_image(at: usize) -> &'static [u8] {
    static IMAGES: [OnceLock<Vec<u8>>; TOOLS.len()] = [const { OnceLock::new() }; TOOLS.len()];
    IMAGES[at].get_or_init(|| {
        let source = repository().join(format!("examples/bin/{}.c", TOOLS[at]));
        let cc = toolchain(repository().join("tools/cc65"));
        cc.compile(&source).unwrap()
    })
}

pub struct World {
    /// The machine until a session has it.
    computer: Option<Computer>,
    session: Option<Host>,
    /// The root is mounted. The shell boots when it is first needed.
    mounted: bool,
    root: Option<Root>,
    native: bool,
    /// The directory of cc65.
    pub cc65: PathBuf,
    /// How the shell's session is set up beyond its root.
    pub options: Options,
    pub out: Rc<RefCell<Vec<u8>>>,
    /// Where the output of the last command starts.
    mark: usize,
    /// The cycle total when the last command was entered.
    pub since: u64,
    pub recorder: Option<Rc<RefCell<Recorder>>>,
}

impl Default for World {
    fn default() -> Self {
        World {
            computer: Some(Computer::new().unwrap()),
            session: None,
            mounted: false,
            root: None,
            native: false,
            cc65: repository().join("tools/cc65"),
            options: Options::default(),
            out: Rc::default(),
            mark: 0,
            since: 0,
            recorder: None,
        }
    }
}

impl World {
    /// The session: the monitor's, or the shell's once a root is mounted.
    pub fn host(&mut self) -> &mut Host {
        if self.session.is_none() {
            let computer = self.computer.take().unwrap();
            let mut options = std::mem::take(&mut self.options);
            if self.mounted {
                options.fs = Some(self.mount_fs());
                options.start = Some(SHELL);
            }
            let mut host = Host::new(computer, self.out.clone(), options);
            if self.mounted {
                host.keys(b"");
            }
            self.session = Some(host);
        }
        self.session.as_mut().unwrap()
    }

    pub fn computer(&mut self) -> &mut Computer {
        if self.mounted || self.session.is_some() {
            return &mut self.host().computer;
        }
        self.computer.as_mut().unwrap()
    }

    /// As the user of the monitor has them, if there is one.
    pub fn registers(&mut self) -> Registers {
        match &self.session {
            Some(host) => host.registers(),
            None => Registers::of(&self.computer().cpu.core),
        }
    }

    pub fn cycles(&mut self) -> u64 {
        self.computer().cpu.core.cycles
    }

    /// The memory of a bank: 1 is the text bank, 2 and 3 the hires pages (ADR
    /// 0067).
    pub fn bank(&mut self, n: u8) -> &mut [u8] {
        let bank = self.computer().cpu.bus.bank_mut(n);
        &mut bank.expect("no such bank")[..]
    }

    pub fn screen_row(&mut self, row: usize) -> String {
        let at = 0x0400 + row * 80;
        let row = &self.computer().cpu.bus.text()[at..at + 80];
        String::from_utf8_lossy(row).trim_end_matches(' ').into()
    }

    pub fn record(&mut self, samples: bool) {
        let recorder = if samples {
            Recorder::with_samples(self.cycles())
        } else {
            Recorder::default()
        };
        let recorder = Rc::new(RefCell::new(recorder));
        let listener = Listener(recorder.clone());
        self.computer().cpu.bus.set_sound(Some(Box::new(listener)));
        self.recorder = Some(recorder);
    }

    pub fn workspace(&mut self) {
        self.root = Some(Root::empty());
    }

    pub fn root(&self) -> &Root {
        self.root.as_ref().expect("there is no workspace")
    }

    /// Makes the workspace the root of a shell.
    pub fn mount(&mut self) {
        if self.mounted {
            return;
        }
        if self.root.is_none() {
            self.workspace();
        }
        if !self.root().exists("bin/sh.asm") {
            self.root().write("bin/sh.asm", shell());
        }
        self.mounted = true;
        // The shell takes the machine over from the monitor.
        if let Some(host) = self.session.take() {
            self.computer = Some(host.computer);
        }
    }

    fn mount_fs(&self) -> Fs {
        let mut fs = Fs::open(self.root().path()).unwrap();
        let cc = toolchain(self.cc65.clone());
        fs.compile = Some(Box::new(move |source| {
            cc.compile(source).map_err(|err| err.to_string())
        }));
        fs.include_dir = Some(repository().join("include"));
        fs.native_build = self.native;
        fs
    }

    /// Lets the machine build programs with its own tools (ADR 0100).
    pub fn native_on(&mut self) {
        self.mount();
        assert!(self.session.is_none(), "the shell runs already");
        self.native = true;
    }

    pub fn native_build(&mut self) {
        self.mount();
        self.library();
        for (at, name) in TOOLS.iter().enumerate() {
            self.root().write(&format!("bin/{name}"), tool_image(at));
        }
        self.native_on();
    }

    /// Enters a line for the shell.
    pub fn command(&mut self, line: &str) {
        self.mount();
        self.host();
        self.mark = self.out.borrow().len();
        self.since = self.cycles();
        self.host().type_line(line);
    }

    /// Runs a session of its own on input that ends.
    pub fn limited_session(&mut self, limit: u64, input: String) {
        self.mount();
        self.host();
        self.mark = self.out.borrow().len();
        self.since = self.cycles();
        let options = Options {
            fs: Some(self.mount_fs()),
            start: Some(SHELL),
            cycle_limit: limit,
            ..Options::default()
        };
        let computer = self.session.take().unwrap().computer;
        let input = Cursor::new(input.into_bytes());
        self.session = Some(start(computer, input, self.out.clone(), options));
    }

    /// Everything the session printed.
    pub fn output(&mut self) -> String {
        self.host();
        String::from_utf8_lossy(&self.out.borrow()).into_owned()
    }

    /// What came after the last command was entered.
    pub fn shown(&mut self) -> String {
        self.host();
        String::from_utf8_lossy(&self.out.borrow()[self.mark..]).into_owned()
    }

    /// Lets the program go on past its frames, with no key, until the shell
    /// prompts again.
    pub fn finish(&mut self) {
        for _ in 0..100_000 {
            if self.out.borrow()[self.mark..].ends_with(b"$ ") {
                return;
            }
            self.host().keys(b"");
        }
        panic!("the program is still running");
    }

    /// Lets the program go on for a time, with no key.
    pub fn go_on(&mut self, cycles: u64) {
        let end = self.cycles() + cycles;
        while self.cycles() < end {
            let before = self.cycles();
            self.host().keys(b"");
            assert_ne!(self.cycles(), before, "the program is not running");
        }
    }

    fn examples(&self, names: &[&str], under: &str) {
        for name in names {
            let to = format!("{under}{name}");
            self.root().copy(&format!("examples/{name}"), &to);
        }
    }

    fn library(&self) {
        self.examples(
            &LIBRARY
                .map(|name| format!("lib/mcc/{name}"))
                .each_ref()
                .map(|s| &**s),
            "",
        );
    }

    /// Puts the compiler, its sources and its library where mcc expects them
    /// (ADR 0086).
    pub fn mini_c(&self) {
        self.mini_c_source("");
        self.examples(&["bin/cpp.c"], "");
        self.library();
    }

    /// Puts the source of the compiler elsewhere, so that mcc can compile it
    /// without writing beside the /bin/mcc that runs (ADR 0090).
    pub fn mini_c_source(&self, under: &str) {
        self.examples(&MCC, under);
    }

    pub fn make(&self) {
        self.mini_c();
        self.examples(&["bin/make.c"], "");
    }

    pub fn assembler(&self) {
        self.examples(&ASM, "");
    }

    pub fn system_includes(&self) {
        let mut found = 0;
        for file in fs::read_dir(repository().join("include")).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            if name.ends_with(".asm") {
                let name = format!("include/{name}");
                self.root().copy(&name, &name);
                found += 1;
            }
        }
        assert!(found > 0, "no include files");
    }

    /// Copies an assembly program, and points its includes at the repository.
    pub fn program(&self, from: &str, includes: &str, to: &str) {
        let source = fs::read_to_string(repository().join(from)).unwrap();
        // An absolute include would be read from the root (ADR 0086).
        let to_path = self.root().join(to);
        let up = |c: &Component| matches!(c, Component::Normal(_));
        let depth = to_path.parent().unwrap().components().filter(up).count();
        let include = repository().join("include");
        let include = include.strip_prefix("/").unwrap().to_str().unwrap();
        let there = format!("\"{}{include}/", "../".repeat(depth));
        let source = source.replace(&format!("\"{includes}"), &there);
        self.root().write(to, source);
    }

    /// Checks that an image holds what the host assembler writes for a source.
    pub fn image_is_of(&self, image: &str, source: &str) {
        let body = self.bytes(image);
        let path = self.root().join(source);
        let mut c = Cpu::new();
        let options = Sources {
            dir: path.parent(),
            root: Some(self.root().path()),
            allow: None,
        };
        let (origin, segments) = assemble_overlays(&mut c, &self.bytes(source), &options).unwrap();
        let start = usize::from(origin);
        let memory = &c.core.memory;
        if !segments.is_empty() {
            assert!(body.len() >= 8, "{image} is no extended image");
            let end = start + usize::from(u16::from_le_bytes([body[4], body[5]]));
            let want = build_image(origin, &memory[start..end], origin, &segments);
            assert!(body == want, "{image} is not the image the host builds");
            return;
        }
        assert!(body.len() >= 2, "{image} is no image");
        let loads = u16::from_le_bytes([body[0], body[1]]);
        assert_eq!(loads, origin, "{image} starts elsewhere");
        let end = start + body.len() - 2;
        let differs = (start..end).find(|&at| body[at - start + 2] != memory[at & 0xffff]);
        assert_eq!(differs, None, "{image} differs at an address");
        // Nothing the host wrote may be missing from the end of the image.
        let after = end..(end + 256).min(memory.len());
        let missing = after.clone().find(|&at| memory[at] != 0);
        assert_eq!(missing, None, "{image} ends before an address");
    }

    pub fn bytes(&self, name: &str) -> Vec<u8> {
        fs::read(self.root().join(name)).unwrap_or_else(|err| panic!("{name}: {err}"))
    }

    pub fn text(&self, name: &str) -> String {
        String::from_utf8_lossy(&self.bytes(name)).into_owned()
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root().join(Path::new(name).to_str().unwrap())
    }
}
