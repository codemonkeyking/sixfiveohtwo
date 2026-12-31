//! Programs that run on a computer of their own.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use six_assemble::{Options, assemble_overlays, listing};
use six_cc::Compiler;
use six_computer::{Computer, Devices, HostedOptions};
use six_cpu::{Cpu, Stop};
use six_debug::{Debug, Go, Program};
use six_testroot::{Root, install_compiler, install_shell};

pub struct Run {
    pub debug: Debug,
    pub computer: Computer,
    fresh: Vec<u8>,
    file: PathBuf,
    origin: u16,
    started: bool,
}

impl Run {
    pub fn c(source: &str) -> Self {
        let root = Root::new(&[("p.c", source)]);
        install_shell(&root);
        install_compiler(&root);
        let compiler = Compiler {
            root: root.path().to_owned(),
            ..Compiler::default()
        };
        let path = root.join("p.c");
        let body = compiler.assembly_with_lines(&path).unwrap();
        Self::build(&body, Path::new(""), &path, &root)
    }

    pub fn asm(source: &str) -> Self {
        let root = Root::new(&[("p.asm", source)]);
        let path = root.join("p.asm");
        Self::build(source.as_bytes(), &path, &path, &root)
    }

    /// Assembly that looks as if `mcc` had made it.
    pub fn made(source: &str) -> Self {
        let root = Root::empty();
        let mut run = Self::build(source.as_bytes(), Path::new(""), &root.join("p.c"), &root);
        // No loader puts the segments anywhere. Each is INC $C2, NOP, DEC $C2
        // and RTS.
        run.fresh[0x7800..0x7806].copy_from_slice(&[0xe6, 0xc2, 0xea, 0xc6, 0xc2, 0x60]);
        run.restart();
        run
    }

    fn build(body: &[u8], own: &Path, file: &Path, root: &Root) -> Self {
        let options = Options {
            dir: Some(root.path()),
            root: Some(root.path()),
            allow: None,
            ..Default::default()
        };
        let found = listing(body, own, &options).unwrap();
        let program = Program::new(found, &root.join("lib/mcc"));
        let mut computer = Computer::new();
        let (origin, _) = assemble_overlays(&mut computer.cpu, body, &options).unwrap();
        // The command line, which the C library reads.
        computer.cpu.core.memory[0x0600..0x0602].copy_from_slice(b"p\0");
        computer.cpu.core.memory[0xae..0xb0].copy_from_slice(&[1, 6]);
        let mut run = Run {
            debug: Debug::new(program),
            fresh: computer.cpu.core.memory.to_vec(),
            computer,
            file: file.to_owned(),
            origin,
            started: false,
        };
        run.restart();
        run
    }

    /// The file of the source itself.
    pub fn main(&self) -> usize {
        self.debug.program.file(&self.file).unwrap()
    }

    pub fn restart(&mut self) {
        self.computer.cpu.core.memory.copy_from_slice(&self.fresh);
        self.debug.start(self.origin);
        self.started = false;
    }

    /// Goes on until the program stops, and gives the calls, or `end`.
    pub fn go(&mut self, how: Go) -> String {
        self.debug.go(how);
        let debug = &mut self.debug;
        let mut stop = |cpu: &mut Cpu<Devices>| debug.see(&cpu.core);
        let mut options = HostedOptions {
            stop: Some(&mut stop),
            ..HostedOptions::default()
        };
        let result = if std::mem::replace(&mut self.started, true) {
            self.computer.run_hosted(0, &mut options)
        } else {
            self.computer.cpu.core.pc = 0;
            self.computer.call(self.origin, &mut options)
        };
        match result.stop {
            Stop::Rts => "end".into(),
            Stop::Break => self.calls(),
            other => panic!("stopped: {other}"),
        }
    }

    pub fn calls(&self) -> String {
        let calls = self.debug.calls(&self.computer.cpu.core);
        let calls: Vec<_> = calls
            .iter()
            .map(|call| format!("{}:{}", call.name, call.line))
            .collect();
        calls.join(" ")
    }
}
