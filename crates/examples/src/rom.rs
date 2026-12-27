//! The ROM as `asm` builds it in the machine (ADR 0161).

use std::fs;

use six_cc::Session;
use six_testroot::install_shell;

use crate::{Root, repository};

/// Builds the image from the sources in rom/, with the tools of examples/bin.
pub fn build_rom() -> Vec<u8> {
    let root = Root::empty();
    install_shell(&root);
    root.copy("examples/bin/asm", "bin/asm");
    let mut session = Session::open(root.path(), None).unwrap();
    let mut rom = vec![0; 0x10000 - six_rom::BASE];
    for name in ["kernal", "monitor", "shell", "monext"] {
        let source = repository().join(format!("rom/{name}.asm"));
        let source = fs::read_to_string(source).unwrap();
        root.write(&format!("{name}.asm"), six_rom::sorted(&source));
        let said = session.enter(format!("asm {name}.asm").as_bytes());
        assert_eq!(said, "", "{name}");
        let image = fs::read(root.join(name)).unwrap();
        let start = usize::from(u16::from_le_bytes([image[0], image[1]])) - six_rom::BASE;
        // No two sources write the same address, and a gap is 0.
        for (byte, new) in rom[start..].iter_mut().zip(&image[2..]) {
            *byte |= new;
        }
    }
    rom
}
