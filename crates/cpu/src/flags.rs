//! Setting and clearing flags.

use crate::Bus;
use crate::table::{Table, rows};

pub(crate) const fn add<B: Bus>(t: &mut Table<B>) {
    rows! { t, row,
        0x18 1 2 "CLC" Imp "incomplete CLC" => { do |c, _| c.core.c = false }
        0x38 1 2 "SEC" Imp "incomplete SEC" => { do |c, _| c.core.c = true }
        0x58 1 2 "CLI" Imp "incomplete CLI" => { do |c, _| c.core.i = false }
        0x78 1 2 "SEI" Imp "incomplete SEI" => { do |c, _| c.core.i = true }
        0xb8 1 2 "CLV" Imp "incomplete CLV" => { do |c, _| c.core.v = false }
        0xd8 1 2 "CLD" Imp "incomplete CLD" => { do |c, _| c.core.d = false }
        0xf8 1 2 "SED" Imp "incomplete SED" => { do |c, _| c.core.d = true }
    }
}
