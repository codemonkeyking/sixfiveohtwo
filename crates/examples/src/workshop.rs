use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use six_computer::Computer;
use six_monitor::{Host, Options, SHELL};
use six_osfs::Fs;

use crate::{Root, repository};

/// A machine at the shell's prompt with the tools of cc in /bin and a source in
/// /bin/prog.c.
pub struct Workshop {
    pub host: Host,
    pub root: Root,
    out: Rc<RefCell<Vec<u8>>>,
}

/// Copies the files of a directory with this ending.
fn copy_all(root: &Root, from: &Path, to: &str, end: &str) {
    for file in fs::read_dir(from).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_file() && name.ends_with(end) {
            root.write(&format!("{to}/{name}"), fs::read(&path).unwrap());
        }
    }
}

impl Workshop {
    /// The headers beside the source and examples/src come along.
    pub fn new(source: &Path) -> Self {
        Self::limited(source, 0)
    }

    /// One whose session ends after this many cycles, unless they are 0.
    fn limited(source: &Path, cycles: u64) -> Self {
        let root = Root::with_shell(&[("bin/prog.c", fs::read(source).unwrap())]);
        for tool in ["cpp", "mcc", "mcg65", "asm"] {
            root.copy(&format!("examples/bin/{tool}"), &format!("bin/{tool}"));
        }
        let examples = repository().join("examples");
        copy_all(&root, source.parent().unwrap(), "bin", ".h");
        copy_all(&root, &examples.join("lib/mcc"), "lib/mcc", "");
        for dir in [
            "lib/xmas",
            "lib/lunar",
            "lib/rails",
            "lib/realms",
            "lib/dbx",
            "lib/chess",
            "lib/sudoku",
            "lib/tower",
            "lib/ages",
        ] {
            copy_all(&root, &examples.join(dir), dir, "");
        }
        for dir in ["src/asm", "src/cc", "src/mcc"] {
            copy_all(&root, &examples.join(dir), dir, ".c");
        }
        let out = Rc::<RefCell<Vec<u8>>>::default();
        let mut fs = Fs::open(root.path()).unwrap();
        fs.native_build = true;
        let options = Options {
            fs: Some(fs),
            start: Some(SHELL),
            cycle_limit: cycles,
            ..Options::default()
        };
        let mut host = Host::new(Computer::new(), out.clone(), options);
        host.keys(b"");
        Workshop { host, root, out }
    }

    /// One with a source that is not in the repository.
    pub fn with_source(source: &str) -> Self {
        let root = Root::new(&[("prog.c", source)]);
        Workshop::new(&root.join("prog.c"))
    }

    /// One with such a source that may never end.
    pub fn with_risky_source(source: &str, cycles: u64) -> Self {
        let root = Root::new(&[("prog.c", source)]);
        Workshop::limited(&root.join("prog.c"), cycles)
    }

    /// Compiles the source with options for mcc, and gives what the tools print.
    fn compile(&mut self, options: &str) -> String {
        self.enter("cpp bin/prog.c > bin/.prog.i")
            + &self.enter(&format!("mcc {options} bin/.prog.i"))
    }

    /// The assembly that mcc writes with these options.
    pub fn assembly(&mut self, options: &str) -> String {
        let out = self.compile(options);
        let text = fs::read_to_string(self.root.join("bin/.prog.asm"));
        text.unwrap_or_else(|_| panic!("no assembly: {out}"))
    }

    /// Builds /prog from the source, with options for mcc.
    pub fn build(mut self, options: &str) -> Self {
        let out = self.compile(options) + &self.enter("asm -o prog bin/.prog.asm");
        assert!(self.root.exists("prog"), "no program: {out}");
        self
    }

    /// The program that asm wrote.
    pub fn image(&self) -> Vec<u8> {
        fs::read(self.root.join("prog")).unwrap()
    }

    pub fn cycles(&self) -> u64 {
        self.host.computer.cpu.core.cycles
    }

    /// Types a line and gives what the machine prints.
    pub fn enter(&mut self, line: &str) -> String {
        self.out.borrow_mut().clear();
        self.host.type_line(line);
        String::from_utf8_lossy(&self.out.borrow()).into_owned()
    }

    /// Checks what a line prints between its echo and the prompt.
    #[track_caller]
    pub fn wants(&mut self, line: &str, want: &str) {
        assert_eq!(self.enter(line), format!("{line}\n{want}/$ "));
    }
}
