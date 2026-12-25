//! Relative branches.

use crate::Bus;
use crate::table::{Table, rows};

pub(crate) const fn add<B: Bus>(t: &mut Table<B>) {
    rows! { t, flow,
        0x10 2 2 "BPL" Rel "incomplete BPL (10 needs an operand byte)" => { do |c, o| c.core.branch(o, !c.core.n) }
        0x30 2 2 "BMI" Rel "incomplete BMI (30 needs an operand byte)" => { do |c, o| c.core.branch(o, c.core.n) }
        0x50 2 2 "BVC" Rel "incomplete BVC (50 needs an operand byte)" => { do |c, o| c.core.branch(o, !c.core.v) }
        0x70 2 2 "BVS" Rel "incomplete BVS (70 needs an operand byte)" => { do |c, o| c.core.branch(o, c.core.v) }
        0x90 2 2 "BCC" Rel "incomplete BCC (90 needs an operand byte)" => { do |c, o| c.core.branch(o, !c.core.c) }
        0xb0 2 2 "BCS" Rel "incomplete BCS (B0 needs an operand byte)" => { do |c, o| c.core.branch(o, c.core.c) }
        0xd0 2 2 "BNE" Rel "incomplete BNE (D0 needs an operand byte)" => { do |c, o| c.core.branch(o, !c.core.z) }
        0xf0 2 2 "BEQ" Rel "incomplete BEQ (F0 needs an operand byte)" => { do |c, o| c.core.branch(o, c.core.z) }
    }
}
