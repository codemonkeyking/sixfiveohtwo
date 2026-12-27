//! The virtual /dev holds the standard streams (ADR 0077). It is served before
//! the mounted root, so a host directory named dev is shadowed.

use six_computer::filedev::FileInfo;

use crate::redirect::{CR, LF};
use crate::{Errno, Fs, Handle, MODE_APPEND, MODE_READ, MODE_WRITE};

pub(crate) const DEV: &[u8] = b"/dev";

/// The session's side of the devices: the screen, the keyboard, and the
/// kernal's random numbers.
pub trait Console {
    /// Draws one character on the screen, past any redirection.
    fn screen(&mut self, _b: u8) {}

    /// The next typed key. With `wait` it blocks for one. `None` means that
    /// none is ready, or that input has ended.
    fn key(&mut self, _wait: bool) -> Option<u8> {
        None
    }

    /// The next byte of the kernal RND, or `None` without a kernal.
    fn random(&mut self) -> Option<u8> {
        None
    }
}

/// Drops output, and has no keys and no random numbers.
pub struct NoConsole;

impl Console for NoConsole {}

/// An open device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Device {
    Stdin,
    Stdout,
    Stderr,
    Null,
    Zero,
    Tty,
    /// The time as text, captured at open.
    Rtc {
        text: Vec<u8>,
        at: usize,
    },
    Random,
    /// The serial line (ADR 0160).
    Serial,
    /// The hidden /dev/image: the image the host last staged for the shell's
    /// loader (ADR 0108). It is read-only and not listed.
    Image {
        at: usize,
    },
}

/// The devices in /dev, in the order a listing gives them.
const DEVICES: [(&str, Device); 9] = [
    ("stdin", Device::Stdin),
    ("stdout", Device::Stdout),
    ("stderr", Device::Stderr),
    ("null", Device::Null),
    ("zero", Device::Zero),
    ("tty", Device::Tty),
    (
        "rtc",
        Device::Rtc {
            text: Vec::new(),
            at: 0,
        },
    ),
    ("random", Device::Random),
    ("serial", Device::Serial),
];

/// Reports whether `abs` is /dev or below it.
pub(crate) fn is_dev(abs: &[u8]) -> bool {
    let rest = abs.strip_prefix(DEV);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(b"/"))
}

fn device(abs: &[u8]) -> Option<Device> {
    let name = abs.strip_prefix(DEV)?.strip_prefix(b"/")?;
    if name == b"image" {
        return Some(Device::Image { at: 0 });
    }
    let mut devices = DEVICES.into_iter();
    let (_, device) = devices.find(|(known, _)| known.as_bytes() == name)?;
    Some(device)
}

/// Copies what follows `at` and moves it.
fn copy_from(text: &[u8], at: &mut usize, buf: &mut [u8]) -> usize {
    let rest = &text[text.len().min(*at)..];
    let n = rest.len().min(buf.len());
    buf[..n].copy_from_slice(&rest[..n]);
    *at += n;
    n
}

impl Fs {
    /// Opens a path at or below /dev.
    pub(crate) fn open_device(
        &mut self,
        abs: &[u8],
        mode: u8,
    ) -> Result<(Handle, FileInfo), Errno> {
        let entry = |name: &str| FileInfo {
            name: name.into(),
            ..FileInfo::default()
        };
        if abs == DEV {
            if mode != MODE_READ {
                return Err(Errno::EISDIR);
            }
            let entries: Vec<_> = DEVICES.iter().map(|(name, _)| entry(name)).collect();
            let info = FileInfo {
                dir: true,
                ..entry("dev")
            };
            return Ok((Handle::List(entries.into_iter()), info));
        }
        let read = mode == MODE_READ;
        let mut device = device(abs).ok_or(if read { Errno::ENOENT } else { Errno::EACCES })?;
        let allowed = match device {
            Device::Image { .. } => read,
            _ if !matches!(mode, MODE_READ | MODE_WRITE | MODE_APPEND) => {
                return Err(Errno::EINVAL);
            }
            Device::Stdin | Device::Rtc { .. } | Device::Random => read,
            Device::Stdout | Device::Stderr => !read,
            Device::Serial if !self.serial.is_attached() => return Err(Errno::EIO),
            Device::Null | Device::Zero | Device::Tty | Device::Serial => true,
        };
        if !allowed {
            return Err(Errno::EACCES);
        }
        let mut info = entry("");
        info.name = crate::base(abs).to_vec();
        match &mut device {
            Device::Image { .. } => info.size = self.staged.len() as u64,
            Device::Rtc { text, .. } => {
                let t = (self.now)();
                *text = format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}\n",
                    t.year, t.month, t.day, t.hour, t.minute, t.second
                )
                .into_bytes();
            }
            _ => {}
        }
        Ok((Handle::Device(device), info))
    }

    /// Reads from the device at a handle. stdin is the redirect file or pipe,
    /// LF as Return, with 0 bytes at its end or when input is not redirected.
    pub(crate) fn read_device(
        &mut self,
        h: u8,
        buf: &mut [u8],
        console: &mut dyn Console,
    ) -> Result<usize, Errno> {
        let Some(Handle::Device(device)) = &mut self.handles[usize::from(h)] else {
            return Err(Errno::EBADF);
        };
        let mut n = 0;
        match device {
            Device::Zero => {
                buf.fill(0);
                n = buf.len();
            }
            Device::Rtc { text, at } => n = copy_from(text, at, buf),
            Device::Image { at } => n = copy_from(&self.staged, at, buf),
            Device::Random => {
                for b in &mut *buf {
                    *b = console.random().ok_or(Errno::EIO)?;
                }
                n = buf.len();
            }
            Device::Stdin => {
                while n < buf.len()
                    && let Some(b) = self.red.read()
                {
                    buf[n] = b;
                    n += 1;
                }
            }
            // Waits for one key, then takes the keys that are ready.
            Device::Tty => {
                while n < buf.len()
                    && let Some(b) = console.key(n == 0)
                {
                    buf[n] = b;
                    n += 1;
                }
            }
            // Waits for one byte, then takes those that are there.
            Device::Serial => {
                while n < buf.len()
                    && let Some(b) = self.serial.receive(n == 0)
                {
                    buf[n] = b;
                    n += 1;
                }
            }
            Device::Stdout | Device::Stderr | Device::Null => {}
        }
        Ok(n)
    }

    /// Writes to the device at a handle. stdout follows a redirect; stderr, tty
    /// and a stdout without one draw on the screen; null and zero discard.
    pub(crate) fn write_device(&mut self, h: u8, data: &[u8], console: &mut dyn Console) {
        let Some(Handle::Device(device)) = &self.handles[usize::from(h)] else {
            return;
        };
        let screen = match device {
            Device::Null | Device::Zero => return,
            Device::Serial => return data.iter().for_each(|&b| self.serial.send(b, true)),
            Device::Stdout => !self.red.outputs(),
            _ => true,
        };
        for &b in data {
            if screen {
                console.screen(b);
            } else {
                self.red.put(b);
            }
        }
    }
}

/// What a redirect to or from a path below /dev does.
pub(crate) enum Target {
    /// The stream goes where it goes already.
    Same,
    Null,
    Serial,
}

/// Accepts the stream itself, null and the serial line, and refuses anything
/// else.
pub(crate) fn redirect_target(abs: &[u8], output: bool) -> Result<Target, Errno> {
    match device(abs) {
        Some(Device::Null) => Ok(Target::Null),
        Some(Device::Serial) => Ok(Target::Serial),
        Some(Device::Stdout | Device::Stderr) if output => Ok(Target::Same),
        Some(Device::Stdin) if !output => Ok(Target::Same),
        None => Err(Errno::ENOENT),
        _ => Err(Errno::EACCES),
    }
}

/// A byte of a host file as a program reads it.
pub(crate) fn from_host(b: u8) -> u8 {
    if b == LF { CR } else { b }
}
