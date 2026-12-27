//! Starting from an app of macOS (ADR 0150), without one.
mod common;

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use common::*;
use six::{App, Build, dialog};
use six_testroot::Root;

/// An app and a home, which starts without files.
struct Mac {
    dir: Root,
}

impl Mac {
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = Root::new(&[("home/", "")]);
        let mac = Mac { dir };
        mac.version(files);
        mac
    }

    fn resources(&self) -> PathBuf {
        self.dir.join("six.app/Contents/Resources")
    }

    /// Puts another version of the app in the place of the last one.
    fn version(&self, files: &[(&str, &str)]) {
        let _ = fs::remove_dir_all(self.resources());
        self.dir.write("six.app/Contents/Resources/include/", "");
        let mut list = String::new();
        for (name, body) in files {
            let path = format!("six.app/Contents/Resources/root/{name}");
            self.dir.write(&path, body);
            list += &format!("{} {name}\n", six::digest(body.as_bytes()));
        }
        self.dir.write("six.app/Contents/Resources/files.txt", list);
    }

    fn app(&self) -> Option<App> {
        App::find(&self.dir.join("six.app/Contents/MacOS/six"), &[])
    }

    fn start(&self) -> Result<six::Launch, String> {
        self.app().unwrap().launch(&self.dir.join("home"))
    }

    fn path(&self, name: &str) -> PathBuf {
        let root = self.dir.join("home/Documents/six");
        if name.is_empty() {
            return root;
        }
        root.join(name)
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.path(name)).ok()
    }

    fn write(&self, name: &str, body: &str) {
        self.dir.write(&format!("home/Documents/six/{name}"), body);
    }

    fn record(&self) -> PathBuf {
        let name = "home/Library/Application Support/six/installed";
        self.dir.join(name)
    }

    /// Makes a file of the root older, as if it had been there for long.
    fn age(&self, name: &str) {
        let long_ago = SystemTime::now() - Duration::from_secs(1000);
        let file = fs::File::options().write(true).open(self.path(name));
        file.unwrap().set_modified(long_ago).unwrap();
    }

    fn time(&self, name: &str) -> SystemTime {
        fs::metadata(self.path(name)).unwrap().modified().unwrap()
    }
}

#[test]
fn an_app_is_a_bundle_without_arguments() {
    let mac = Mac::new(&[("a.txt", "a")]);
    assert!(mac.app().is_some());
    let exe = mac.dir.join("six.app/Contents/MacOS/six");
    assert!(App::find(&exe, &[OsString::from("-h")]).is_none());
    for other in ["target/release/six", "six.app/Contents/Other/six", "six"] {
        assert!(App::find(&mac.dir.join(other), &[]).is_none(), "{other}");
    }
    fs::remove_dir_all(mac.resources().join("root")).unwrap();
    assert!(mac.app().is_none());
    assert!(!mac.path("").exists());
}

#[test]
fn an_app_boots_the_shell_in_documents() {
    let mac = Mac::new(&[("bin/a.txt", "a"), ("b.txt", "b")]);
    let launch = mac.start().unwrap();
    assert_eq!(launch.root, Some(mac.path("")));
    assert_eq!(launch.include, Some(mac.resources().join("include")));
    assert_eq!(launch.build, Some(Build::Native));
    assert!(launch.files.is_empty() && !launch.headless);
    assert_eq!(mac.read("bin/a.txt").as_deref(), Some("a"));
    assert_eq!(mac.read("b.txt").as_deref(), Some("b"));
    let mode = fs::metadata(mac.path("b.txt")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o644);
    assert_eq!(mac.time("bin/a.txt"), mac.time("b.txt"));
    // Nothing else is left.
    assert_eq!(fs::read_dir(mac.path("")).unwrap().count(), 2);
}

#[test]
fn the_include_directory_of_the_app_is_read() {
    let shell = six_testroot::shell();
    let cat = six_testroot::program("cat");
    let mac = Mac::new(&[("bin/sh.asm", &shell), ("bin/cat.asm", &cat)]);
    let inside = mac.resources().join("include/x.asm");
    fs::write(inside, "from the app\n").unwrap();
    let world = World::typing("cat /include/x.asm\nexit\n");
    let mut launch = mac.start().unwrap();
    (launch.headless, launch.no_beep) = (true, true);
    launch.run(world.system()).unwrap();
    assert!(
        world.output().contains("from the app"),
        "{}",
        world.output()
    );
}

#[test]
fn files_that_were_there_first_stay() {
    let mac = Mac::new(&[("a.txt", "app"), ("b.txt", "b")]);
    mac.write("a.txt", "mine");
    mac.start().unwrap();
    assert_eq!(mac.read("a.txt").as_deref(), Some("mine"));
    assert_eq!(mac.read("b.txt").as_deref(), Some("b"));
    mac.version(&[("a.txt", "app 2"), ("b.txt", "b 2")]);
    mac.start().unwrap();
    assert_eq!(mac.read("a.txt").as_deref(), Some("mine"));
    assert_eq!(mac.read("b.txt").as_deref(), Some("b 2"));
}

#[test]
fn the_same_version_copies_nothing() {
    let mac = Mac::new(&[("a.txt", "a"), ("b.txt", "b")]);
    mac.start().unwrap();
    fs::remove_file(mac.path("a.txt")).unwrap();
    mac.age("b.txt");
    let before = mac.time("b.txt");
    mac.start().unwrap();
    assert_eq!(mac.read("a.txt"), None);
    assert_eq!(mac.time("b.txt"), before);
}

#[test]
fn a_new_version_replaces_what_nobody_changed() {
    let first = [("same", "1"), ("edited", "1"), ("gone", "1"), ("old", "1")];
    let mac = Mac::new(&first);
    mac.start().unwrap();
    mac.write("edited", "mine");
    mac.write("my own", "mine");
    fs::remove_file(mac.path("gone")).unwrap();
    for version in ["2", "3"] {
        let next = ["same", "edited", "gone", "new"].map(|name| (name, version));
        mac.version(&next);
        mac.start().unwrap();
        for (name, want) in [
            ("same", Some(version)),
            ("edited", Some("mine")),
            ("my own", Some("mine")),
            ("gone", None),
            ("new", Some(version)),
            // The version no longer has it.
            ("old", Some("1")),
        ] {
            assert_eq!(mac.read(name).as_deref(), want, "{name} in {version}");
        }
    }
    // An edit that is taken back is no edit.
    mac.write("edited", "1");
    mac.version(&[("edited", "4")]);
    mac.start().unwrap();
    assert_eq!(mac.read("edited").as_deref(), Some("4"));
}

#[test]
fn a_deleted_root_is_made_again() {
    let mac = Mac::new(&[("a.txt", "a")]);
    mac.start().unwrap();
    fs::remove_dir_all(mac.path("")).unwrap();
    mac.start().unwrap();
    assert_eq!(mac.read("a.txt").as_deref(), Some("a"));
}

#[test]
fn an_interrupted_start_goes_on() {
    let mac = Mac::new(&[("a.txt", "1"), ("b.txt", "1")]);
    mac.start().unwrap();
    let old = fs::read(mac.record()).unwrap();
    // The second version came as far as a.txt.
    mac.version(&[("a.txt", "2"), ("b.txt", "2")]);
    mac.start().unwrap();
    mac.write("b.txt", "1");
    fs::write(mac.record(), &old).unwrap();
    mac.start().unwrap();
    assert_eq!(mac.read("b.txt").as_deref(), Some("2"));
    mac.version(&[("a.txt", "3"), ("b.txt", "3")]);
    mac.start().unwrap();
    assert_eq!(mac.read("a.txt").as_deref(), Some("3"));
}

#[test]
fn links_are_not_followed() {
    let mac = Mac::new(&[("a.txt", "a"), ("lib/b.txt", "b")]);
    let other = mac.dir.join("other");
    mac.dir.write("other/x.txt", "a");
    fs::create_dir_all(mac.path("")).unwrap();
    symlink(other.join("x.txt"), mac.path("a.txt")).unwrap();
    symlink(&other, mac.path("lib")).unwrap();
    mac.start().unwrap();
    mac.version(&[("a.txt", "2"), ("lib/b.txt", "2")]);
    mac.start().unwrap();
    assert!(mac.path("a.txt").is_symlink() && mac.path("lib").is_symlink());
    assert_eq!(mac.dir.read("other/x.txt"), "a");
    assert!(!other.join("b.txt").exists());
}

const PROGRAM: [&str; 5] = ["bin/p.c", "bin/p.img", "bin/.p.i", "bin/.p.asm", "bin/.p.d"];

#[test]
fn a_program_is_kept_as_a_whole() {
    let version = |body: &'static str| PROGRAM.map(|name| (name, body));
    for deleted in [false, true] {
        let mac = Mac::new(&version("1"));
        mac.start().unwrap();
        if deleted {
            fs::remove_file(mac.path("bin/p.c")).unwrap();
        } else {
            mac.write("bin/p.c", "mine");
        }
        PROGRAM[1..].iter().for_each(|name| mac.age(name));
        let before = mac.time("bin/p.img");
        mac.version(&version("2"));
        mac.start().unwrap();
        let want = (!deleted).then_some("mine");
        assert_eq!(mac.read("bin/p.c").as_deref(), want);
        for name in &PROGRAM[1..] {
            assert_eq!(mac.read(name).as_deref(), Some("1"), "{name}");
        }
        assert_eq!(mac.time("bin/p.img"), before);
    }
}

#[test]
fn a_new_program_is_not_stale() {
    // Only the comment of the source differs, so the image is the same.
    let mac = Mac::new(&[("p.asm", "1"), ("p.img", "x")]);
    mac.start().unwrap();
    mac.age("p.asm");
    mac.age("p.img");
    mac.version(&[("p.asm", "2"), ("p.img", "x")]);
    mac.start().unwrap();
    assert_eq!(mac.time("p.asm"), mac.time("p.img"));
}

#[test]
fn a_start_without_access_says_where_to_allow_it() {
    let mac = Mac::new(&[("a.txt", "a")]);
    let documents = mac.path("");
    fs::create_dir_all(&documents).unwrap();
    let allow = |mode| fs::set_permissions(&documents, fs::Permissions::from_mode(mode));
    allow(0o000).unwrap();
    let refused = mac.start();
    allow(0o755).unwrap();
    let err = refused.unwrap_err();
    assert!(err.contains(text(&documents)), "{err}");
    assert!(
        err.contains("Privacy & Security > Files & Folders"),
        "{err}"
    );
}

#[test]
fn other_problems_are_named() {
    let mac = Mac::new(&[("a.txt", "a")]);
    fs::create_dir_all(mac.path("").parent().unwrap()).unwrap();
    fs::write(mac.path(""), "a file").unwrap();
    let err = mac.start().unwrap_err();
    assert!(err.contains("Documents/six"), "{err}");
    fs::remove_file(mac.path("")).unwrap();
    fs::remove_file(mac.resources().join("files.txt")).unwrap();
    let err = mac.start().unwrap_err();
    assert!(err.contains("files.txt"), "{err}");
}

#[test]
fn the_dialog_gets_the_message_as_it_is() {
    let message = "-root: open \"a\\b\":\nno 'such' file";
    let command = dialog(message);
    assert_eq!(command.get_program(), Path::new("/usr/bin/osascript"));
    let args: Vec<_> = command.get_args().collect();
    assert_eq!(args[args.len() - 2..], ["--", message]);
    let script = args[..args.len() - 2].join(&OsString::from(" "));
    let script = script.to_str().unwrap();
    assert!(script.contains("display alert") && !script.contains("such"));
}
