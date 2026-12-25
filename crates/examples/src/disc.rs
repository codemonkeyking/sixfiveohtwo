use std::cell::RefCell;
use std::fs;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::rc::Rc;

use go65_computer::Devices;
use go65_computer::filedev::{Errno, FileDev, FileInfo, SoundFile};
use go65_cpu::Cpu;
use go65_osfs::HANDLES;

use crate::repository;

const SONG_FILE: &[u8] = b"/lib/carols/songs";
pub const SCENE_FILE: &str = "/lib/xmas/scene";
/// Where a program with segments in its image is.
pub const IMAGE_FILE: &str = "/bin/prog.img";
pub const WHISTLE: &str = "/bin/whistle.mp3";

/// A file port with the songs and the scene, the image of the program that
/// runs, and the recording.
pub struct Disc {
    /// The recording, if there is one.
    pub whistle: Option<Vec<u8>>,
    /// How often a program asked for it, or for a file that is not there.
    pub asked: u32,
    pub songs: Option<Vec<u8>>,
    pub scene: Option<Vec<u8>>,
    pub image: Option<Vec<u8>>,
    pub open: [Option<Cursor<Vec<u8>>>; HANDLES],
}

impl Default for Disc {
    fn default() -> Self {
        let read = |name: &str| fs::read(repository().join("examples/lib").join(name)).ok();
        Disc {
            whistle: None,
            asked: 0,
            songs: read("carols/songs"),
            scene: read("xmas/scene"),
            image: None,
            open: Default::default(),
        }
    }
}

const ENOENT: Errno = 2;
const EBADF: Errno = 9;
const EMFILE: Errno = 24;
const ENOSYS: Errno = 38;

pub(crate) struct Port(pub Rc<RefCell<Disc>>);

impl Port {
    fn with<T>(
        &self,
        handle: u8,
        f: impl FnOnce(&mut Option<Cursor<Vec<u8>>>) -> Option<T>,
    ) -> Result<T, Errno> {
        let slot = &mut self.0.borrow_mut().open[usize::from(handle)];
        f(slot).ok_or(EBADF)
    }
}

impl FileDev for Port {
    fn open(&mut self, path: &[u8], _: u8) -> Result<(u8, FileInfo), Errno> {
        let disc = &mut *self.0.borrow_mut();
        let data = match path {
            SONG_FILE => &disc.songs,
            _ if path == SCENE_FILE.as_bytes() => &disc.scene,
            _ if path == IMAGE_FILE.as_bytes() => &disc.image,
            _ => {
                disc.asked += 1;
                let found = path == WHISTLE.as_bytes();
                if found { &disc.whistle } else { &None }
            }
        };
        let data = data.clone().ok_or(ENOENT)?;
        let handle = disc.open.iter().position(Option::is_none).ok_or(EMFILE)?;
        let info = FileInfo {
            size: data.len() as u64,
            ..FileInfo::default()
        };
        disc.open[handle] = Some(Cursor::new(data));
        Ok((handle as u8, info))
    }

    fn read(&mut self, _: &mut Cpu<Devices>, handle: u8, buf: &mut [u8]) -> Result<usize, Errno> {
        self.with(handle, |file| file.as_mut()?.read(buf).ok())
    }

    fn seek(&mut self, handle: u8, at: u32) -> Result<(), Errno> {
        let at = SeekFrom::Start(at.into());
        self.with(handle, |file| file.as_mut()?.seek(at).ok().map(drop))
    }

    fn close(&mut self, handle: u8) -> Result<(), Errno> {
        self.with(handle, |file| {
            *file = None;
            Some(())
        })
    }

    fn close_all(&mut self) {
        self.0.borrow_mut().open = Default::default();
    }

    fn take(&mut self, handle: u8) -> Result<(Box<dyn SoundFile>, u64), Errno> {
        let file = self.with(handle, Option::take)?;
        let left = file.get_ref().len() as u64 - file.position();
        Ok((Box::new(file), left))
    }

    // The programs do not ask for the rest.

    fn write(&mut self, _: &mut Cpu<Devices>, _: u8, _: &[u8]) -> Result<(), Errno> {
        Err(ENOSYS)
    }

    fn read_dir(&mut self, _: u8) -> Result<Option<FileInfo>, Errno> {
        Err(ENOSYS)
    }

    fn chdir(&mut self, _: &[u8]) -> Result<(), Errno> {
        Err(ENOSYS)
    }

    fn mkdir(&mut self, _: &[u8]) -> Result<(), Errno> {
        Err(ENOSYS)
    }

    fn cwd(&self) -> Vec<u8> {
        b"/".to_vec()
    }

    fn remove(&mut self, _: &[u8]) -> Result<(), Errno> {
        Err(ENOSYS)
    }

    fn rename(&mut self, _: &[u8], _: &[u8]) -> Result<(), Errno> {
        Err(ENOSYS)
    }

    fn stat(&mut self, _: &[u8]) -> Result<FileInfo, Errno> {
        Err(ENOSYS)
    }
}
