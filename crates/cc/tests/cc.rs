//! Compiling, the cache, and what a source may include. They need the cc65 that
//! `make clib` leaves in tools/cc65.

use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use go65_cc::{Error, Toolchain};
use go65_testroot::{Root, repository};

const HOUR: Duration = Duration::from_secs(3600);

fn toolchain() -> Toolchain {
    let toolchain = Toolchain {
        dir: repository().join("tools/cc65"),
        root: None,
    };
    toolchain.check().expect("run make clib");
    toolchain
}

const MAIN: &str = "int main(void) { return 0; }\n";

/// Reports whether this is an image that loads at $0A00.
fn is_image(image: &Result<Vec<u8>, Error>) -> bool {
    matches!(image.as_deref(), Ok([0x00, 0x0a, _, ..]))
}

#[test]
fn an_example_compiles() {
    let image = toolchain().compile(&repository().join("examples/hello.c"));
    assert!(is_image(&image), "{image:?}");
}

#[test]
fn includes_resolve_and_no_files_are_left() {
    let root = Root::new(&[
        (
            "main.c",
            "#include \"val.h\"\nint main(void) { return VAL; }\n",
        ),
        ("val.h", "#define VAL 7\n"),
    ]);
    assert!(is_image(&toolchain().compile(&root.join("main.c"))));
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn errors() {
    let root = Root::new(&[
        ("bad.c", "int main( {\n"),
        (
            "big.c",
            "static char big[0xC000];\nint main(void) { return big[0]; }\n",
        ),
        (
            "undefined.c",
            "int f(void);\nint main(void) { return f(); }\n",
        ),
    ]);
    for (name, want) in [
        ("bad.c", "bad.c(1): Error:"),
        ("big.c", "MAIN"),
        ("undefined.c", "1 unresolved external(s)"),
        ("none.c", "none.c"),
    ] {
        let err = toolchain()
            .compile(&root.join(name))
            .unwrap_err()
            .to_string();
        assert!(err.contains(want), "{name}: {err}");
    }
    let nowhere = Toolchain {
        dir: "/nowhere".into(),
        root: None,
    };
    for err in [
        nowhere.compile(Path::new("x.c")),
        nowhere.compile_cached(Path::new("x.c"), root.path()),
    ] {
        assert_eq!(err.unwrap_err().to_string(), "cc65 not found: /nowhere");
    }
}

/// A compiled program and its cache.
struct Cached {
    toolchain: Toolchain,
    source: Root,
    cache: Root,
}

const MARK: &[u8] = b"cached image";

impl Cached {
    /// Compiles main.c, and puts a mark in place of the saved image, which is
    /// an hour younger than all else.
    fn new(toolchain: Toolchain, files: &[(&str, &str)]) -> Self {
        let cached = Cached {
            toolchain,
            source: Root::new(files),
            cache: Root::empty(),
        };
        assert!(is_image(&cached.compile()));
        fs::write(cached.entry("img"), MARK).unwrap();
        set_time(&cached.entry("img"), SystemTime::now() + HOUR);
        cached
    }

    fn compile(&self) -> Result<Vec<u8>, Error> {
        let source = self.source.join("main.c");
        self.toolchain.compile_cached(&source, self.cache.path())
    }

    /// The one file of the cache with this ending.
    fn entry(&self, end: &str) -> PathBuf {
        let files = fs::read_dir(self.cache.path()).unwrap();
        let mut files = files.map(|file| file.unwrap().path());
        files.find(|path| path.extension().unwrap() == end).unwrap()
    }

    #[track_caller]
    fn is_stale(&self) {
        let image = self.compile();
        assert!(is_image(&image), "{image:?}");
        assert_eq!(fs::read(self.entry("img")).unwrap(), image.unwrap());
    }
}

fn set_time(path: &Path, time: SystemTime) {
    let file = File::options().append(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

/// Makes a file younger than the saved image.
fn touch(path: &Path) {
    set_time(path, SystemTime::now() + 2 * HOUR);
}

#[test]
fn a_second_run_needs_no_compiler() {
    let source = "#include \"val.h\"\nint main(void) { return VAL; }\n";
    let files = [("main.c", source), ("val.h", "#define VAL 7\n")];
    let cached = Cached::new(toolchain(), &files);
    assert_eq!(cached.compile().unwrap(), MARK);
    touch(&cached.source.join("val.h"));
    cached.is_stale();
}

#[test]
fn a_changed_source_is_compiled_again() {
    let cached = Cached::new(toolchain(), &[("main.c", MAIN)]);
    touch(&cached.source.join("main.c"));
    cached.is_stale();
    // A checkout puts back an older version: older than the cached image.
    let cached = Cached::new(toolchain(), &[("main.c", MAIN)]);
    cached
        .source
        .write("main.c", "int main(void) { return 1; }\n");
    set_time(&cached.source.join("main.c"), SystemTime::now() - 48 * HOUR);
    cached.is_stale();
}

#[test]
fn a_changed_toolchain_compiles_again() {
    let real = toolchain();
    let copy = Root::new(&[("go65/include/", "")]);
    for name in ["bin", "share"] {
        symlink(real.dir.join(name), copy.join(name)).unwrap();
    }
    for name in ["go65.lib", "go65.cfg", "include/go65.h"] {
        let name = format!("go65/{name}");
        fs::copy(real.dir.join(&name), copy.join(&name)).unwrap();
    }
    let toolchain = Toolchain {
        dir: copy.path().to_owned(),
        root: None,
    };
    let cached = Cached::new(toolchain, &[("main.c", MAIN)]);
    assert_eq!(cached.compile().unwrap(), MARK);
    touch(&copy.join("go65/include/go65.h"));
    cached.is_stale();
}

#[test]
fn a_failure_drops_the_entry() {
    let cached = Cached::new(toolchain(), &[("main.c", MAIN)]);
    cached.source.write("main.c", "int main( {\n");
    let err = cached.compile().unwrap_err().to_string();
    assert!(err.starts_with("main.c(1): Error:"), "{err}");
    assert_eq!(fs::read_dir(cached.cache.path()).unwrap().count(), 0);
}

#[test]
fn a_cache_that_cannot_be_written_does_no_harm() {
    let root = Root::new(&[("main.c", MAIN), ("file", "")]);
    let image = toolchain().compile_cached(&root.join("main.c"), &root.join("file/cache"));
    assert!(is_image(&image));
}

#[test]
fn a_damaged_entry_is_stale() {
    let cached = Cached::new(toolchain(), &[("main.c", MAIN)]);
    fs::remove_file(cached.entry("dep")).unwrap();
    cached.is_stale();
    let cached = Cached::new(toolchain(), &[("main.c", MAIN)]);
    // As it was before it had the state of the source.
    let source = cached.source.join("main.c").display().to_string();
    fs::write(cached.entry("dep"), source + "\n").unwrap();
    cached.is_stale();
}

/// Compiles root/main.c, confined to root/.
fn compile_confined(parent: &Root, cache: &Root) -> Result<Vec<u8>, Error> {
    let toolchain = Toolchain {
        root: Some(parent.join("root")),
        ..toolchain()
    };
    toolchain.compile_cached(&parent.join("root/main.c"), cache.path())
}

#[track_caller]
fn assert_refused(got: Result<Vec<u8>, Error>, what: &str) {
    let err = got.unwrap_err();
    assert_eq!(err, Error::OutsideRoot(what.into()));
    assert!(!err.to_string().contains("hunter2"), "{err}");
}

const SECRET: &str = "hunter2 secret;\n";

#[test]
fn the_root_and_the_system_headers_are_allowed() {
    let source =
        "#include <stdio.h>\n#include \"sub/a.h\"\nint main(void) { puts(S); return 0; }\n";
    let parent = Root::new(&[
        ("root/main.c", source),
        ("root/sub/a.h", "#include \"../b.h\"\n"),
        ("root/b.h", "#define S \"b\"\n"),
    ]);
    let image = compile_confined(&parent, &Root::empty());
    assert!(is_image(&image), "{image:?}");
}

#[test]
fn includes_outside_the_root_are_refused() {
    let hosts = "../../../../../../../../../../../../etc/hosts";
    for source in [
        "#include \"../out.h\"\n",
        &format!("#include <{hosts}>\n"),
        "#define H \"../out.h\"\n#include H\n",
        "#include \"sub/a.h\"\n",
        "#include \"x'\\\n/../../out.h\"\n",
    ] {
        let parent = Root::new(&[
            ("root/main.c", &format!("{source}{MAIN}")[..]),
            ("root/sub/a.h", "#include \"../../out.h\"\n"),
            ("root/x'\n/keep", ""),
            ("root/x'", ""),
            ("out.h", SECRET),
        ]);
        let err = compile_confined(&parent, &Root::empty()).unwrap_err();
        assert!(matches!(err, Error::OutsideRoot(_)), "{source}: {err}");
        assert!(!err.to_string().contains("hunter2"), "{err}");
    }
}

#[test]
fn links_out_of_the_root_are_refused() {
    for (target, link, source, what) in [
        (
            "out.h",
            "root/a.h",
            "#include \"a.h\"\n",
            "#include \"a.h\"",
        ),
        ("out.h", "root/main.c", "", "source"),
        // ".." after a link to a directory leaves from the link's target.
        (
            "dir",
            "root/d",
            "#include \"d/../out.h\"\n",
            "#include \"d/../out.h\"",
        ),
    ] {
        let parent = Root::new(&[("out.h", SECRET), ("dir/keep", ""), ("root/out.h", "")]);
        if !source.is_empty() {
            parent.write("root/main.c", format!("{source}{MAIN}"));
        }
        symlink(parent.join(target), parent.join(link)).unwrap();
        assert_refused(compile_confined(&parent, &Root::empty()), what);
    }
}

#[test]
fn a_cached_image_is_refused_once_a_header_leads_outside() {
    let source = format!("#include \"a.h\"\n{MAIN}");
    let parent = Root::new(&[
        ("root/main.c", &source[..]),
        ("root/in.h", "\n"),
        ("out.h", "\n"),
    ]);
    set_time(&parent.join("out.h"), SystemTime::now() - HOUR);
    let link = parent.join("root/a.h");
    symlink("in.h", &link).unwrap();
    let cache = Root::empty();
    assert!(is_image(&compile_confined(&parent, &cache)));
    fs::remove_file(&link).unwrap();
    symlink(parent.join("out.h"), &link).unwrap();
    assert_refused(compile_confined(&parent, &cache), "#include \"a.h\"");
}
