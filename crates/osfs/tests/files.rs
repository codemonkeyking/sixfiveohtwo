//! Files, directories, redirects and pipes.

mod common;

use std::io::{self, Read, Seek};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};
use std::{env, fs};

use common::*;
use six_osfs::Errno::*;
use six_osfs::*;
use six_testroot::Root;

#[test]
fn open_refuses_a_missing_directory_and_a_file() {
    let root = Root::new(&[("f", "")]);
    let err = Fs::open(&root.join("nope")).err().unwrap();
    let text = format!(
        "stat {}: no such file or directory",
        root.join("nope").display()
    );
    assert_eq!(err, text);
    let err = Fs::open(&root.join("f")).err().unwrap();
    assert_eq!(
        err,
        format!("not a directory: {}", root.join("f").display())
    );
}

#[test]
fn paths_stay_inside_the_root() {
    let (mut f, _root) = mount(&[("bin/", "")]);
    assert_eq!(f.resolve(b"../../.."), b"/");
    f.chdir(b"bin").unwrap();
    assert_eq!(f.cwd(), b"/bin");
    assert_eq!(f.resolve(b"../x/./y"), b"/x/y");
    f.chdir(b"../../..").unwrap();
    assert_eq!(f.cwd(), b"/");
}

#[test]
fn links_out_of_the_root_are_refused() {
    let outside = Root::new(&[("secret", "x"), ("dir/", "")]);
    let (mut f, root) = mount(&[("in", "")]);
    symlink(outside.join("secret"), root.join("out")).unwrap();
    symlink(outside.join("dir"), root.join("dir")).unwrap();
    symlink("../../../../../../../../etc", root.join("up")).unwrap();
    symlink("loop", root.join("loop")).unwrap();
    for mode in [MODE_READ, MODE_WRITE, MODE_APPEND] {
        assert_eq!(try_open(&mut f, "out", mode), Err(EACCES), "mode {mode}");
        assert_eq!(
            try_open(&mut f, "dir/new", mode),
            Err(EACCES),
            "mode {mode}"
        );
        assert_eq!(
            try_open(&mut f, "up/hosts", mode),
            Err(EACCES),
            "mode {mode}"
        );
    }
    assert_eq!(f.chdir(b"dir"), Err(EACCES));
    assert_eq!(f.mkdir(b"dir/x"), Err(EACCES));
    assert_eq!(f.rename(b"in", b"dir/in"), Err(EACCES));
    assert_eq!(f.redirect_out(b"out", false), Err(EACCES));
    assert_eq!(f.stat(b"loop"), Err(EIO));
    assert_eq!(outside.read("secret"), "x");
    assert_eq!(fs::read_dir(outside.join("dir")).unwrap().count(), 0);
}

#[test]
fn listings_follow_links_inside() {
    let (mut f, root) = mount(&[("real/x", "abc")]);
    symlink("real", root.join("link")).unwrap();
    symlink("real/x", root.join("flink")).unwrap();
    symlink("none", root.join("broken")).unwrap();
    let got = list(&mut f, "/");
    let got: Vec<_> = got.iter().map(|e| (&e.name[..], e.dir, e.size)).collect();
    // A broken link has the size of its text.
    let want: [(&[u8], bool, u64); 4] = [
        (b"broken", false, 4),
        (b"flink", false, 3),
        (b"link", true, 0),
        (b"real", true, 0),
    ];
    assert_eq!(got, want);
}

#[test]
fn reads_come_in_blocks() {
    let (mut f, _root) = mount(&[("big", "a".repeat(300))]);
    let (h, info) = f.open_file(b"big", MODE_READ).unwrap();
    assert_eq!((info.size, info.dir), (300, false));
    assert_eq!([(); 3].map(|()| read(&mut f, h, 999).len()), [256, 44, 0]);
    f.close(h).unwrap();
    assert_eq!(f.read(h, &mut [0], &mut NoConsole), Err(EBADF));
    assert_eq!(f.close(h), Err(EBADF));
}

#[test]
fn write_append_and_the_limit_of_handles() {
    let (mut f, root) = mount_empty();
    let h = open(&mut f, "n.txt", MODE_WRITE);
    f.write(h, b"hello\n", &mut NoConsole).unwrap();
    assert_eq!(f.read(h, &mut [0], &mut NoConsole), Err(EIO));
    assert_eq!(f.read(h, &mut [], &mut NoConsole), Ok(0));
    f.close_all();
    let (h, info) = f.open_file(b"n.txt", MODE_APPEND).unwrap();
    assert_eq!(info.size, 6);
    f.write(h, b"x", &mut NoConsole).unwrap();
    f.close_all();
    assert_eq!(root.read("n.txt"), "hello\nx");
    for _ in 0..HANDLES {
        open(&mut f, "n.txt", MODE_READ);
    }
    assert_eq!(f.write(0, b"x", &mut NoConsole), Err(EIO));
    assert_eq!(try_open(&mut f, "n.txt", MODE_READ), Err(EMFILE));
    assert_eq!(try_open(&mut f, "n.txt", 9), Err(EMFILE));
    f.close_all();
    assert_eq!(try_open(&mut f, "n.txt", 9), Err(EINVAL));
    assert_eq!(f.write(0, b"x", &mut NoConsole), Err(EBADF));
    assert_eq!(f.write(200, b"x", &mut NoConsole), Err(EBADF));
}

#[test]
fn listings_and_their_errors() {
    let (mut f, _root) = mount(&[("b.txt", "12345"), ("a/", "")]);
    assert_eq!(names(&mut f, "."), ["a", "b.txt"]);
    let (h, info) = f.open_file(b"/", MODE_READ).unwrap();
    assert_eq!((info.dir, info.size), (true, 0));
    let entry = f.read_dir(h).unwrap().unwrap();
    assert_eq!((entry.dir, entry.size), (true, 0));
    assert_eq!(f.read_dir(h).unwrap().unwrap().size, 5);
    assert_eq!(f.read(h, &mut [0; 4], &mut NoConsole), Err(EISDIR));
    assert_eq!(f.write(h, b"x", &mut NoConsole), Err(EISDIR));
    let file = open(&mut f, "b.txt", MODE_READ);
    assert_eq!(f.read_dir(file), Err(ENOTDIR));
    assert_eq!(f.read_dir(3), Err(EBADF));
    assert_eq!(try_open(&mut f, "a", MODE_WRITE), Err(EISDIR));
    assert_eq!(try_open(&mut f, "nope", MODE_READ), Err(ENOENT));
}

#[test]
fn chdir_and_mkdir() {
    let (mut f, root) = mount(&[("a.txt", "x")]);
    assert_eq!(f.chdir(b"a.txt"), Err(ENOTDIR));
    assert_eq!(f.chdir(b"nope"), Err(ENOENT));
    assert_eq!(f.cwd(), b"/");
    f.mkdir(b"src").unwrap();
    assert!(root.join("src").is_dir());
    for (path, want) in [
        ("src", EEXIST),
        ("/", EEXIST),
        ("x/y", ENOENT),
        ("a.txt/y", ENOTDIR),
    ] {
        assert_eq!(f.mkdir(path.as_bytes()), Err(want), "{path}");
    }
}

#[test]
fn errors_become_numbers() {
    use std::io::ErrorKind::*;
    for (kind, want) in [
        (NotFound, ENOENT),
        (AlreadyExists, EEXIST),
        (DirectoryNotEmpty, EEXIST),
        (NotADirectory, ENOTDIR),
        (IsADirectory, EISDIR),
        (PermissionDenied, EACCES),
        (Other, EIO),
    ] {
        assert_eq!(Errno::from(io::Error::from(kind)), want, "{kind}");
    }
    assert_eq!(u8::from(ENOTDIR), 20);
}

#[test]
fn seek_sets_the_position_of_the_next_read() {
    let (mut f, _root) = mount(&[("a", "0123456789")]);
    let h = open(&mut f, "a", MODE_READ);
    let cases = [
        (4, "456"),
        (0, "012"),
        (9, "9"),
        (10, ""),
        (5000, ""),
        (1, "123"),
    ];
    for (at, want) in cases {
        f.seek(h, at).unwrap();
        assert_eq!(read(&mut f, h, 3), want.as_bytes(), "at {at}");
    }
}

#[test]
fn seek_and_take_refuse_what_is_no_file() {
    let (mut f, root) = mount(&[("d/", "")]);
    assert_eq!(f.seek(0, 0), Err(EBADF));
    assert!(matches!(f.take(0), Err(EBADF)));
    for (path, mode, seek, take) in [
        ("d", MODE_READ, EISDIR, EISDIR),
        ("/dev/zero", MODE_READ, ESPIPE, EBADF),
        ("new", MODE_WRITE, EBADF, EBADF),
    ] {
        let h = open(&mut f, path, mode);
        assert_eq!(f.seek(h, 1), Err(seek), "{path}");
        assert_eq!(f.take(h).err(), Some(take), "{path}");
        if mode == MODE_WRITE {
            f.write(h, b"x", &mut NoConsole).unwrap();
        }
        f.close(h).unwrap();
    }
    assert_eq!(root.read("new"), "x");
}

#[test]
fn take_hands_over_a_file() {
    let (mut f, _root) = mount(&[("a.wav", "0123456789")]);
    let h = open(&mut f, "a.wav", MODE_READ);
    read(&mut f, h, 4);
    let (mut file, left) = f.take(h).unwrap();
    assert_eq!(left, 6);
    assert_eq!(f.close(h), Err(EBADF));
    for _ in 0..HANDLES {
        open(&mut f, "a.wav", MODE_READ);
    }
    f.close_all();
    assert_eq!(file.stream_position().unwrap(), 4);
    assert_eq!(io::read_to_string(file.by_ref()).unwrap(), "456789");
}

#[test]
fn remove() {
    let (mut f, root) = mount(&[("a.txt", "x"), ("bin/", "")]);
    f.remove(b"a.txt").unwrap();
    assert!(!root.exists("a.txt"));
    for (path, want) in [("a.txt", ENOENT), ("bin", EISDIR), ("../x", ENOENT)] {
        assert_eq!(f.remove(path.as_bytes()), Err(want), "{path}");
    }
}

#[test]
fn rename() {
    let (mut f, root) = mount(&[
        ("a.txt", "hi"),
        ("old.txt", "old"),
        ("docs/", ""),
        ("c.txt", "c"),
    ]);
    f.rename(b"a.txt", b"b.txt").unwrap();
    assert!(!root.exists("a.txt"));
    assert_eq!(root.read("b.txt"), "hi");
    f.rename(b"b.txt", b"old.txt").unwrap();
    assert_eq!(root.read("old.txt"), "hi");
    f.rename(b"old.txt", b"docs").unwrap();
    assert_eq!(root.read("docs/old.txt"), "hi");
    assert_eq!(f.rename(b"old.txt", b"x.txt"), Err(ENOENT));
    assert!(!root.exists("x.txt"));
    f.rename(b"c.txt", b"c.txt").unwrap();
    for (from, to, want) in [
        ("docs", "c.txt", EISDIR),
        ("docs", "docs/sub", EACCES),
        ("docs", "docs", EACCES),
        ("/", "r", EACCES),
        ("c.txt", "/dev/x", EACCES),
        ("/dev/stdin", "s", EACCES),
    ] {
        let got = f.rename(from.as_bytes(), to.as_bytes());
        assert_eq!(got, Err(want), "{from} to {to}");
    }
    assert_eq!(
        (root.read("c.txt"), root.read("docs/old.txt")),
        ("c".into(), "hi".into())
    );
    f.rename(b"docs", b"docs2").unwrap();
    assert!(root.exists("docs2/old.txt"));
}

#[test]
fn stat() {
    let (f, root) = mount(&[("a.txt", "hello"), ("bin/", "")]);
    let at = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let file = fs::File::options()
        .write(true)
        .open(root.join("a.txt"))
        .unwrap();
    file.set_modified(at).unwrap();
    let info = f.stat(b"a.txt").unwrap();
    let got = (&info.name[..], info.dir, info.size, info.mtime);
    assert_eq!(got, (&b"a.txt"[..], false, 5, 1_700_000_000));
    assert!(f.stat(b"bin").unwrap().dir);
    assert_eq!(f.stat(b"missing"), Err(ENOENT));
    let info = f.stat(b"/dev").unwrap();
    assert_eq!((info.dir, info.mtime), (true, 0));
    let info = f.stat(b"/dev/stdout").unwrap();
    assert_eq!((info.dir, info.mtime), (false, 0));
}

fn copy_all(f: &mut Fs) {
    loop {
        match f.get() {
            4 => break,
            b => f.put(b),
        }
    }
}

#[test]
fn redirects_out_and_in() {
    let (mut f, root) = mount(&[("in.txt", "ab\n"), ("bin/", "")]);
    assert_eq!(f.redirects(), (false, false));
    f.put(b'z');
    assert_eq!(f.get(), 4);
    f.redirect_out(b"out.txt", false).unwrap();
    f.redirect_in(b"in.txt").unwrap();
    assert_eq!(f.redirects(), (true, true));
    f.put(b'h');
    f.put(0x0d);
    assert_eq!([(); 5].map(|()| f.get()), *b"ab\r\x04\x04");
    f.close_all();
    assert_eq!(f.redirects(), (false, false));
    assert_eq!(root.read("out.txt"), "h\n");
    assert_eq!(f.redirect_in(b"nope"), Err(ENOENT));
    assert_eq!(f.redirect_in(b"bin"), Err(EISDIR));
    assert_eq!(f.redirect_out(b"bin", false), Err(EISDIR));
    assert_eq!(f.redirect_out(b"no/such/file", false), Err(ENOENT));
}

#[test]
fn redirects_take_no_handles() {
    let (mut f, _root) = mount(&[("in.txt", "a")]);
    f.redirect_out(b"o.txt", false).unwrap();
    f.redirect_in(b"in.txt").unwrap();
    for _ in 0..HANDLES {
        open(&mut f, "h.txt", MODE_WRITE);
    }
}

fn count(dir: &Path) -> usize {
    fs::read_dir(dir).unwrap().count()
}

#[test]
fn pipe_stages() {
    let (mut f, root) = mount_empty();
    let temp = Root::empty();
    f.temp_dir = temp.path().to_owned();
    assert_eq!(f.pipe_in(), Err(EBADF));
    f.pipe_out().unwrap();
    f.put(b'h');
    f.put(b'i');
    f.stage_done();
    assert_eq!(count(temp.path()), 1);
    f.pipe_in().unwrap();
    f.pipe_out().unwrap();
    copy_all(&mut f);
    f.stage_done();
    assert_eq!(count(temp.path()), 1);
    f.pipe_in().unwrap();
    f.redirect_out(b"b.txt", false).unwrap();
    copy_all(&mut f);
    f.stage_done();
    f.close_all();
    assert_eq!(root.read("b.txt"), "hi");
    assert_eq!((count(temp.path()), count(root.path())), (0, 1));
}

#[test]
fn close_all_drops_unread_pipes() {
    let (mut f, _root) = mount_empty();
    let temp = Root::empty();
    assert_eq!(f.temp_dir, env::temp_dir());
    f.temp_dir = temp.path().to_owned();
    f.pipe_out().unwrap();
    f.put(b'x');
    f.stage_done();
    f.pipe_out().unwrap(); // a stage that stopped while it wrote
    f.put(b'y');
    f.close_all();
    assert_eq!(count(temp.path()), 0);
    f.temp_dir = temp.join("missing");
    assert_eq!(f.pipe_out(), Err(EIO));
}

#[test]
fn the_output_file_cannot_be_read() {
    let (mut f, root) = mount(&[("a", "x"), ("all", "old")]);
    fs::hard_link(root.join("all"), root.join("same")).unwrap();
    f.redirect_out(b"all", false).unwrap();
    for name in ["all", "./all", "same"] {
        assert_eq!(try_open(&mut f, name, MODE_READ), Err(EBUSY), "{name}");
    }
    try_open(&mut f, "a", MODE_READ).unwrap();
    f.stage_done();
    try_open(&mut f, "all", MODE_READ).unwrap();
}
