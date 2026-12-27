//! Redirect and pipe files (ADR 0068) sit outside the four program handles.
//! Output and input are each one file at most. A pipe file is a host temporary
//! file outside the mounted root: one stage writes it, and the next stage reads
//! it.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;

use cap_std::fs::{Metadata, MetadataExt as _};
use six_assemble::hostfile;
use six_computer::serial::Serial;

use crate::dev::{Target, from_host, is_dev, redirect_target};
use crate::{Errno, Fs, rel};

pub(crate) const CR: u8 = 0x0d;
pub(crate) const LF: u8 = 0x0a;
const EOT: u8 = 0x04;
/// As Go's `bufio` has.
const BUFFER: usize = 4096;

/// A pipe file, which goes when this is dropped.
struct PipeFile(PathBuf);

impl Drop for PipeFile {
    fn drop(&mut self) {
        // It is outside the root, where no program can see it.
        let _ = fs::remove_file(&self.0);
    }
}

/// An end of a redirect. Without a file or a line it is /dev/null.
struct End<F> {
    file: Option<F>,
    line: Option<Serial>,
    pipe: Option<PipeFile>,
}

#[derive(Default)]
pub(crate) struct Redirect {
    out: Option<End<BufWriter<File>>>,
    input: Option<End<BufReader<File>>>,
    /// What the last stage wrote, waiting to be read.
    pending: Option<PipeFile>,
}

impl Redirect {
    pub fn outputs(&self) -> bool {
        self.out.is_some()
    }

    /// Reports whether this is the file the current stage writes to with `>`,
    /// under any name. Reading it would feed a command its own output, which
    /// never ends (ADR 0128).
    pub fn writes_to(&self, info: &Metadata) -> bool {
        let file = self.out.as_ref().and_then(|out| out.file.as_ref());
        let written = file.and_then(|file| file.get_ref().metadata().ok());
        written.is_some_and(|to| (to.dev(), to.ino()) == (info.dev(), info.ino()))
    }

    pub fn put(&mut self, b: u8) {
        let Some(out) = &mut self.out else { return };
        let b = if b == CR { LF } else { b };
        if let Some(line) = &out.line {
            line.send(b, true);
        }
        if let Some(file) = &mut out.file {
            // As with Go's writer, a full disk loses output.
            let _ = file.write_all(&[b]);
        }
    }

    pub fn read(&mut self) -> Option<u8> {
        let input = self.input.as_mut()?;
        if let Some(line) = &input.line {
            return line.receive(true).map(from_host);
        }
        let file = input.file.as_mut()?;
        let b = *file.fill_buf().ok()?.first()?;
        file.consume(1);
        Some(from_host(b))
    }

    /// Closes every redirect and deletes every pipe file.
    pub fn end(&mut self) {
        *self = Redirect::default();
    }

    /// Ends a stage. A pipe file it wrote waits for the next one; a pipe file
    /// it read goes.
    fn stage_done(&mut self) {
        self.input = None;
        if let Some(End {
            file,
            pipe: Some(pipe),
            ..
        }) = self.out.take()
        {
            drop(file); // writes what is left
            self.pending = Some(pipe);
        }
    }
}

impl Fs {
    fn line(&self) -> Result<Serial, Errno> {
        let line = self.serial.clone();
        if line.is_attached() {
            Ok(line)
        } else {
            Err(Errno::EIO)
        }
    }

    /// Takes key input from a file.
    pub fn redirect_in(&mut self, path: &[u8]) -> Result<(), Errno> {
        let abs = self.resolve(path);
        let (mut file, mut line) = (None, None);
        if is_dev(&abs) {
            match redirect_target(&abs, false)? {
                Target::Same => return Ok(()),
                Target::Null => {}
                Target::Serial => line = Some(self.line()?),
            }
        } else {
            if self.metadata(&abs)?.is_dir() {
                return Err(Errno::EISDIR);
            }
            let input = self.root.open(rel(&abs))?.into_std();
            file = Some(BufReader::with_capacity(BUFFER, input));
        }
        self.red.input = Some(End {
            file,
            line,
            pipe: None,
        });
        Ok(())
    }

    /// Creates or truncates a file, or opens it to append, and sends output there.
    pub fn redirect_out(&mut self, path: &[u8], append: bool) -> Result<(), Errno> {
        let abs = self.resolve(path);
        let (mut file, mut line) = (None, None);
        if is_dev(&abs) {
            match redirect_target(&abs, true)? {
                Target::Same => return Ok(()),
                Target::Null => {}
                Target::Serial => line = Some(self.line()?),
            }
        } else {
            let output = self.create(&abs, append)?;
            file = Some(BufWriter::with_capacity(BUFFER, output));
        }
        self.red.out = Some(End {
            file,
            line,
            pipe: None,
        });
        Ok(())
    }

    /// Sends output to a new pipe file in `temp_dir`.
    pub fn pipe_out(&mut self) -> Result<(), Errno> {
        let created = hostfile::create_temp(&self.temp_dir, "six-pipe-");
        let (file, path) = created.map_err(|_| Errno::EIO)?;
        self.red.out = Some(End {
            file: Some(BufWriter::with_capacity(BUFFER, file)),
            line: None,
            pipe: Some(PipeFile(path)),
        });
        Ok(())
    }

    /// Takes input from the pipe file the previous stage wrote.
    pub fn pipe_in(&mut self) -> Result<(), Errno> {
        let pipe = self.red.pending.take().ok_or(Errno::EBADF)?;
        let file = File::open(&pipe.0).map_err(|_| Errno::EIO)?;
        self.red.input = Some(End {
            file: Some(BufReader::with_capacity(BUFFER, file)),
            line: None,
            pipe: Some(pipe),
        });
        Ok(())
    }

    /// Ends one pipeline stage: closes the program handles and the stage's
    /// input and output.
    pub fn stage_done(&mut self) {
        self.close_handles();
        self.red.stage_done();
    }

    /// Whether output and input are redirected.
    pub fn redirects(&self) -> (bool, bool) {
        (self.red.outputs(), self.red.input.is_some())
    }

    /// Appends one output byte, Return as LF. Without a redirect it is dropped.
    pub fn put(&mut self, b: u8) {
        self.red.put(b);
    }

    /// The next input byte, LF as Return, and $04 at the end.
    pub fn get(&mut self) -> u8 {
        self.red.read().unwrap_or(EOT)
    }
}
