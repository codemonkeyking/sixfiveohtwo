use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::rc::Rc;

use six_computer::Devices;
use six_computer::filedev::{Errno, FileDev, FileInfo, SoundFile};
use six_cpu::Cpu;
use six_osfs::{HANDLES, MODE_WRITE};

use crate::repository;

/// Where programs may write files: what these begin with.
const SAVES: [&[u8]; 5] = [
    b"/lib/rails/",
    b"/lib/quarry.best",
    b"/tower/",
    b"/lib/realms/",
    b"/lib/ages/",
];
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
    /// What else can only be read.
    pub others: BTreeMap<Vec<u8>, Vec<u8>>,
    pub image: Option<Vec<u8>>,
    /// What programs wrote at these places, or `None` when nothing can be written.
    pub saves: Option<BTreeMap<Vec<u8>, Vec<u8>>>,
    /// How many bytes still fit.
    pub room: usize,
    /// The names of the files that are open to be written.
    pub writing: [Option<Vec<u8>>; HANDLES],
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
            others: BTreeMap::new(),
            image: None,
            saves: Some(BTreeMap::new()),
            room: usize::MAX,
            writing: Default::default(),
            open: Default::default(),
        }
    }
}

const ENOENT: Errno = 2;
const EBADF: Errno = 9;
const EMFILE: Errno = 24;
const ENOSPC: Errno = 28;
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
    fn open(&mut self, path: &[u8], mode: u8) -> Result<(u8, FileInfo), Errno> {
        let disc = &mut *self.0.borrow_mut();
        let saved = SAVES.iter().any(|place| path.starts_with(place));
        if saved && mode == MODE_WRITE {
            let saves = disc.saves.as_mut().ok_or(ENOENT)?;
            saves.insert(path.to_vec(), Vec::new());
        }
        let kept = disc
            .saves
            .as_ref()
            .and_then(|saves| saves.get(path).cloned());
        let data = match path {
            SONG_FILE => &disc.songs,
            _ if path == SCENE_FILE.as_bytes() => &disc.scene,
            _ if path == IMAGE_FILE.as_bytes() => &disc.image,
            _ if saved && kept.is_some() => &kept,
            _ if disc.others.contains_key(path) => &Some(disc.others[path].clone()),
            _ if saved => &None,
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
        disc.writing[handle] = (mode == MODE_WRITE).then(|| path.to_vec());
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

    fn write(&mut self, _: &mut Cpu<Devices>, handle: u8, data: &[u8]) -> Result<(), Errno> {
        let disc = &mut *self.0.borrow_mut();
        let path = disc.writing[usize::from(handle)].as_ref().ok_or(EBADF)?;
        disc.room = disc.room.checked_sub(data.len()).ok_or(ENOSPC)?;
        let saves = disc.saves.as_mut().ok_or(ENOENT)?;
        saves.get_mut(path).ok_or(ENOENT)?.extend(data);
        Ok(())
    }

    fn remove(&mut self, path: &[u8]) -> Result<(), Errno> {
        let saves = &mut self.0.borrow_mut().saves;
        let gone = saves.as_mut().and_then(|saves| saves.remove(path));
        gone.map(drop).ok_or(ENOENT)
    }

    // The programs do not ask for the rest.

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

    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), Errno> {
        let saves = &mut self.0.borrow_mut().saves;
        let saves = saves.as_mut().ok_or(ENOENT)?;
        let data = saves.remove(from).ok_or(ENOENT)?;
        saves.insert(to.to_vec(), data);
        Ok(())
    }

    fn stat(&mut self, _: &[u8]) -> Result<FileInfo, Errno> {
        Err(ENOSYS)
    }
}
