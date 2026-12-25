use std::fs::File;
use std::io::{Read, Write, pipe};

use go65_tty::raw;
use rustix::fs::OFlags;
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{LocalModes, tcgetattr};

#[test]
fn a_pipe_stays_as_it_is() {
    let (mut reader, mut writer) = pipe().unwrap();
    let state = raw(&reader);
    writer.write_all(b"5").unwrap();
    let mut key = [0];
    reader.read_exact(&mut key).unwrap();
    assert_eq!(&key, b"5");
    drop(state);
}

#[test]
fn a_terminal_gives_keys_at_once_and_is_put_back() {
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let name = ptsname(&master, Vec::new()).unwrap();
    let flags = OFlags::RDWR | OFlags::NOCTTY;
    let slave = rustix::fs::open(&*name, flags, rustix::fs::Mode::empty()).unwrap();
    let (mut master, mut slave) = (File::from(master), File::from(slave));
    let line = LocalModes::ECHO | LocalModes::ICANON;
    let modes = |file: &File| tcgetattr(file).unwrap().local_modes;
    assert!(modes(&slave).contains(line));
    let state = raw(&slave);
    assert!(!modes(&slave).intersects(line));
    assert!(modes(&slave).contains(LocalModes::ISIG));
    // No line end follows.
    master.write_all(b"k").unwrap();
    let mut key = [0];
    slave.read_exact(&mut key).unwrap();
    assert_eq!(&key, b"k");
    drop(state);
    assert!(modes(&slave).contains(line));
}
