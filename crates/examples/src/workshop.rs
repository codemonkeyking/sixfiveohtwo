use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use go65_computer::Computer;
use go65_monitor::{Host, Options, SHELL};
use go65_osfs::Fs;

use crate::{Compiler, Root, bin, repository};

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
        let root = Root::with_shell(&[("bin/prog.c", fs::read(source).unwrap())]);
        for tool in ["cpp", "mcc", "asm"] {
            let image = Compiler::Cc65.build(&bin(&format!("{tool}.c")));
            root.write(&format!("bin/{tool}"), &image[..]);
        }
        let examples = repository().join("examples");
        copy_all(&root, source.parent().unwrap(), "bin", ".h");
        copy_all(&root, &examples.join("lib/mcc"), "lib/mcc", "");
        copy_all(&root, &examples.join("lib/xmas"), "lib/xmas", ".h");
        for dir in ["src/asm", "src/cc", "src/mcc"] {
            copy_all(&root, &examples.join(dir), dir, ".c");
        }
        let out = Rc::<RefCell<Vec<u8>>>::default();
        let options = Options {
            fs: Some(Fs::open(root.path()).unwrap()),
            start: Some(SHELL),
            ..Options::default()
        };
        let mut host = Host::new(Computer::new().unwrap(), out.clone(), options);
        host.keys(b"");
        Workshop { host, root, out }
    }

    /// One with a source that is not in the repository.
    pub fn with_source(source: &str) -> Self {
        let root = Root::new(&[("prog.c", source)]);
        Workshop::new(&root.join("prog.c"))
    }

    /// Builds /prog from the source, with options for mcc.
    pub fn build(mut self, options: &str) -> Self {
        let mut out = String::new();
        for line in [
            "cpp bin/prog.c > prog.i",
            &format!("mcc {options} prog.i"),
            "asm prog.asm",
        ] {
            out += &self.enter(line);
        }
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
