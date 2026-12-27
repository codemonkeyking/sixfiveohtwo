//! Serves the file port (ADR 0099) and the standard-I/O port (ADR 0068) from
//! the mounted root.

use six_computer::Devices;
use six_computer::filedev::{Errno, FileDev, FileInfo, SoundFile};
use six_computer::stdio::StdIo;
use six_cpu::Cpu;
use six_osfs::Fs;

use crate::terminal::{Rom, Shared, Terminal};

struct Files {
    fs: Shared<Fs>,
    terminal: Shared<Terminal>,
}

struct Streams(Shared<Fs>);

pub(crate) fn connect(devices: &mut Devices, fs: &Shared<Fs>, terminal: &Shared<Terminal>) {
    fs.borrow_mut().serial = devices.serial();
    devices.set_std_io(Some(Box::new(Streams(fs.clone()))));
    devices.set_file_dev(Some(Box::new(Files {
        fs: fs.clone(),
        terminal: terminal.clone(),
    })));
}

impl StdIo for Streams {
    fn redirects(&self) -> (bool, bool) {
        self.0.borrow().redirects()
    }

    fn put(&mut self, b: u8) {
        self.0.borrow_mut().put(b);
    }

    fn get(&mut self) -> u8 {
        self.0.borrow_mut().get()
    }
}

/// While the console runs the ROM the root is borrowed. The ROM does not ask
/// for it then: the hold bit answers for the streams, and no routine that the
/// console calls has the file port.
impl FileDev for Files {
    fn open(&mut self, path: &[u8], mode: u8) -> Result<(u8, FileInfo), Errno> {
        Ok(self.fs.borrow_mut().open_file(path, mode)?)
    }

    fn read(&mut self, cpu: &mut Cpu<Devices>, handle: u8, buf: &mut [u8]) -> Result<usize, Errno> {
        let terminal = &self.terminal;
        let rom = &mut Rom { cpu, terminal };
        Ok(self.fs.borrow_mut().read(handle, buf, rom)?)
    }

    fn write(&mut self, cpu: &mut Cpu<Devices>, handle: u8, data: &[u8]) -> Result<(), Errno> {
        let terminal = &self.terminal;
        let rom = &mut Rom { cpu, terminal };
        Ok(self.fs.borrow_mut().write(handle, data, rom)?)
    }

    fn seek(&mut self, handle: u8, at: u32) -> Result<(), Errno> {
        Ok(self.fs.borrow_mut().seek(handle, at)?)
    }

    fn close(&mut self, handle: u8) -> Result<(), Errno> {
        Ok(self.fs.borrow_mut().close(handle)?)
    }

    fn close_all(&mut self) {
        self.fs.borrow_mut().close_all();
    }

    fn read_dir(&mut self, handle: u8) -> Result<Option<FileInfo>, Errno> {
        Ok(self.fs.borrow_mut().read_dir(handle)?)
    }

    fn chdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        Ok(self.fs.borrow_mut().chdir(path)?)
    }

    fn mkdir(&mut self, path: &[u8]) -> Result<(), Errno> {
        Ok(self.fs.borrow_mut().mkdir(path)?)
    }

    fn cwd(&self) -> Vec<u8> {
        self.fs.borrow().cwd().to_vec()
    }

    fn remove(&mut self, path: &[u8]) -> Result<(), Errno> {
        Ok(self.fs.borrow_mut().remove(path)?)
    }

    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), Errno> {
        Ok(self.fs.borrow_mut().rename(from, to)?)
    }

    fn stat(&mut self, path: &[u8]) -> Result<FileInfo, Errno> {
        Ok(self.fs.borrow().stat(path)?)
    }

    fn take(&mut self, handle: u8) -> Result<(Box<dyn SoundFile>, u64), Errno> {
        let (file, left) = self.fs.borrow_mut().take(handle)?;
        Ok((Box::new(file), left))
    }
}
