//! Records a run as an MP4 file (ADR 0117). The sound samples are the video's
//! clock, so the picture cannot drift from the sound. It is the Rust version of
//! the Go package `internal/movie`.

mod frames;

use std::ffi::OsString;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};

use go65_assemble::hostfile::{TempDir, clean, describe, join, reason};
use go65_display::Image;
use go65_sound::{Output, Wav};

pub use frames::{FRAME_BYTES, FRAME_RATE, Frames, HEIGHT, SAMPLES_PER_FRAME, WIDTH};

/// Writes a movie of the run. It works in a temporary directory beside the
/// movie, which goes with it. A recorder that is dropped leaves nothing.
pub struct Recorder {
    path: PathBuf,
    ffmpeg: PathBuf,
    encoder: Child,
    /// What the encoder reads, until the end.
    frames: Option<Frames<ChildStdin>>,
    wav: Option<Wav>,
    /// The first failure, which `finish` reports.
    err: Option<String>,
    dir: TempDir,
}

/// Looks for ffmpeg in the directories of a PATH variable.
pub fn find_ffmpeg(path: Option<OsString>) -> Result<PathBuf, String> {
    let path = path.unwrap_or_default();
    let runs = |file: &PathBuf| {
        let info = fs::metadata(file);
        info.is_ok_and(|info| info.is_file() && info.permissions().mode() & 0o111 != 0)
    };
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("ffmpeg"))
        .find(runs)
        .ok_or_else(|| "needs ffmpeg: exec: \"ffmpeg\": executable file not found in $PATH".into())
}

impl Recorder {
    /// Starts recording to `path`. It fails when ffmpeg is not installed or the
    /// directory of `path` cannot be written.
    pub fn create(path: &Path) -> Result<Self, String> {
        Self::with_ffmpeg(&find_ffmpeg(std::env::var_os("PATH"))?, path)
    }

    pub fn with_ffmpeg(ffmpeg: &Path, path: &Path) -> Result<Self, String> {
        const PREFIX: &str = ".go65-video-";
        if path.is_dir() {
            return Err(format!("{} is a directory", path.display()));
        }
        let beside = clean(path.parent().unwrap_or(path));
        let dir = TempDir::new_in(&beside, PREFIX).map_err(|err| match err.kind() {
            io::ErrorKind::NotFound => describe("stat", &beside, &err),
            _ => describe("mkdir", &beside.join(PREFIX), &err),
        })?;
        let sound = join(dir.path(), Path::new("sound.wav"));
        let wav = Wav::create(&sound).map_err(|err| describe("open", &sound, &err))?;
        let log = dir.path().join("encode.log");
        let mut command = quiet(ffmpeg, &log)?;
        let size = format!("{WIDTH}x{HEIGHT}");
        command.args(["-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size]);
        command.args(["-r", &FRAME_RATE.to_string(), "-i", "-"]);
        let (width, height) = (2 * WIDTH, 2 * HEIGHT);
        let scale = format!("scale={width}:{height}:flags=neighbor:out_color_matrix=bt709");
        command.args(["-vf", &scale, "-c:v", "libx264", "-pix_fmt", "yuv420p"]);
        command.args(["-colorspace", "bt709", "-color_primaries", "bt709"]);
        command.args(["-color_trc", "bt709"]);
        command.arg(join(dir.path(), Path::new("video.mp4")));
        let started = command.stdin(Stdio::piped()).spawn();
        let mut encoder = started.map_err(|err| describe("fork/exec", ffmpeg, &err))?;
        let frames = encoder.stdin.take().map(Frames::new);
        Ok(Recorder {
            path: path.to_owned(),
            ffmpeg: ffmpeg.to_owned(),
            encoder,
            frames,
            wav: Some(wav),
            err: None,
            dir,
        })
    }

    /// Holds a picture for the frames to come.
    pub fn show(&mut self, picture: &Image) {
        if let Some(frames) = &mut self.frames {
            frames.show(picture);
        }
    }

    /// Finishes the movie and puts it in place of any file at the path. A
    /// recording that failed leaves that file alone.
    pub fn finish(mut self) -> Result<(), String> {
        let ended = self.end();
        // The encoder's own message says more than the broken pipe it left.
        let status = self.encoder.wait().map_err(|err| reason(&err))?;
        check(status, &self.dir.path().join("encode.log"))?;
        ended?;
        let movie = join(self.dir.path(), Path::new("movie.mp4"));
        self.join(&movie)?;
        fs::rename(&movie, &self.path).map_err(|err| {
            let (from, to) = (movie.display(), self.path.display());
            format!("rename {from} {to}: {}", reason(&err))
        })
    }

    /// Ends the sound with the frames, and closes both.
    fn end(&mut self) -> Result<(), String> {
        let (frames, wav) = (self.frames.take(), self.wav.take());
        if let Some(err) = self.err.take() {
            return Err(err);
        }
        let (Some(mut frames), Some(mut wav)) = (frames, wav) else {
            return Ok(());
        };
        let done = frames.finish().and_then(|pad| {
            wav.write_samples(&vec![0; pad])?;
            wav.finish()
        });
        done.map(drop).map_err(|err| reason(&err))
    }

    /// Puts the picture and the sound in one file.
    fn join(&self, movie: &Path) -> Result<(), String> {
        let log = self.dir.path().join("join.log");
        let mut command = quiet(&self.ffmpeg, &log)?;
        command.arg("-nostdin");
        for input in ["video.mp4", "sound.wav"] {
            command
                .arg("-i")
                .arg(join(self.dir.path(), Path::new(input)));
        }
        command.args(["-map", "0:v", "-map", "1:a", "-c:v", "copy", "-c:a", "aac"]);
        command.args(["-movflags", "+faststart"]).arg(movie);
        let status = command.stdin(Stdio::null()).status();
        let status = status.map_err(|err| describe("ffmpeg: fork/exec", &self.ffmpeg, &err))?;
        check(status, &log)
    }
}

impl Output for Recorder {
    /// Records samples and the frames that start in them. A failure ends the
    /// recording but not the run: `finish` reports it.
    fn write_samples(&mut self, samples: &[i16]) -> io::Result<()> {
        if let (None, Some(wav), Some(frames)) = (&self.err, &mut self.wav, &mut self.frames) {
            let written = wav.write_samples(samples);
            let written = written.and_then(|()| frames.advance(samples.len()));
            self.err = written.err().map(|err| reason(&err));
        }
        Ok(())
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.frames = None;
        // Neither does anything to an encoder that has ended.
        let _ = self.encoder.kill();
        let _ = self.encoder.wait();
    }
}

/// An ffmpeg that writes only its errors, and those into a file. Ctrl+C in the
/// terminal stops a program in the shell, not the encoder, so it gets a process
/// group of its own.
fn quiet(ffmpeg: &Path, log: &Path) -> Result<Command, String> {
    let file = File::create(log).map_err(|err| describe("open", log, &err))?;
    let mut command = Command::new(ffmpeg);
    command.args(["-v", "error", "-y"]);
    command.stdout(Stdio::null()).stderr(file).process_group(0);
    Ok(command)
}

/// An ffmpeg that failed gives what it said, or how it ended.
fn check(status: ExitStatus, log: &Path) -> Result<(), String> {
    if status.success() {
        return Ok(());
    }
    let text = fs::read(log).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    Err(match (text.trim(), status.code()) {
        ("", Some(code)) => format!("ffmpeg: exit status {code}"),
        ("", None) => format!("ffmpeg: signal {}", status.signal().unwrap_or(0)),
        (text, _) => format!("ffmpeg: {text}"),
    })
}
