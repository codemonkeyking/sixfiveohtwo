//! The file device (ADR 0099) lets any program run file operations on the
//! mounted root. Set the registers, then store a command to `FILE_CMD`; the
//! command runs at once, adds no cycles, and leaves the CPU registers alone.
//! `FILE_ERR` then reads 0 or the Linux errno.
//!
//! Paths are NUL-terminated strings in main memory at `FILE_PATH`. Data moves
//! between the file and main memory at `FILE_BUF`, at most `FILE_BLOCK` bytes a
//! command; bytes aimed at the I/O page and ROM are dropped as a store is. At
//! $D000-$FFFF the switches of the RAM under the ROM count (ADR 0158).

use std::io::{Read, Seek};

use six_cpu::Cpu;

use crate::Devices;
use crate::bank::flag;

pub const FILE_BASE: u16 = 0x08c0;
/// Store: run a command; load: $00.
pub const FILE_CMD: u16 = 0x08c0;
/// Result: 0 or errno.
pub const FILE_ERR: u16 = 0x08c1;
/// Handle in and out.
pub const FILE_HAND: u16 = 0x08c2;
/// Open mode: 0 read, 1 write, 2 append.
pub const FILE_MODE: u16 = 0x08c3;
/// Path pointer, low then high, as the other words.
pub const FILE_PATH: u16 = 0x08c4;
/// Buffer pointer.
pub const FILE_BUF: u16 = 0x08c6;
/// Byte count.
pub const FILE_CNT: u16 = 0x08c8;
/// Result: $80 for a directory.
pub const FILE_DIR: u16 = 0x08ca;
/// Result: size, 3 bytes; position for `F_SEEK`.
pub const FILE_SIZE: u16 = 0x08cb;
pub const FILE_LAST: u16 = 0x08cf;

pub const FILE_BLOCK: usize = 256;

pub const F_OPEN: u8 = 1;
pub const F_READ: u8 = 2;
pub const F_WRITE: u8 = 3;
pub const F_CLOSE: u8 = 4;
pub const F_CLOSE_ALL: u8 = 5;
pub const F_READ_DIR: u8 = 6;
pub const F_CHDIR: u8 = 7;
pub const F_MKDIR: u8 = 8;
pub const F_GETCWD: u8 = 9;
pub const F_REMOVE: u8 = 10;
pub const F_RENAME: u8 = 11;
pub const F_STAT: u8 = 12;
/// The next read starts at `FILE_SIZE`.
pub const F_SEEK: u8 = 13;

/// A Linux errno, never 0.
pub type Errno = u8;

const ENOENT: Errno = 2;
const EINVAL: Errno = 22;
const ENOSYS: Errno = 38;

/// Describes a file or directory entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileInfo {
    /// As the host has it, which need not be UTF-8.
    pub name: Vec<u8>,
    pub dir: bool,
    pub size: u64,
    /// Unix seconds.
    pub mtime: i64,
}

/// A file the sound device can play. It closes when it is dropped.
pub trait SoundFile: Read + Seek {}

impl<T: Read + Seek> SoundFile for T {}

/// The host side of the file port, served by the mounted root. A read and a
/// write get the processor, for the devices in `/dev` that run ROM routines.
pub trait FileDev {
    fn open(&mut self, path: &[u8], mode: u8) -> Result<(u8, FileInfo), Errno>;
    fn read(&mut self, cpu: &mut Cpu<Devices>, handle: u8, buf: &mut [u8]) -> Result<usize, Errno>;
    fn write(&mut self, cpu: &mut Cpu<Devices>, handle: u8, data: &[u8]) -> Result<(), Errno>;
    fn seek(&mut self, handle: u8, at: u32) -> Result<(), Errno>;
    fn close(&mut self, handle: u8) -> Result<(), Errno>;
    fn close_all(&mut self);
    /// The next entry, or `None` after the last.
    fn read_dir(&mut self, handle: u8) -> Result<Option<FileInfo>, Errno>;
    fn chdir(&mut self, path: &[u8]) -> Result<(), Errno>;
    fn mkdir(&mut self, path: &[u8]) -> Result<(), Errno>;
    fn cwd(&self) -> Vec<u8>;
    fn remove(&mut self, path: &[u8]) -> Result<(), Errno>;
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), Errno>;
    fn stat(&mut self, path: &[u8]) -> Result<FileInfo, Errno>;
    /// Hands over an open file, with the bytes left in it, and frees the
    /// handle.
    fn take(&mut self, handle: u8) -> Result<(Box<dyn SoundFile>, u64), Errno>;
}

#[derive(Default)]
pub(crate) struct Files {
    pub host: Option<Box<dyn FileDev>>,
    regs: [u8; (FILE_LAST - FILE_BASE + 1) as usize],
}

/// Reads the NUL-terminated string at `addr`, or nothing when no NUL ends it
/// within `FILE_BLOCK` bytes.
fn string(cpu: &Cpu<Devices>, addr: u16) -> Result<Vec<u8>, Errno> {
    let bytes = read(cpu, addr, FILE_BLOCK);
    let end = bytes.iter().position(|&b| b == 0).ok_or(ENOENT)?;
    Ok(bytes[..end].to_vec())
}

fn read(cpu: &Cpu<Devices>, addr: u16, n: usize) -> Vec<u8> {
    let byte = |i| cpu.bus.main_load(&cpu.core, addr.wrapping_add(i as u16));
    (0..n).map(byte).collect()
}

/// Stores bytes in main memory.
fn put(cpu: &mut Cpu<Devices>, addr: u16, bytes: &[u8]) {
    let Cpu { core, bus } = cpu;
    for (i, &b) in bytes.iter().enumerate() {
        bus.main_store(core, addr.wrapping_add(i as u16), b);
    }
}

fn put_string(cpu: &mut Cpu<Devices>, addr: u16, text: &[u8]) {
    let text = &text[..text.len().min(FILE_BLOCK - 1)];
    put(cpu, addr, &[text, &[0]].concat());
}

impl Files {
    fn reg(&mut self, addr: u16) -> &mut u8 {
        &mut self.regs[usize::from(addr - FILE_BASE)]
    }

    fn word(&self, addr: u16) -> u16 {
        let at = usize::from(addr - FILE_BASE);
        u16::from_le_bytes([self.regs[at], self.regs[at + 1]])
    }

    fn set_count(&mut self, n: usize) {
        [*self.reg(FILE_CNT), *self.reg(FILE_CNT + 1)] = (n as u16).to_le_bytes();
    }

    fn set_info(&mut self, info: &FileInfo) {
        *self.reg(FILE_DIR) = flag(info.dir);
        let size = info.size.min(0xff_ffff).to_le_bytes();
        for (addr, b) in (FILE_SIZE..FILE_SIZE + 3).zip(size) {
            *self.reg(addr) = b;
        }
    }

    pub fn load(&self, addr: u16) -> u8 {
        match addr {
            FILE_CMD => 0,
            _ => self.regs[usize::from(addr - FILE_BASE)],
        }
    }

    pub fn store(&mut self, addr: u16, value: u8) {
        *self.reg(addr) = value;
    }
}

/// Runs a command. The host is out of the device meanwhile, because it gets the
/// processor and so the device: to print on `/dev/stdout` it runs the ROM.
pub(crate) fn run_command(cpu: &mut Cpu<Devices>, cmd: u8) {
    let mut host = cpu.bus.files.host.take();
    *cpu.bus.files.reg(FILE_ERR) = 0;
    let result = match &mut host {
        Some(host) => run(cpu, host.as_mut(), cmd),
        None => Err(ENOSYS),
    };
    *cpu.bus.files.reg(FILE_ERR) = result.err().unwrap_or(0);
    cpu.bus.files.host = host;
}

fn run(cpu: &mut Cpu<Devices>, host: &mut dyn FileDev, cmd: u8) -> Result<(), Errno> {
    let regs = &mut cpu.bus.files;
    let handle = *regs.reg(FILE_HAND);
    let mode = *regs.reg(FILE_MODE);
    let (path_at, buf) = (regs.word(FILE_PATH), regs.word(FILE_BUF));
    let count = usize::from(regs.word(FILE_CNT)).min(FILE_BLOCK);
    let size_at = [FILE_SIZE, FILE_SIZE + 1, FILE_SIZE + 2].map(|addr| *regs.reg(addr));
    match cmd {
        F_OPEN => {
            let (handle, info) = host.open(&string(cpu, path_at)?, mode)?;
            let regs = &mut cpu.bus.files;
            *regs.reg(FILE_HAND) = handle;
            regs.set_info(&info);
        }
        F_READ => {
            let mut data = vec![0; count];
            let n = host.read(cpu, handle, &mut data)?;
            put(cpu, buf, &data[..n]);
            cpu.bus.files.set_count(n);
        }
        F_WRITE => {
            let data = read(cpu, buf, count);
            host.write(cpu, handle, &data)?;
        }
        F_SEEK => {
            let [a, b, c] = size_at;
            host.seek(handle, u32::from_le_bytes([a, b, c, 0]))?;
        }
        F_CLOSE => host.close(handle)?,
        F_CLOSE_ALL => host.close_all(),
        F_READ_DIR => {
            let entry = host.read_dir(handle)?;
            cpu.bus.files.set_count(0);
            if let Some(info) = entry {
                put_string(cpu, buf, &info.name);
                cpu.bus.files.set_count(info.name.len());
                cpu.bus.files.set_info(&info);
            }
        }
        F_GETCWD => put_string(cpu, buf, &host.cwd()),
        F_CHDIR => host.chdir(&string(cpu, path_at)?)?,
        F_MKDIR => host.mkdir(&string(cpu, path_at)?)?,
        F_REMOVE => host.remove(&string(cpu, path_at)?)?,
        F_RENAME => host.rename(&string(cpu, path_at)?, &string(cpu, buf)?)?,
        F_STAT => {
            let info = host.stat(&string(cpu, path_at)?)?;
            cpu.bus.files.set_info(&info);
            put(cpu, buf, &info.mtime.to_le_bytes()[..4]);
        }
        _ => return Err(EINVAL),
    }
    Ok(())
}
