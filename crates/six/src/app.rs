//! Starting from an app of macOS, by a double click: there are no arguments
//! and no terminal, and the shell's root is in the user's Documents
//! (ADR 0150).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::install::{Install, Refusal};
use crate::options::{Build, Launch};

/// The shell's / in the user's home.
const ROOT: &str = "Documents/six";
/// What the last start installed there.
const RECORD: &str = "Library/Application Support/six/installed";

/// The app that the program is part of.
pub struct App {
    resources: PathBuf,
}

impl App {
    /// The app around this executable, if it was started without arguments and
    /// the app holds a root.
    pub fn find(exe: &Path, args: &[OsString]) -> Option<App> {
        let contents = exe.parent()?.parent()?;
        let bundle = contents.parent()?.extension() == Some(OsStr::new("app"));
        let resources = contents.join("Resources");
        let inside = bundle && exe.parent()?.ends_with("Contents/MacOS");
        let starts = args.is_empty() && inside && resources.join("root").is_dir();
        starts.then_some(App { resources })
    }

    /// Brings the root in this home up to date, and gives the launch that boots
    /// the shell in it.
    pub fn launch(&self, home: &Path) -> Result<Launch, String> {
        let root = home.join(ROOT);
        let install = Install {
            files: &self.resources.join("root"),
            list: &self.resources.join("files.txt"),
            root: &root,
            record: &home.join(RECORD),
        };
        install.run().map_err(|err| match err {
            Refusal::Access(text) => format!(
                "{text}. Allow six to use the Documents folder in System Settings > \
                 Privacy & Security > Files & Folders, and open it again."
            ),
            Refusal::Other(text) => text,
        })?;
        Ok(Launch {
            root: Some(root),
            include: Some(self.resources.join("include")),
            build: Some(Build::Native),
            ..Launch::default()
        })
    }
}

/// The command that shows why the app could not start. The message is an
/// argument, so nothing in it is taken as a part of the script.
pub fn dialog(message: &str) -> Command {
    let mut command = Command::new("/usr/bin/osascript");
    for line in [
        "on run argv",
        "display alert \"six cannot run\" message (item 1 of argv) as critical",
        "end run",
    ] {
        command.args(["-e", line]);
    }
    command.args(["--", message]);
    command
}
