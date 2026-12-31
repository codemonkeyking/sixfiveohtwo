//! The tools of /bin that are written in C. Their images are in the repository,
//! because only they can build themselves (ADR 0159).

use std::collections::BTreeMap;
use std::{fs, thread};

use six_cc::Session;
use six_testroot::install_shell;

use crate::{Root, repository};

/// The programs that build programs, and make.
pub const TOOLS: [&str; 7] = ["mcc", "mcg65", "cpp", "asm", "cc", "run", "make"];

pub type Images = BTreeMap<&'static str, Vec<u8>>;

/// The images of the repository.
pub fn committed() -> Images {
    let dir = repository().join("examples/bin");
    let image = |name| (name, fs::read(dir.join(name)).unwrap_or_default());
    TOOLS.map(image).into()
}

/// Copies the files of examples/ that are in a directory.
fn copy_dir(root: &Root, dir: &str, end: &str) {
    for file in fs::read_dir(repository().join("examples").join(dir)).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        if name.ends_with(end) {
            root.copy(&format!("examples/{dir}/{name}"), &format!("{dir}/{name}"));
        }
    }
}

/// Builds a tool from its source with these tools.
pub fn build(name: &str, tools: &Images) -> Vec<u8> {
    let root = Root::empty();
    install_shell(&root);
    for dir in ["bin", "src/mcc", "src/asm", "src/cc"] {
        copy_dir(&root, dir, ".c");
    }
    copy_dir(&root, "lib/mcc", "");
    for (tool, image) in tools {
        root.write(&format!("bin/{tool}"), image);
    }
    let mut session = Session::open(root.path(), None).unwrap();
    // The halves of the compiler are too big for main memory.
    let halves = ["mcc", "mcg65"];
    let options = if halves.contains(&name) {
        "-overlay "
    } else {
        ""
    };
    for line in [
        format!("cpp bin/{name}.c > /t.i"),
        format!("mcc {options}/t.i"),
        "asm -o /t /t.asm".to_owned(),
    ] {
        let said = session.enter(line.as_bytes());
        assert_eq!(said, "", "{line}");
    }
    fs::read(root.join("t")).unwrap()
}

/// Builds all of them, each in a machine of its own.
pub fn build_all(tools: &Images) -> Images {
    thread::scope(|scope| {
        let start = |name| (name, scope.spawn(move || build(name, tools)));
        let builds: Vec<_> = TOOLS.into_iter().map(start).collect();
        let ended = |(name, build): (_, thread::ScopedJoinHandle<_>)| (name, build.join().unwrap());
        builds.into_iter().map(ended).collect()
    })
}
