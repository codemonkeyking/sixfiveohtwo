//! The host side of the OS shell's file system (ADR 0065): one host directory
//! mounted as /, a current directory, and a small table of open files and
//! directory listings. Every host access goes through a directory handle that
//! no path leaves, with `..` and symlinks included. A program is
//! always an image for the shell's loader (ADR 0138).

mod dev;
mod errno;
mod image;
mod program;
mod redirect;

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::vec;

use cap_std::ambient_authority;
use cap_std::fs::{
    Dir, DirBuilder, DirBuilderExt, Metadata, MetadataExt, OpenOptions, OpenOptionsExt,
};
use six_assemble::hostfile;
use six_computer::filedev::FileInfo;
use six_computer::rtc::LocalTime;
use six_computer::serial::Serial;

pub use dev::{Console, NoConsole};
use dev::{DEV, Device, is_dev};
pub use errno::Errno;
pub use image::{IMAGE_STAGE, build_image};
pub use program::{
    COMMANDS, PROGRAM_BASE, Program, Refusal, SHELL_BASE, SHELL_END, Traced, is_shell,
};
use redirect::Redirect;
pub use six_text::Bank;

// Open modes.
pub const MODE_READ: u8 = 0;
pub const MODE_WRITE: u8 = 1;
pub const MODE_APPEND: u8 = 2;

/// Files or listings open at once.
pub const HANDLES: usize = 4;

/// The most bytes one read or write moves.
pub const BLOCK_SIZE: usize = 256;

enum Handle {
    /// A file open to read.
    Read(File),
    /// A file open to write or append.
    Write(File),
    List(vec::IntoIter<FileInfo>),
    Device(Device),
}

/// Compiles the C file at a host path into a load image (ADR 0071).
pub type Compiler = Box<dyn Fn(&Path) -> Result<Vec<u8>, String>>;

/// Compiles the C file at a host path into assembly, with the lines and the
/// variables of the source in comments if asked to (ADR 0191).
pub type Assembler = Box<dyn Fn(&Path, bool) -> Result<Vec<u8>, String>>;

/// The files that a program has open.
pub struct Handles([Option<Handle>; HANDLES]);

impl Default for Handles {
    fn default() -> Self {
        Handles([const { None }; HANDLES])
    }
}

/// One mounted root and its open handles.
pub struct Fs {
    root: Dir,
    host_dir: PathBuf,
    cwd: Vec<u8>,
    handles: [Option<Handle>; HANDLES],
    red: Redirect,
    staged: Vec<u8>,
    /// Holds pipe files. The default is the system's temporary directory.
    pub temp_dir: PathBuf,
    /// Without it C programs are refused.
    pub compile: Option<Compiler>,
    /// The assembly of a C source, for the names of its functions.
    pub assembly: Option<Assembler>,
    /// The host directory of system includes (include/kernal.asm and the like).
    /// An .asm file in the root may include files inside the root and inside
    /// this directory, and nowhere else.
    pub include_dir: Option<PathBuf>,
    /// The line of /dev/serial.
    pub serial: Serial,
    /// The time source of /dev/rtc.
    pub now: Box<dyn FnMut() -> LocalTime>,
    /// Makes `exec` hand an .asm or .c file back, so the shell builds it with
    /// run, cc and asm instead of the host (ADR 0100). It applies only while
    /// the tools are installed in /bin.
    pub native_build: bool,
}

/// The name of an absolute path below the root.
fn rel(abs: &[u8]) -> &Path {
    match abs.strip_prefix(b"/").unwrap_or(abs) {
        b"" => Path::new("."),
        name => Path::new(OsStr::from_bytes(name)),
    }
}

/// The part after the last slash.
fn base(path: &[u8]) -> &[u8] {
    match path.rsplit(|&b| b == b'/').next() {
        Some(b"") | None => b"/",
        Some(name) => name,
    }
}

/// The part before the last slash.
fn parent(abs: &[u8]) -> &[u8] {
    match abs.iter().rposition(|&b| b == b'/') {
        Some(0) | None => b"/",
        Some(at) => &abs[..at],
    }
}

fn join(dir: &[u8], name: &[u8]) -> Vec<u8> {
    clean(&[dir, b"/", name].concat())
}

fn clean(path: &[u8]) -> Vec<u8> {
    let path = hostfile::clean(Path::new(OsStr::from_bytes(path)));
    path.into_os_string().into_encoded_bytes()
}

fn describe(name: &[u8], info: &Metadata) -> FileInfo {
    FileInfo {
        name: name.to_vec(),
        dir: info.is_dir(),
        size: info.len(),
        mtime: info.mtime(),
    }
}

/// Reads until `buf` is full or the file ends.
fn read_full(file: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match file.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(got) => n += got,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(err) => return Err(err),
        }
    }
    Ok(n)
}

impl Fs {
    /// Mounts the host directory `dir` as /.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let fail = |operation| move |err: io::Error| hostfile::describe(operation, dir, &err);
        if !dir.metadata().map_err(fail("stat"))?.is_dir() {
            return Err(format!("not a directory: {}", dir.display()));
        }
        let root = Dir::open_ambient_dir(dir, ambient_authority()).map_err(fail("open"))?;
        Ok(Fs {
            root,
            host_dir: hostfile::absolute(dir).map_err(fail("open"))?,
            cwd: b"/".to_vec(),
            handles: [const { None }; HANDLES],
            red: Redirect::default(),
            staged: Vec::new(),
            temp_dir: std::env::temp_dir(),
            compile: None,
            assembly: None,
            include_dir: None,
            serial: Serial::default(),
            now: Box::new(LocalTime::now),
            native_build: false,
        })
    }

    /// The absolute current directory.
    pub fn cwd(&self) -> &[u8] {
        &self.cwd
    }

    /// Turns an absolute path, or one from the current directory, into a clean
    /// absolute path. `..` at / stays at /.
    pub fn resolve(&self, path: &[u8]) -> Vec<u8> {
        if path.starts_with(b"/") {
            clean(path)
        } else {
            join(&self.cwd, path)
        }
    }

    fn metadata(&self, abs: &[u8]) -> Result<Metadata, Errno> {
        Ok(self.root.metadata(rel(abs))?)
    }

    /// Changes the current directory to one inside the root.
    pub fn chdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        let abs = self.resolve(path);
        if !self.metadata(&abs)?.is_dir() {
            return Err(Errno::ENOTDIR);
        }
        self.cwd = abs;
        Ok(())
    }

    /// Creates one directory.
    pub fn mkdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        let abs = self.resolve(path);
        if abs == b"/" || abs == DEV {
            return Err(Errno::EEXIST);
        }
        if is_dev(&abs) {
            return Err(Errno::EACCES);
        }
        let builder = &mut DirBuilder::new();
        Ok(self.root.create_dir_with(rel(&abs), builder.mode(0o755))?)
    }

    /// Opens a path to read (a file or a directory listing), to write (create
    /// or truncate), or to append, and gives the handle and what it is.
    pub fn open_file(&mut self, path: &[u8], mode: u8) -> Result<(u8, FileInfo), Errno> {
        let slot = self.handles.iter().position(Option::is_none);
        let slot = slot.ok_or(Errno::EMFILE)?;
        let abs = self.resolve(path);
        let (handle, info) = if is_dev(&abs) {
            self.open_device(&abs, mode)?
        } else if mode == MODE_READ {
            self.open_to_read(&abs)?
        } else {
            self.open_to_write(&abs, mode)?
        };
        self.handles[slot] = Some(handle);
        Ok((slot as u8, info))
    }

    fn open_to_read(&self, abs: &[u8]) -> Result<(Handle, FileInfo), Errno> {
        let info = match self.metadata(abs) {
            Ok(info) => info,
            Err(err) => {
                let include = (err == Errno::ENOENT).then_some(abs);
                return include.and_then(|abs| self.system_include(abs)).ok_or(err);
            }
        };
        let mut entry = describe(base(abs), &info);
        if entry.dir {
            entry.size = 0;
            return Ok((Handle::List(self.list(abs)?.into_iter()), entry));
        }
        if self.red.writes_to(&info) {
            return Err(Errno::EBUSY);
        }
        let file = self.root.open(rel(abs))?.into_std();
        Ok((Handle::Read(file), entry))
    }

    fn open_to_write(&self, abs: &[u8], mode: u8) -> Result<(Handle, FileInfo), Errno> {
        let append = match mode {
            MODE_WRITE => false,
            MODE_APPEND => true,
            _ => return Err(Errno::EINVAL),
        };
        let file = self.create(abs, append)?;
        let mut entry = describe(base(abs), &Metadata::from_file(&file)?);
        entry.dir = false;
        Ok((Handle::Write(file), entry))
    }

    /// Opens a file to write at its end, or an empty one.
    fn create(&self, abs: &[u8], append: bool) -> Result<File, Errno> {
        if self.metadata(abs).is_ok_and(|info| info.is_dir()) {
            return Err(Errno::EISDIR);
        }
        let mut options = OpenOptions::new();
        options.create(true).mode(0o644);
        if append {
            options.append(true);
        } else {
            options.write(true).truncate(true);
        }
        Ok(self.root.open_with(rel(abs), &options)?.into_std())
    }

    fn list(&self, abs: &[u8]) -> Result<Vec<FileInfo>, Errno> {
        let mut entries = Vec::new();
        for entry in self.root.read_dir(rel(abs))? {
            let entry = entry?;
            let name = entry.file_name().into_encoded_bytes();
            let mut info = match entry.metadata() {
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                info => info?,
            };
            if info.is_symlink() {
                info = self.metadata(&join(abs, &name)).unwrap_or(info);
            }
            let mut entry = describe(&name, &info);
            if entry.dir {
                entry.size = 0;
            }
            entries.push(entry);
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(entries)
    }

    /// Opens a file of `include_dir` when `abs` is a path under /include that
    /// the root does not have, so a program in the root finds
    /// include/kernal.asm as /include/kernal.asm, which is where ../include/
    /// from the root or from /bin lands (ADR 0096). The root's own files win.
    fn system_include(&self, abs: &[u8]) -> Option<(Handle, FileInfo)> {
        let name = abs.strip_prefix(b"/include/")?;
        let dir = Dir::open_ambient_dir(self.include_dir.as_ref()?, ambient_authority()).ok()?;
        let file = dir.open(rel(name)).ok()?;
        let info = file.metadata().ok().filter(Metadata::is_file)?;
        Some((Handle::Read(file.into_std()), describe(base(abs), &info)))
    }

    fn handle(&mut self, h: u8) -> Result<&mut Handle, Errno> {
        let slot = self.handles.get_mut(usize::from(h));
        slot.and_then(Option::as_mut).ok_or(Errno::EBADF)
    }

    /// Fills `buf`, at most `BLOCK_SIZE` bytes of it; 0 means the end of the
    /// file. The console serves the devices that need one.
    pub fn read(
        &mut self,
        h: u8,
        buf: &mut [u8],
        console: &mut dyn Console,
    ) -> Result<usize, Errno> {
        let n = buf.len().min(BLOCK_SIZE);
        let buf = &mut buf[..n];
        match self.handle(h)? {
            Handle::Read(file) => Ok(read_full(file, buf)?),
            Handle::Write(_) if n == 0 => Ok(0),
            Handle::Write(_) => Err(Errno::EIO),
            Handle::List(_) => Err(Errno::EISDIR),
            Handle::Device(_) => self.read_device(h, buf, console),
        }
    }

    /// Sets the position of the next read, counted from the start of the file.
    /// A position past the end is allowed, and a read there gives 0 bytes.
    pub fn seek(&mut self, h: u8, at: u32) -> Result<(), Errno> {
        match self.handle(h)? {
            Handle::Read(file) => {
                file.seek(SeekFrom::Start(u64::from(at)))?;
                Ok(())
            }
            Handle::Write(_) => Err(Errno::EBADF),
            Handle::List(_) => Err(Errno::EISDIR),
            Handle::Device(Device::Image { at: position }) => {
                *position = at as usize;
                Ok(())
            }
            Handle::Device(_) => Err(Errno::ESPIPE),
        }
    }

    pub fn write(&mut self, h: u8, data: &[u8], console: &mut dyn Console) -> Result<(), Errno> {
        match self.handle(h)? {
            Handle::Write(file) => Ok(file.write_all(data)?),
            Handle::Read(_) => Err(Errno::EIO),
            Handle::List(_) => Err(Errno::EISDIR),
            Handle::Device(_) => {
                self.write_device(h, data, console);
                Ok(())
            }
        }
    }

    /// The next entry of a listing, or `None` after the last.
    pub fn read_dir(&mut self, h: u8) -> Result<Option<FileInfo>, Errno> {
        match self.handle(h)? {
            Handle::List(entries) => Ok(entries.next()),
            _ => Err(Errno::ENOTDIR),
        }
    }

    pub fn close(&mut self, h: u8) -> Result<(), Errno> {
        self.handle(h)?;
        self.handles[usize::from(h)] = None;
        Ok(())
    }

    /// Hands over the file open for reading at `h`, and frees the handle. The
    /// number is how many bytes are after its position.
    pub fn take(&mut self, h: u8) -> Result<(File, u64), Errno> {
        let file = match self.handle(h)? {
            Handle::Read(file) => file,
            Handle::List(_) => return Err(Errno::EISDIR),
            _ => return Err(Errno::EBADF),
        };
        let left = file.metadata()?.len();
        let left = left.saturating_sub(file.stream_position()?);
        match self.handles[usize::from(h)].take() {
            Some(Handle::Read(file)) => Ok((file, left)),
            _ => Err(Errno::EBADF),
        }
    }

    /// Closes every handle, ends redirection and deletes every pipe file.
    pub fn close_all(&mut self) {
        self.close_handles();
        self.red.end();
    }

    /// Puts away the files that are open, and has others instead.
    pub fn exchange(&mut self, handles: Handles) -> Handles {
        Handles(std::mem::replace(&mut self.handles, handles.0))
    }

    fn close_handles(&mut self) {
        self.handles = [const { None }; HANDLES];
    }

    /// Deletes one file inside the root. A directory is refused.
    pub fn remove(&mut self, path: &[u8]) -> Result<(), Errno> {
        let abs = self.resolve(path);
        if abs == DEV {
            return Err(Errno::EISDIR);
        }
        if is_dev(&abs) {
            return Err(Errno::EACCES);
        }
        if self.metadata(&abs)?.is_dir() {
            return Err(Errno::EISDIR);
        }
        Ok(self.root.remove_file(rel(&abs))?)
    }

    /// Describes a file or directory, with its modification time in seconds
    /// (ADR 0095). Everything under /dev reports time 0.
    pub fn stat(&self, path: &[u8]) -> Result<FileInfo, Errno> {
        let abs = self.resolve(path);
        if is_dev(&abs) {
            return Ok(FileInfo {
                name: base(&abs).to_vec(),
                dir: abs == DEV,
                ..FileInfo::default()
            });
        }
        self.info(&abs)
    }

    /// What `stat` says of a file that is not a device. It finds what
    /// `open_to_read` finds.
    fn info(&self, abs: &[u8]) -> Result<FileInfo, Errno> {
        match self.metadata(abs) {
            Ok(info) => Ok(describe(base(abs), &info)),
            Err(err) => {
                let include = (err == Errno::ENOENT).then_some(abs);
                let found = include.and_then(|abs| self.system_include(abs));
                found.map(|(_, info)| info).ok_or(err)
            }
        }
    }

    /// Moves a file or directory inside the root (ADR 0085). When `to` is a
    /// directory, it moves into it and keeps its name. A file at `to` is
    /// replaced, unless a directory moves. /dev, the root itself, and a
    /// directory moving into itself are refused before anything changes.
    pub fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), Errno> {
        let (from, mut to) = (self.resolve(from), self.resolve(to));
        if is_dev(&from) || is_dev(&to) || from == b"/" {
            return Err(Errno::EACCES);
        }
        let dir = self.metadata(&from)?.is_dir();
        if let Ok(target) = self.metadata(&to) {
            if target.is_dir() {
                to = join(&to, base(&from));
            } else if dir {
                return Err(Errno::EISDIR);
            }
        }
        let inside = |rest: &[u8]| rest.is_empty() || rest.starts_with(b"/");
        if dir && to.strip_prefix(&from[..]).is_some_and(inside) {
            return Err(Errno::EACCES);
        }
        if to == from {
            return Ok(());
        }
        Ok(self.root.rename(rel(&from), &self.root, rel(&to))?)
    }
}
