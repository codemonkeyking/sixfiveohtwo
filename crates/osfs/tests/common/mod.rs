#![allow(dead_code)]

use go65_computer::filedev::FileInfo;
use go65_osfs::*;
use go65_testroot::Root;

/// A root with these files, mounted.
pub fn mount<B: AsRef<[u8]>>(files: &[(&str, B)]) -> (Fs, Root) {
    let root = Root::new(files);
    (Fs::open(root.path()).unwrap(), root)
}

pub fn mount_empty() -> (Fs, Root) {
    mount::<&str>(&[])
}

#[track_caller]
pub fn open(f: &mut Fs, path: &str, mode: u8) -> u8 {
    f.open_file(path.as_bytes(), mode).unwrap().0
}

/// Opens, and closes again. The result tells how it went.
pub fn try_open(f: &mut Fs, path: &str, mode: u8) -> Result<FileInfo, Errno> {
    let (h, info) = f.open_file(path.as_bytes(), mode)?;
    f.close(h).unwrap();
    Ok(info)
}

/// Up to `n` bytes from a handle.
#[track_caller]
pub fn read(f: &mut Fs, h: u8, n: usize) -> Vec<u8> {
    read_with(f, h, n, &mut NoConsole)
}

#[track_caller]
pub fn read_with(f: &mut Fs, h: u8, n: usize, console: &mut dyn Console) -> Vec<u8> {
    let mut buf = vec![0xee; n];
    let got = f.read(h, &mut buf, console).unwrap();
    buf.truncate(got);
    buf
}

/// The names of a listing.
pub fn names(f: &mut Fs, path: &str) -> Vec<String> {
    list(f, path)
        .iter()
        .map(|entry| String::from_utf8_lossy(&entry.name).into())
        .collect()
}

pub fn list(f: &mut Fs, path: &str) -> Vec<FileInfo> {
    let h = open(f, path, MODE_READ);
    let entries = std::iter::from_fn(|| f.read_dir(h).unwrap()).collect();
    f.close(h).unwrap();
    entries
}
