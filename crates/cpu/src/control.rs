//! Jumps, calls, returns, the stack, BRK and NOP.

use crate::table::{Table, rows};
use crate::{Bus, Cpu};

pub(crate) const fn add<B: Bus>(t: &mut Table<B>) {
    rows! { t, row,
        0x08 1 3 "PHP" Imp "incomplete PHP" => { do |c, _| c.push(c.core.pack_status()) }
        0x28 1 4 "PLP" Imp "incomplete PLP" => { do plp }
        0x48 1 3 "PHA" Imp "incomplete PHA" => { do |c, _| c.push(c.core.a) }
        0x68 1 4 "PLA" Imp "incomplete PLA" => { do pla }
        0xea 1 2 "NOP" Imp "incomplete NOP" => { do |_, _| {} }
    }

    rows! { t, flow,
        0x00 1 7 "BRK" Imp "incomplete BRK" => { do brk }
        0x20 3 6 "JSR" Abs "incomplete JSR" => { do jsr }
        0x40 1 6 "RTI" Imp "incomplete RTI" => { do rti }
        0x4c 3 3 "JMP" Abs "incomplete JMP absolute" => { do |c, o| c.core.pc = o }
        0x60 1 6 "RTS" Imp "incomplete RTS" => { do rts }
        0x6c 3 5 "JMP" Ind "incomplete JMP indirect" => { do |c, o| c.core.pc = c.word_same_page(o) }
    }
}

fn brk<B: Bus>(c: &mut Cpu<B>, _: u16) {
    if !c.core.hardware_brk {
        c.core.pc = c.core.pc.wrapping_add(1);
        return;
    }
    let status = c.core.pack_status();
    c.interrupt(c.core.pc.wrapping_add(2), status);
}

fn jsr<B: Bus>(c: &mut Cpu<B>, target: u16) {
    c.push_word(c.core.pc.wrapping_add(2));
    c.core.pc = target;
}

fn plp<B: Bus>(c: &mut Cpu<B>, _: u16) {
    let status = c.pull();
    c.core.unpack_status(status);
}

fn rti<B: Bus>(c: &mut Cpu<B>, operand: u16) {
    plp(c, operand);
    c.core.pc = c.pull_word();
}

fn rts<B: Bus>(c: &mut Cpu<B>, _: u16) {
    c.core.pc = c.pull_word().wrapping_add(1);
}

fn pla<B: Bus>(c: &mut Cpu<B>, _: u16) {
    let value = c.pull();
    c.core.load_a(value);
}
