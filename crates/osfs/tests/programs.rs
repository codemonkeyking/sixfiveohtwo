//! Programs, their images, and what they may write.

mod common;

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::rc::Rc;

use common::*;
use six_assemble::Segment;
use six_osfs::*;
use six_testroot::{Root, repository};
use six_text::Bank;

static EMPTY: Bank = [0; 0x10000];
/// An image that the loader accepts.
const TOOL: &[u8] = b"\x00\x0a\x60";
const HI: &[u8] = b"* = $0B00\n  RTS\n";

/// What a program came to, as text: `path` and the image's bytes, `build path`,
/// or the error number and text.
fn describe(f: &mut Fs, got: Result<Program, Refusal>) -> String {
    match got {
        Ok(Program::Image(path)) => {
            let path = String::from_utf8(path).unwrap();
            let h = open(f, &path, MODE_READ);
            let image = read(f, h, BLOCK_SIZE);
            f.close(h).unwrap();
            let bytes: Vec<_> = image.iter().map(|b| format!("{b:02X}")).collect();
            format!("{path}: {}", bytes.join(" "))
        }
        Ok(Program::Build(path)) => format!("build {}", String::from_utf8(path).unwrap()),
        Err(Refusal { errno, text }) => format!("{errno:?} {text}"),
    }
}

fn exec(f: &mut Fs, name: &str) -> String {
    let got = f.exec(&EMPTY, name.as_bytes());
    describe(f, got)
}

fn load(f: &mut Fs, path: &str) -> String {
    let got = f.load(&EMPTY, path.as_bytes());
    describe(f, got)
}

#[track_caller]
fn assert_all(f: &mut Fs, run: fn(&mut Fs, &str) -> String, cases: &[(&str, &str)]) {
    for (name, want) in cases {
        assert_eq!(run(f, name), *want, "{name}");
    }
}

#[test]
fn commands_come_from_bin() {
    let (mut f, _root) = mount(&[
        ("bin/hi", &b"\x00\xb0\xa9\x07\x60"[..]),
        ("bin/hi.asm", b"* = $A000\nRTS\n"),
        ("bin/as.asm", b"* = $A100\nLDA #1\nRTS\n"),
        ("bin/as.c", b""),
        ("bin/rom.asm", b"* = $F000\nRTS\n"),
        ("bin/bad.asm", b"* = $A000\nLDQ #1\n"),
        ("bin/dir/", b""),
    ]);
    assert_all(
        &mut f,
        exec,
        &[
            ("hi", "/bin/hi: 00 B0 A9 07 60"),
            ("as", "/dev/image: 00 A1 A9 01 60"),
            ("as.asm", "/dev/image: 00 A1 A9 01 60"),
            ("rom", "ENOEXEC writes firmware at $F000"),
            ("bad", "ENOEXEC unknown mnemonic: LDQ"),
            ("nope", "ENOENT "),
            ("dir", "ENOENT "),
            ("", "ENOENT "),
        ],
    );
}

#[test]
fn paths_start_from_the_current_directory() {
    let include = repository().join("include");
    let (mut f, root) = mount(&[
        (
            "games/hi.asm",
            ".include \"defs.asm\"\n* = $A100\nLDA #VALUE\nJSR KCOUT\nRTS\n",
        ),
        ("tools/echo", "\x00\x0b\x60"),
        ("tools/echo.asm", "* = $A000\nRTS\n"),
        ("bad.asm", "* = $F000\nRTS\n"),
        ("hi.asm", "* = $A000\nRTS\n"),
        ("bin/b.asm", "* = $A200\nRTS\n"),
        ("games/notes.txt", "x"),
    ]);
    let kernal = include.join("kernal.asm");
    // As a link would, with an absolute path outside the root.
    let up = "../".repeat(
        root.join("games")
            .canonicalize()
            .unwrap()
            .components()
            .count()
            - 1,
    );
    let defs = format!(".include \"{up}{}\"\nVALUE = $48\n", kernal.display());
    root.write("games/defs.asm", defs);
    f.include_dir = Some(include);
    f.chdir(b"games").unwrap();
    assert_all(
        &mut f,
        exec,
        &[
            ("./hi.asm", "/dev/image: 00 A1 A9 48 20 ED FD 60"),
            ("/tools/echo", "/tools/echo: 00 0B 60"),
            ("x/hi", "ENOENT "),
            ("../bin", "EISDIR "),
            ("./notes.txt/x", "ENOTDIR "),
            ("../bad.asm", "ENOEXEC writes firmware at $F000"),
            ("hi.asm", "ENOENT "),
            ("b.asm", "/dev/image: 00 A2 60"),
        ],
    );
}

#[test]
fn load_does_not_look_in_bin() {
    let (mut f, root) = mount(&[
        ("hi.asm", "* = $A100\nRTS\n"),
        ("bin/x.asm", "* = $A000\nRTS\n"),
    ]);
    let missing = "ENOENT ";
    assert_all(
        &mut f,
        load,
        &[
            ("hi.asm", "/dev/image: 00 A1 60"),
            ("x.asm", missing),
            ("", missing),
        ],
    );
    let closed = fs::Permissions::from_mode(0o000);
    fs::set_permissions(root.join("hi.asm"), closed).unwrap();
    assert_eq!(
        load(&mut f, "hi.asm"),
        "EACCES openat hi.asm: permission denied"
    );
}

#[test]
fn sources_may_not_write_everywhere() {
    let (mut f, _root) = mount(&[
        ("zp.asm", "* = $00A0\nRTS\n"),
        ("line.asm", "* = $0200\nRTS\n"),
        ("edge.asm", "* = $07FE\n.byte 1,2\n"),
        ("io.asm", "* = $0800\n.byte 1\n"),
        ("nil.asm", "; nothing\n"),
        ("low.asm", "* = $BAFF\n  RTS\n"),
        ("in.asm", "* = $BB00\n  RTS\n"),
        ("last.asm", "* = $C7FF\n  RTS\n"),
        ("past.asm", "* = $C800\n  RTS\n"),
        ("bin/sh.asm", "* = $BB00\n  RTS\n"),
        ("fw.asm", "* = $0A00\n  RTS\n* = $F000\n  RTS\n"),
    ]);
    assert_all(
        &mut f,
        load,
        &[
            ("/zp.asm", "ENOEXEC writes OS memory at $00A0"),
            ("/line.asm", "ENOEXEC writes OS memory at $0200"),
            ("/edge.asm", "ENOEXEC writes OS memory at $07FE"),
            ("/io.asm", "ENOEXEC writes firmware at $0800"),
            ("/nil.asm", "ENOEXEC not an executable"),
            ("/low.asm", "/dev/image: FF BA 60"),
            ("/in.asm", "ENOEXEC writes shell memory at $BB00"),
            ("/last.asm", "ENOEXEC writes shell memory at $C7FF"),
            ("/past.asm", "/dev/image: 00 C8 60"),
            ("/bin/sh.asm", "/dev/image: 00 BB 60"),
            ("/fw.asm", "ENOEXEC writes firmware at $F000"),
        ],
    );
    assert!(is_shell(b"/bin/sh") && is_shell(b"/bin/sh.asm") && !is_shell(b"/sh"));
}

#[test]
fn bytes_between_come_from_memory() {
    let (mut f, _root) = mount(&[("gap.asm", "* = $0A00\n.byte 1\n* = $0A03\n.byte 2\n")]);
    let mut memory = Box::new(EMPTY);
    memory[0x0a00..0x0a04].copy_from_slice(&[1, 8, 9, 7]);
    let got = f.load(&memory, b"gap.asm");
    assert_eq!(describe(&mut f, got), "/dev/image: 00 0A 01 08 09 02");
}

#[test]
fn images_are_plain_or_extended() {
    let segment = |n, bytes: &[u8]| Segment {
        n,
        bytes: bytes.to_vec(),
    };
    let segments = [segment(0, &[7]), segment(3, &[8, 9])];
    assert_eq!(
        build_image(0x0a00, &[1, 2], 0x0a00, &[]),
        b"\x00\x0a\x01\x02"
    );
    assert_eq!(
        build_image(0x0a00, &[1, 2], 0x0a01, &segments),
        b"\xff\xff\x00\x0a\x02\x00\x01\x0a\x01\x02\x02\x00\x01\x00\x07\x03\x02\x00\x08\x09"
    );
    assert_eq!(build_image(0x0a00, &[1], 0x0a00, &segments)[0], 0xff);
    let (mut f, _root) = mount(&[("ov.asm", "* = $0A00\n  RTS\n.overlay 1\n  NOP\n")]);
    let want = "/dev/image: FF FF 00 0A 01 00 00 0A 60 01 01 01 00 EA";
    assert_eq!(load(&mut f, "/ov.asm"), want);
}

#[test]
fn the_staged_image_is_hidden_and_can_be_sought() {
    let (mut f, _root) = mount(&[("p.asm", "* = $0A00\n  LDA #$2A\n  RTS\n")]);
    let info = try_open(&mut f, IMAGE_STAGE, MODE_READ).unwrap();
    assert_eq!((info.size, &info.name[..]), (0, &b"image"[..]));
    assert!(!names(&mut f, "/dev").contains(&"image".into()));
    load(&mut f, "p.asm");
    assert_eq!(try_open(&mut f, IMAGE_STAGE, MODE_READ).unwrap().size, 5);
    let h = open(&mut f, IMAGE_STAGE, MODE_READ);
    for (at, want) in [
        (3, &b"\x2a\x60"[..]),
        (0, b"\x00\x0a\xa9\x2a\x60"),
        (99, b""),
    ] {
        f.seek(h, at).unwrap();
        assert_eq!(read(&mut f, h, 9), want, "at {at}");
    }
}

type Asked = Rc<RefCell<Vec<PathBuf>>>;

/// Gives the same result for any path, and records what it was asked.
fn compiler(result: Result<&[u8], &str>) -> (Option<Compiler>, Asked) {
    let asked = Asked::default();
    let (result, log) = (
        result.map(<[u8]>::to_vec).map_err(str::to_owned),
        asked.clone(),
    );
    let compile = move |path: &std::path::Path| {
        log.borrow_mut().push(path.to_owned());
        result.clone()
    };
    (Some(Box::new(compile)), asked)
}

#[test]
fn c_programs_are_compiled() {
    let (mut f, root) = mount(&[
        ("bin/hi.c", &b""[..]),
        ("bin/two.c", b""),
        ("bin/two.asm", HI),
    ]);
    assert_eq!(exec(&mut f, "hi"), "ENOEXEC no C compiler");
    let (compile, asked) = compiler(Ok(TOOL));
    f.compile = compile;
    assert_eq!(exec(&mut f, "two"), "/dev/image: 00 0B 60");
    assert!(asked.take().is_empty());
    assert_eq!(exec(&mut f, "hi"), "/dev/image: 00 0A 60");
    assert_eq!(asked.take(), [root.join("bin/hi.c")]);
    f.compile = compiler(Err("hi.c(1): Error: syntax")).0;
    assert_eq!(load(&mut f, "bin/hi.c"), "ENOEXEC hi.c(1): Error: syntax");
}

/// A root with the tools of native mode and some files.
fn native(tools: &[&str], files: &[(&str, &[u8])]) -> (Fs, Root) {
    let (mut f, root) = mount(files);
    for tool in tools {
        root.write(&format!("bin/{tool}"), TOOL);
    }
    f.native_build = true;
    (f, root)
}

#[test]
fn native_mode_hands_sources_back() {
    let files: [(&str, &[u8]); 5] = [
        ("bin/hi.asm", HI),
        ("a/b.asm", b"RTS\n"),
        ("bin/c.c", b"x"),
        ("bin/both", b"\x00\x0b\x60"),
        ("bin/both.asm", b"RTS\n"),
    ];
    let (mut f, root) = native(&["run", "cc", "asm"], &files);
    f.compile = compiler(Ok(TOOL)).0;
    assert_all(
        &mut f,
        exec,
        &[
            ("hi", "build /bin/hi.asm"),
            ("a/b.asm", "build /a/b.asm"),
            ("a/none.asm", "ENOENT "),
            // cpp and both halves of the compiler are missing.
            ("c", "/dev/image: 00 0A 60"),
            ("both", "/bin/both: 00 0B 60"),
            ("nope", "ENOENT "),
            ("bin/asm", "/bin/asm: 00 0A 60"),
        ],
    );
    assert_eq!(load(&mut f, "bin/hi.asm"), "/dev/image: 00 0B 60");
    root.write("bin/cpp", TOOL);
    root.write("bin/mcc", TOOL);
    // The second half of the compiler is missing.
    assert_eq!(exec(&mut f, "c"), "/dev/image: 00 0A 60");
    root.write("bin/mcg65", TOOL);
    assert_eq!(exec(&mut f, "c"), "build /bin/c.c");
    f.native_build = false;
    assert_eq!(exec(&mut f, "hi"), "/dev/image: 00 0B 60");
}

#[test]
fn native_mode_needs_tools_that_load() {
    let (mut f, root) = native(&["cc", "asm"], &[("bin/hi.asm", HI)]);
    let host = "/dev/image: 00 0B 60";
    assert_eq!(exec(&mut f, "hi"), host);
    for bad in [
        &b"\x00\xd0\xea"[..],
        b"\x00\x0a",
        b"\xff\x00\x60",
        b"\x00\xf0",
        b"\x00\xbb\x60",
    ] {
        root.write("bin/run", bad);
        assert_eq!(exec(&mut f, "hi"), host, "{bad:X?}");
    }
    root.write("bin/run", TOOL);
    assert_eq!(exec(&mut f, "hi"), "build /bin/hi.asm");
}

/// A tool with segments, as mcc is.
#[test]
fn native_mode_takes_tools_with_segments() {
    let (mut f, root) = native(&["cc", "asm"], &[("bin/hi.asm", HI)]);
    let tool = |load: u8, n: u8| {
        let head = [0xff, 0xff, 0x00, load, n, 0, 0x00, load];
        [&head[..], b"\x60", b"\x01\x00\x01\x00\x60"].concat()
    };
    for (body, want) in [
        (tool(0x0a, 1), "build /bin/hi.asm"),
        (tool(0xbb, 1), "/dev/image: 00 0B 60"),
        (tool(0x0a, 9), "/dev/image: 00 0B 60"),
    ] {
        root.write("bin/run", body);
        assert_eq!(exec(&mut f, "hi"), want);
    }
}

#[test]
fn native_mode_runs_an_image_that_is_not_older_than_its_source() {
    let files: [(&str, &[u8]); 2] = [("bin/hi.asm", HI), ("bin/hi.img", TOOL)];
    let (mut f, root) = native(&["run", "cc", "asm"], &files);
    let set = |name: &str, seconds: u64| {
        let file = fs::File::options().write(true).open(root.join(name));
        let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
        file.unwrap().set_modified(time).unwrap();
    };
    set("bin/hi.asm", 1000);
    for (time, want) in [
        (999, "build /bin/hi.asm"),
        (1000, "/bin/hi.img: 00 0A 60"),
        (1001, "/bin/hi.img: 00 0A 60"),
    ] {
        set("bin/hi.img", time);
        assert_eq!(exec(&mut f, "hi"), want, "{time}");
    }
    // A list names what the source includes.
    set("bin/hi.img", 1001);
    for (name, time) in [("bin/old.asm", 1001), ("new.asm", 1002)] {
        root.write(name, "");
        set(name, time);
    }
    for (list, fresh) in [
        (".\n", true),
        ("old.asm\n/bin/hi.asm\n.\n", true),
        ("old.asm\n../new.asm\n.\n", false),
        ("/new.asm\n.\n", false),
        ("gone.asm\n.\n", false),
        // The build stopped.
        ("old.asm\n", false),
        ("", false),
    ] {
        root.write("bin/.hi.d", list);
        let want = if fresh {
            "/bin/hi.img: 00 0A 60"
        } else {
            "build /bin/hi.asm"
        };
        assert_eq!(exec(&mut f, "hi"), want, "{list:?}");
    }
    fs::remove_file(root.join("bin/.hi.d")).unwrap();
    // What would not load is built again.
    root.write("bin/hi.img", b"");
    assert_eq!(exec(&mut f, "hi"), "build /bin/hi.asm");
}

#[test]
fn the_host_builds_the_startup_screen() {
    let files = [("bin/splash.asm", HI), ("splash.asm", HI)];
    let (mut f, root) = native(&["run", "cc", "asm"], &files);
    assert_all(
        &mut f,
        exec,
        &[
            ("splash", "/dev/image: 00 0B 60"),
            ("/bin/splash.asm", "/dev/image: 00 0B 60"),
            ("/splash.asm", "build /splash.asm"),
        ],
    );
    assert!(f.has_startup_screen());
    fs::remove_file(root.join("bin/splash.asm")).unwrap();
    assert!(!f.has_startup_screen());
    root.write("bin/splash", TOOL);
    assert!(f.has_startup_screen());
}

#[test]
fn the_host_builds_the_commands_of_the_shell() {
    assert_eq!(COMMANDS, six_testroot::COMMANDS);
    let paths = COMMANDS.map(|name| format!("bin/{name}.asm"));
    let mut files: Vec<_> = paths.iter().map(|path| (&path[..], HI)).collect();
    files.extend([("bin/echo.asm", HI), ("ls.asm", HI), ("bin/wc.c", HI)]);
    let (mut f, root) = native(&["run", "cc", "asm"], &files);
    for name in COMMANDS {
        assert_eq!(exec(&mut f, name), "/dev/image: 00 0B 60", "{name}");
    }
    assert_eq!(exec(&mut f, "echo"), "build /bin/echo.asm");
    assert_eq!(exec(&mut f, "./ls.asm"), "build /ls.asm");
    root.write("bin/ls", TOOL);
    assert_eq!(exec(&mut f, "ls"), "/bin/ls: 00 0A 60");
}

/// A directory with root/, sys/ and outside.inc; sys holds sys.inc.
fn include_fixture() -> (Fs, Root) {
    let parent = Root::new(&[
        ("outside.inc", "OUTS = 1\n"),
        ("sys/sys.inc", "SYSV = 2\n"),
        ("sys/own.inc", "SYS\n"),
        ("sys/sub/", ""),
        ("root/local.inc", "LOCV = 3\n"),
        ("root/lib/hi.inc", "HIVAL = $41\n"),
        ("root/a/b/", ""),
    ]);
    let mut f = Fs::open(&parent.join("root")).unwrap();
    f.include_dir = Some(parent.join("sys"));
    (f, parent)
}

/// Whether a program with this include assembles.
fn includes(f: &mut Fs, parent: &Root, include: &str) -> bool {
    let source = format!("* = $0A00\n.include \"{include}\"\n  RTS\n");
    parent.write("root/prog.asm", source);
    load(f, "/prog.asm") == "/dev/image: 00 0A 60"
}

#[test]
fn includes_stay_in_the_root_and_the_system_directory() {
    let (mut f, parent) = include_fixture();
    symlink(parent.join("outside.inc"), parent.join("root/link.inc")).unwrap();
    let outside = parent.join("outside.inc").display().to_string();
    for (include, want) in [
        ("local.inc", true),
        ("../sys/sys.inc", true),
        ("/lib/hi.inc", true),
        ("../outside.inc", false),
        (&outside, false),
        ("link.inc", false),
        ("/../outside.inc", false),
        ("/a/../../outside.inc", false),
        ("/nosuch.inc", false),
    ] {
        assert_eq!(includes(&mut f, &parent, include), want, "{include}");
    }
    parent.write(
        "root/a/b/run.asm",
        "* = $0A00\n.include \"/lib/hi.inc\"\n  LDA #HIVAL\n",
    );
    assert_eq!(load(&mut f, "/a/b/run.asm"), "/dev/image: 00 0A A9 41");
    f.include_dir = None;
    assert!(!includes(&mut f, &parent, "../sys/sys.inc"));
}

/// A program in the root reads the system includes as /include/name, where
/// ../include/name from the root lands, unless the root has its own (ADR 0096).
#[test]
fn system_includes_are_below_slash_include() {
    let (mut f, parent) = include_fixture();
    let contents = |f: &mut Fs, path: &str| {
        let (h, _) = f.open_file(path.as_bytes(), MODE_READ).ok()?;
        let body = f.read(h, &mut [0; 256], &mut NoConsole).ok();
        f.close(h).unwrap();
        body
    };
    for path in [
        "/include/sys.inc",
        "../include/sys.inc",
        "/bin/../../include/sys.inc",
    ] {
        assert_eq!(contents(&mut f, path), Some(9), "{path}");
    }
    parent.write("root/include/own.inc", "ROOT!\n");
    assert_eq!(contents(&mut f, "/include/own.inc"), Some(6));
    for path in [
        "/include/nope.inc",
        "/include/sub",
        "/include/../outside.inc",
        "/include/",
    ] {
        assert_eq!(contents(&mut f, path), None, "{path}");
    }
    f.include_dir = None;
    assert_eq!(contents(&mut f, "/include/sys.inc"), None);
}

#[test]
fn sources_have_names() {
    let (mut f, _root) = mount(&[
        ("a.asm", &b".include \"sub.asm\"\nmain: JSR sub\n RTS\n"[..]),
        ("sub.asm", b"* = $0A00\nsub: RTS\n"),
        ("b.c", b"int main(void) { return 0; }"),
        ("bad.asm", b" JSR nowhere\n"),
        ("tool", TOOL),
    ]);
    let names = |f: &Fs, path: &str| {
        let names = f.names(path.as_bytes())?;
        Some(names.labels.into_iter().map(|(name, _)| name).collect())
    };
    let none: Option<Vec<String>> = None;
    assert_eq!(names(&f, "a.asm"), Some(vec!["sub".into(), "main".into()]));
    for path in ["b.c", "bad.asm", "tool", "nothing.asm"] {
        assert_eq!(names(&f, path), none, "{path}");
    }
    // Those of a C program are its functions and the library's.
    f.assembly = Some(Box::new(|_, _| {
        Ok(b"F_main: RTS\nL_0: RTS\nE_main: RTS\nS_0: RTS\nMCEND: RTS\n".to_vec())
    }));
    assert_eq!(names(&f, "/b.c"), Some(vec!["main".into(), "MCEND".into()]));
}
