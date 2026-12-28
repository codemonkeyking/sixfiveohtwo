//! Starts the program with the real terminal, clock, ffmpeg, window and speaker.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;
use std::{env, thread};

use signal_hook::consts::SIGPIPE;
use signal_hook::low_level::emulate_default_handler;
use six::{App, Launch, System, dialog};
use six_movie::Recorder;
use six_speaker::Speaker;
use six_tty::raw;
use six_window::Opener;

/// Standard output without a buffer, so that a prompt is seen. When it is gone
/// the program ends, as programs do that have not taken over SIGPIPE.
struct Stdout;

impl Write for Stdout {
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        let mut out = io::stdout().lock();
        let written = out.write_all(text).and_then(|()| out.flush());
        if let Err(err) = &written
            && err.kind() == ErrorKind::BrokenPipe
        {
            emulate_default_handler(SIGPIPE)?;
        }
        written.map(|()| text.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Reports whether this is a terminal or another character device.
fn is_tty(stream: impl AsFd) -> bool {
    let file = stream.as_fd().try_clone_to_owned().map(File::from);
    let info = file.and_then(|file| file.metadata());
    info.is_ok_and(|info| info.file_type().is_char_device())
}

fn launch(app: Option<&App>, args: &[OsString]) -> Result<Option<Launch>, String> {
    let Some(app) = app else {
        return Launch::parse(args, &mut Stdout);
    };
    let home = env::var_os("HOME").ok_or("HOME is not set")?;
    app.launch(Path::new(&home)).map(Some)
}

fn start(window: Opener, app: Option<&App>, args: &[OsString]) -> Result<(), String> {
    let Some(launch) = launch(app, args)? else {
        return Ok(());
    };
    let system = System {
        input: Box::new(io::stdin()),
        in_tty: is_tty(io::stdin()),
        out: Rc::new(RefCell::new(Stdout)),
        out_tty: is_tty(io::stdout()),
        env: Box::new(|name| env::var_os(name)),
        sleep: Box::new(thread::sleep),
        create_movie: Box::new(|path| Ok(Box::new(Recorder::create(path)?))),
        raw: Box::new(|| Box::new(raw(io::stdin()))),
        open_window: Box::new(|| window.open()),
        open_speaker: Box::new(|| Box::new(Speaker::new(io::stderr()))),
        listen: Box::new(six_dap::listen),
    };
    launch.run(system).map(drop)
}

fn main() -> ExitCode {
    // The error is printed here, since macOS may end the process as soon as
    // the program has ended.
    six_window::run(|window| {
        let args: Vec<_> = env::args_os().skip(1).collect();
        let app = env::current_exe().ok();
        let app = app.and_then(|exe| App::find(&exe, &args));
        match start(window, app.as_ref(), &args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                // Nobody can be told that standard error is gone.
                let _ = writeln!(io::stderr(), "{err}");
                if app.is_some() {
                    let _ = dialog(&err).status();
                }
                ExitCode::FAILURE
            }
        }
    })
}
