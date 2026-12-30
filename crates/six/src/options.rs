use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::coverage::paths;
use crate::number::{boolean, integer};

/// Where the shell's .asm and .c programs are built (ADR 0100).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Host,
    Native,
}

/// What the command line asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub files: Vec<PathBuf>,
    /// The processor's clock, or 0 for its default.
    pub hz: i64,
    pub root: Option<PathBuf>,
    /// Whom the serial line calls, or `:port` to wait for callers.
    pub serial: Option<String>,
    /// The same for the DCC port.
    pub dcc: Option<String>,
    /// The port at which it waits for an editor that debugs.
    pub debug: Option<u16>,
    /// The system's include files, which an app has with it. No option sets it.
    pub include: Option<PathBuf>,
    pub headless: bool,
    pub screenshot: Option<PathBuf>,
    /// The ticks at which there is a screenshot too, upward.
    pub ticks: Vec<u64>,
    /// The source whose routines are timed.
    pub profile: Option<PathBuf>,
    /// The sources whose lines are looked for.
    pub coverage: Vec<PathBuf>,
    pub wav: Option<PathBuf>,
    pub video: Option<PathBuf>,
    /// Ends the run after about this many, unless 0.
    pub cycles: u64,
    /// Boots the monitor or the shell without the power-on beep.
    pub no_beep: bool,
    /// Boots the shell in a window without the startup screen. There is no
    /// window yet.
    pub no_splash: bool,
    pub build: Option<Build>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Switch,
    Number,
    Text,
}

/// In the order of the help.
const OPTIONS: [(&str, Kind, &str); 16] = [
    (
        "build",
        Kind::Text,
        "build .asm programs, and .c programs out of sight, with the host (host), or all of them in the session (native); default host with -headless, else native",
    ),
    (
        "coverage",
        Kind::Text,
        "print which lines of these .asm and .c files, with commas between them, ran and which never did, when the run ends",
    ),
    (
        "cycles",
        Kind::Number,
        "end a .asm run or a -root session after about this many CPU cycles",
    ),
    (
        "dcc",
        Kind::Text,
        "attach the DCC port to this TCP address, host:port, or wait for callers on this computer at :port; packets go both ways as lines of text such as 81 F8 79",
    ),
    (
        "debug",
        Kind::Text,
        "with -root, let an editor on this computer debug programs of the shell over the Debug Adapter Protocol at this TCP port, such as :4711",
    ),
    (
        "headless",
        Kind::Switch,
        "run without a window (or set SIX_NO_WINDOW)",
    ),
    ("hz", Kind::Number, "CPU clock Hertz (default 1023000)"),
    (
        "nobeep",
        Kind::Switch,
        "boot the monitor or the OS shell without the power-on beep",
    ),
    (
        "nosplash",
        Kind::Switch,
        "boot the OS shell in a window without the startup screen",
    ),
    (
        "profile",
        Kind::Text,
        "print the cycles that each routine of this .asm or .c file took, when the run ends",
    ),
    (
        "root",
        Kind::Text,
        "boot the OS shell with this host directory mounted as /",
    ),
    (
        "screenshot",
        Kind::Text,
        "write the screen to this PNG file when the run ends",
    ),
    (
        "serial",
        Kind::Text,
        "attach the serial line to this TCP address, host:port, or wait for callers on this computer at :port",
    ),
    (
        "ticks",
        Kind::Text,
        "with -screenshot file.png, also write file-60.png at tick 60 of the run, and so on for each number of a list such as 60,300; a tick is 17050 cycles",
    ),
    (
        "video",
        Kind::Text,
        "record the run's screen and sound to this MP4 file (needs ffmpeg)",
    ),
    ("wav", Kind::Text, "write the run's sound to this WAV file"),
];

const USAGE: &str = "\
Usage: six [-hz n] [-headless] [-screenshot file.png] [-ticks n,n] [-profile file] [-coverage file,file] [-wav file.wav] [-video file.mp4] [-nobeep] [-nosplash] [-build host|native] [-cycles n] [-serial address] [-dcc address] [-debug :port] [-root dir | file.asm ...]
Assemble and run .asm files, then exit. With -root, boot the OS shell. Otherwise enter the monitor.
";

fn help() -> String {
    let mut text = USAGE.to_owned();
    for (name, kind, what) in OPTIONS {
        let value = match kind {
            Kind::Switch => "",
            Kind::Number => " int",
            Kind::Text => " string",
        };
        text += &format!("  -{name}{value}\n    \t{what}\n");
    }
    text
}

/// What is not known until all options are read.
#[derive(Default)]
struct Pending {
    cycles: Option<i64>,
    build: OsString,
    ticks: OsString,
    debug: OsString,
}

fn path(value: &OsStr) -> Option<PathBuf> {
    Some(PathBuf::from(value)).filter(|path| !path.as_os_str().is_empty())
}

impl Launch {
    /// Reads the options as Go's `flag` package does. Help and what is wrong
    /// with the syntax go to `out`. The result is `None` if only help was asked
    /// for.
    pub fn parse(args: &[OsString], out: &mut dyn Write) -> Result<Option<Self>, String> {
        let mut launch = Launch::default();
        let mut pending = Pending::default();
        let mut args = args.iter();
        loop {
            let rest = args.as_slice();
            let Some((name, value)) = args.next().and_then(|arg| split(arg)) else {
                launch.files = rest.iter().map(PathBuf::from).collect();
                break;
            };
            if name == "-" {
                launch.files = args.map(PathBuf::from).collect();
                break;
            }
            match launch.option(&name, value, &mut args, &mut pending) {
                Ok(true) => {}
                // Nobody can be told that the output is gone.
                Ok(false) => {
                    let _ = out.write_all(help().as_bytes());
                    return Ok(None);
                }
                Err(err) => {
                    let _ = write!(out, "{err}\n{}", help());
                    return Err(err);
                }
            }
        }
        launch.settle(pending)?;
        Ok(Some(launch))
    }

    /// Takes one option, and its value from `args` if it has none of its own.
    /// The result is false if it asks for help.
    fn option<'a>(
        &mut self,
        name: &str,
        value: Option<&'a OsStr>,
        args: &mut impl Iterator<Item = &'a OsString>,
        pending: &mut Pending,
    ) -> Result<bool, String> {
        if name.is_empty() || name.starts_with(['-', '=']) {
            // The name is what follows the first dashes, so this is the option.
            return Err(format!("bad flag syntax: {name}"));
        }
        let Some((_, kind, _)) = OPTIONS.iter().find(|option| option.0 == name) else {
            if let "help" | "h" = name {
                return Ok(false);
            }
            return Err(format!("flag provided but not defined: -{name}"));
        };
        let value = match (value, kind) {
            (Some(value), _) => value,
            (None, Kind::Switch) => OsStr::new("true"),
            (None, _) => args
                .next()
                .ok_or_else(|| format!("flag needs an argument: -{name}"))?,
        };
        let text = value.to_string_lossy();
        match kind {
            Kind::Switch => {
                let on = boolean(&text)
                    .map_err(|err| format!("invalid boolean value {text:?} for -{name}: {err}"))?;
                match name {
                    "headless" => self.headless = on,
                    "nobeep" => self.no_beep = on,
                    _ => self.no_splash = on,
                }
            }
            Kind::Number => {
                let n = integer(&text)
                    .map_err(|err| format!("invalid value {text:?} for flag -{name}: {err}"))?;
                match name {
                    "hz" => self.hz = n,
                    _ => pending.cycles = Some(n),
                }
            }
            Kind::Text => match name {
                "build" => pending.build = value.to_owned(),
                "coverage" => self.coverage = paths(&text),
                "dcc" => self.dcc = Some(text.into()).filter(|text: &String| !text.is_empty()),
                "debug" => pending.debug = value.to_owned(),
                "profile" => self.profile = path(value),
                "root" => self.root = path(value),
                "screenshot" => self.screenshot = path(value),
                "serial" => {
                    self.serial = Some(text.into()).filter(|text: &String| !text.is_empty())
                }
                "ticks" => pending.ticks = value.to_owned(),
                "video" => self.video = path(value),
                _ => self.wav = path(value),
            },
        }
        Ok(true)
    }

    /// Checks what depends on more than one option.
    fn settle(&mut self, pending: Pending) -> Result<(), String> {
        self.build = match pending.build.to_string_lossy().as_ref() {
            "" => None,
            "host" => Some(Build::Host),
            "native" => Some(Build::Native),
            other => return Err(format!("-build must be host or native, got {other:?}")),
        };
        if let Some(cycles) = pending.cycles {
            if cycles <= 0 {
                return Err(format!("-cycles must be greater than 0, got {cycles}"));
            }
            if self.files.is_empty() && self.root.is_none() {
                return Err("-cycles needs .asm files or -root".into());
            }
            self.cycles = cycles.unsigned_abs();
        }
        self.debug = port(&pending.debug.to_string_lossy())?;
        if self.debug.is_some() && self.root.is_none() {
            return Err("-debug needs -root".into());
        }
        self.ticks = ticks(&pending.ticks.to_string_lossy())?;
        if !self.ticks.is_empty() && self.screenshot.is_none() {
            return Err("-ticks needs -screenshot".into());
        }
        if !self.coverage.is_empty() && self.profile.is_some() {
            return Err("-coverage cannot be combined with -profile".into());
        }
        if self.root.is_some() && !self.files.is_empty() {
            return Err("-root cannot be combined with .asm files".into());
        }
        Ok(())
    }
}

/// Reads the port of -debug. There is no host, as only this computer can reach
/// it.
fn port(text: &str) -> Result<Option<u16>, String> {
    if text.is_empty() {
        return Ok(None);
    }
    let port = text.strip_prefix(':').and_then(|port| port.parse().ok());
    let port = port.filter(|&port: &u16| port > 0);
    let port = port.ok_or_else(|| format!("-debug must be a port such as :4711, got {text:?}"))?;
    Ok(Some(port))
}

/// Reads a list of ticks, which may be empty.
fn ticks(text: &str) -> Result<Vec<u64>, String> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let number = |n: &str| n.parse().ok().filter(|&n: &u64| n > 0);
    let ticks: Option<Vec<_>> = text.split(',').map(number).collect();
    let mut ticks = ticks.ok_or_else(|| {
        format!("-ticks must be numbers from 1 with commas between, got {text:?}")
    })?;
    ticks.sort_unstable();
    ticks.dedup();
    Ok(ticks)
}

/// Splits an option into its name and the value after an equals sign. "--"
/// gives the name "-", one with a bad syntax gives all of it, and what is no
/// option gives nothing.
fn split(arg: &OsStr) -> Option<(String, Option<&OsStr>)> {
    let all = arg.as_bytes();
    let name = match all {
        b"--" => return Some(("-".into(), None)),
        [b'-', b'-', name @ ..] | [b'-', name @ ..] if !name.is_empty() => name,
        _ => return None,
    };
    if let [b'-' | b'=', ..] = name {
        return Some((arg.to_string_lossy().into_owned(), None));
    }
    let mut parts = name.splitn(2, |&b| b == b'=');
    let name = String::from_utf8_lossy(parts.next().unwrap_or_default()).into_owned();
    Some((name, parts.next().map(OsStr::from_bytes)))
}
