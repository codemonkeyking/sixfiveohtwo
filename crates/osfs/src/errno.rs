use std::io::{self, ErrorKind};

/// A Linux-style error number reported to 6502 code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Errno {
    ENOENT = 2,
    EIO = 5,
    ENOEXEC = 8,
    EBADF = 9,
    EACCES = 13,
    EBUSY = 16,
    EEXIST = 17,
    ENOTDIR = 20,
    EISDIR = 21,
    EINVAL = 22,
    EMFILE = 24,
    ESPIPE = 29,
    ENOSYS = 38,
}

impl Errno {
    /// The Linux-style text of a load that failed.
    pub fn message(self) -> &'static str {
        match self {
            Errno::ENOENT => "No such file or directory",
            Errno::ENOTDIR => "Not a directory",
            Errno::EISDIR => "Is a directory",
            Errno::EACCES => "Permission denied",
            Errno::EMFILE => "Too many open files",
            _ => "I/O error",
        }
    }
}

impl From<io::Error> for Errno {
    /// A path that leads out of the root is a `PermissionDenied`.
    fn from(err: io::Error) -> Self {
        match err.kind() {
            ErrorKind::NotFound => Errno::ENOENT,
            ErrorKind::AlreadyExists | ErrorKind::DirectoryNotEmpty => Errno::EEXIST,
            ErrorKind::NotADirectory => Errno::ENOTDIR,
            ErrorKind::IsADirectory => Errno::EISDIR,
            ErrorKind::PermissionDenied => Errno::EACCES,
            _ => Errno::EIO,
        }
    }
}

impl From<Errno> for u8 {
    fn from(errno: Errno) -> u8 {
        errno as u8
    }
}
