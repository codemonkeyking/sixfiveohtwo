//! What the app holds, and that it runs without cc65 and the repository.

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use six::App;
use six_assemble::hostfile::TempDir;
use six_bundle::{Contents, repository, tracked};
use six_computer::Computer;
use six_monitor::{Host, Options, SHELL};
use six_osfs::Fs;
use six_testroot::Root;

/// An app with all examples, built once.
static APP: LazyLock<TempDir> = LazyLock::new(|| {
    let dir = TempDir::new("six-app-").unwrap();
    let names = |dir| tracked(&repository(), dir).unwrap();
    let contents = Contents {
        examples: (&repository().join("examples"), &names("examples")),
        include: (&repository().join("include"), &names("include")),
        cc65: &repository().join("tools/cc65"),
        out: &dir.path().join("six.app/Contents/Resources"),
    };
    contents.prepare().unwrap();
    dir
});

/// A home where the app was started, and its shell.
struct Session {
    home: Root,
    host: Host,
    out: Rc<RefCell<Vec<u8>>>,
}

impl Session {
    fn new() -> Self {
        let home = Root::empty();
        let exe = APP.path().join("six.app/Contents/MacOS/six");
        let app = App::find(&exe, &[]).expect("an app");
        let launch = app.launch(home.path()).unwrap();
        let mut fs = Fs::open(&launch.root.unwrap()).unwrap();
        fs.include_dir = launch.include;
        fs.native_build = true;
        // What the host has to build would fail.
        fs.compile = None;
        let out = Rc::<RefCell<Vec<u8>>>::default();
        let options = Options {
            fs: Some(fs),
            start: Some(SHELL),
            ..Options::default()
        };
        let mut host = Host::new(Computer::new().unwrap(), out.clone(), options);
        host.keys(b"");
        Session { home, host, out }
    }

    fn enter(&mut self, line: &str) -> String {
        self.out.borrow_mut().clear();
        self.host.type_line(line);
        String::from_utf8_lossy(&self.out.borrow()).into_owned()
    }
}

#[test]
fn every_program_has_an_image_that_is_fresh() {
    let root = APP.path().join("six.app/Contents/Resources/root");
    let mut session = Session::new();
    let mut seen = 0;
    for dir in ["", "bin", "mcc"] {
        for file in fs::read_dir(root.join(dir)).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            let stem = name.strip_suffix(".c").or(name.strip_suffix(".asm"));
            let Some(stem) = stem.filter(|_| !name.starts_with('.')) else {
                continue;
            };
            seen += 1;
            let path = Path::new(dir).join(stem);
            let path = path.to_str().unwrap();
            if root.join(path).is_file() {
                continue; // a tool, or a part of the shell
            }
            assert!(root.join(format!("{path}.img")).is_file(), "{path}");
            // cc -u is silent when nothing is stale.
            let line = format!("cc -u -o /{path}.img /{dir}/{name}").replace("//", "/");
            assert_eq!(session.enter(&line), format!("{line}\n/$ "));
        }
    }
    assert!(seen > 45, "{seen}");
}

#[test]
fn the_shell_runs_and_builds_programs() {
    let mut session = Session::new();
    let out = session.enter("date");
    assert!(!out.contains("asm -o"), "{out}");
    assert!(session.enter("cc -o hi hello.c").contains("cpp hello.c"));
    assert_eq!(session.enter("./hi"), "./hi\nHELLO\n/$ ");
    for name in six_osfs::COMMANDS {
        let image = format!("Documents/six/bin/{name}");
        assert!(session.home.join(&image).is_file(), "{name}");
    }
    let out = session.enter("ls | grep hello.c");
    assert!(out.ends_with("\nhello.c\n/$ "), "{out}");
    // An edited source is built again, one from the app is not.
    let file = session.home.join("Documents/six/bin/echo.asm");
    let source = fs::read_to_string(&file).unwrap() + "\n; mine\n";
    fs::write(&file, source).unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    let edited = fs::File::options().write(true).open(&file).unwrap();
    edited.set_modified(later).unwrap();
    assert!(session.enter("echo a").contains("asm -o /bin/echo.img"));
    // The startup screen comes at once, and waits.
    let out = session.enter("splash");
    assert!(
        !out.contains("run /bin") && !out.contains("not found"),
        "{out}"
    );
}

#[test]
fn a_source_that_does_not_build_is_named() {
    let examples = Root::empty();
    let mut names = Vec::new();
    for name in tracked(&repository(), "examples").unwrap() {
        if name.contains('/') && !name.ends_with(".mp3") && !name.starts_with("mcc/") {
            let mut tool = vec!["asm", "cc", "cpp", "make", "mcc", "run", "sh", "splash"];
            tool.extend(six_osfs::COMMANDS);
            let stem = name
                .strip_prefix("bin/")
                .and_then(|name| name.split('.').next());
            if stem.is_none_or(|stem| tool.contains(&stem)) {
                examples.copy(&format!("examples/{name}"), &name);
                names.push(name);
            }
        }
    }
    examples.write("bad.c", "int main(void) { return +; }\n");
    names.push("bad.c".into());
    let out = Root::empty();
    let contents = Contents {
        examples: (examples.path(), &names),
        include: (
            &repository().join("include"),
            &tracked(&repository(), "include").unwrap(),
        ),
        cc65: &repository().join("tools/cc65"),
        out: out.path(),
    };
    let err = contents.prepare().unwrap_err();
    assert!(err.starts_with("bad.c: "), "{err}");
    assert!(!out.exists("files.txt"));
}

#[test]
fn a_missing_cc65_is_named() {
    let out = Root::empty();
    let names = tracked(&repository(), "examples").unwrap();
    let contents = Contents {
        examples: (&repository().join("examples"), &names),
        include: (Path::new("."), &[]),
        cc65: Path::new("/no/cc65"),
        out: out.path(),
    };
    let err = contents.prepare().unwrap_err();
    assert!(err.contains("cc65 not found: /no/cc65"), "{err}");
}
