//! A shell without a window, on a root of its own.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use six_computer::Computer;
use six_monitor::{Host, Options, SHELL};
use six_osfs::Fs;

pub struct Session {
    host: Host,
    out: Rc<RefCell<Vec<u8>>>,
}

/// The image of the shell of a root.
pub fn shell(root: &Path, include: Option<&Path>) -> Result<Vec<u8>, String> {
    let mut fs = Fs::open(root)?;
    fs.include_dir = include.map(Path::to_owned);
    let memory = Computer::new().cpu.core.memory;
    let name: &[u8] = if root.join("bin/sh").is_file() {
        b"/bin/sh"
    } else {
        b"/bin/sh.asm"
    };
    let image = fs.image(&memory, name);
    image.map_err(|refusal| match refusal.text.as_str() {
        "" => format!("no /bin/sh: error {}", u8::from(refusal.errno)),
        text => format!("no /bin/sh: {text}"),
    })
}

impl Session {
    /// Boots the shell of a root.
    pub fn open(root: &Path, include: Option<&Path>) -> Result<Self, String> {
        let mut fs = Fs::open(root)?;
        fs.include_dir = include.map(Path::to_owned);
        let out = Rc::<RefCell<Vec<u8>>>::default();
        let options = Options {
            fs: Some(fs),
            start: Some(SHELL),
            ..Options::default()
        };
        let mut host = Host::new(Computer::new(), out.clone(), options);
        host.keys(b"");
        Ok(Session { host, out })
    }

    /// Enters a line, and gives what was printed between it and the next
    /// prompt. A program that waits for a key instead is an error, as no tool
    /// does.
    pub fn enter(&mut self, line: &[u8]) -> String {
        self.out.borrow_mut().clear();
        self.host.keys(&[line, b"\r"].concat());
        let out = self.out.borrow();
        let text = String::from_utf8_lossy(&out);
        let mut lines: Vec<_> = text.lines().skip(1).collect();
        if !text.ends_with("$ ") {
            lines.push("the program did not return");
        } else {
            lines.pop();
        }
        lines.join("\n")
    }
}
