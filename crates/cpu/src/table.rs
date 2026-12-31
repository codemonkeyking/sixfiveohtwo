use crate::{Bus, Cpu, Flat, branches, cmos, control, flags, math, registers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Imp,
    Acc,
    Imm,
    Zp,
    Zpx,
    Zpy,
    Abs,
    Absx,
    Absy,
    Indx,
    Indy,
    Ind,
    Rel,
    /// The rest is only on a 65C02: `(zp)`, `(abs,X)`, and `zp,label`.
    Zpi,
    Absxi,
    Zprel,
}

pub(crate) type Execute<B> = fn(&mut Cpu<B>, u16);

/// One decode-table entry.
pub(crate) struct Row<B: Bus> {
    pub bytes: u8,
    pub cycles: u8,
    pub mnemonic: &'static str,
    pub mode: Mode,
    /// The error text when operand bytes are missing.
    pub missing: &'static str,
    /// The instruction sets the program counter itself.
    pub flow: bool,
    pub execute: Execute<B>,
}

// Not derived, since that would ask for a bus that is `Copy`.
impl<B: Bus> Clone for Row<B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B: Bus> Copy for Row<B> {}

/// Adds rows to a table, one a line: opcode, bytes, base cycles, mnemonic,
/// mode, error text for missing operand bytes, and what it does. Rows under
/// `flow` set the program counter themselves; after the others it moves past
/// the instruction.
macro_rules! rows {
    ($t:ident, $kind:ident,
     $($op:literal $bytes:literal $cycles:literal $mnemonic:literal $mode:ident $missing:literal
       => { $($what:tt)+ })*) => {
        $($t.add($op, $crate::table::Row {
            bytes: $bytes,
            cycles: $cycles,
            mnemonic: $mnemonic,
            mode: $crate::table::Mode::$mode,
            missing: $missing,
            flow: $crate::table::flow!($kind),
            execute: $crate::table::execute!($mode, $($what)+),
        });)*
    };
}

macro_rules! flow {
    (row) => {
        false
    };
    (flow) => {
        true
    };
}

/// `read` gives the operand's value to a method of the core, `write` stores a
/// register, `modify` and `accumulator` change a value in place, `compare`
/// compares a register, and `do` is anything else.
macro_rules! execute {
    ($mode:ident, read $method:ident) => {
        |c, operand| {
            let value = c.read(operand, $crate::table::Mode::$mode);
            c.core.$method(value);
        }
    };
    ($mode:ident, write $register:ident) => {
        |c, operand| {
            let addr = c.address(operand, $crate::table::Mode::$mode, false);
            c.store(addr, c.core.$register);
        }
    };
    ($mode:ident, modify $method:ident) => {
        |c, operand| c.modify(operand, $crate::table::Mode::$mode, $crate::Core::$method)
    };
    ($mode:ident, accumulator $method:ident) => {
        |c, _| c.core.a = c.core.$method(c.core.a)
    };
    ($mode:ident, compare $register:ident) => {
        |c, operand| {
            let left = c.core.$register;
            let value = c.read(operand, $crate::table::Mode::$mode);
            c.core.compare(left, value);
        }
    };
    ($mode:ident, do $what:expr) => {
        $what
    };
}

pub(crate) use {execute, flow, rows};

pub(crate) struct Table<B: Bus>([Option<Row<B>>; 256]);

impl<B: Bus> Table<B> {
    /// Adds an opcode. A duplicate stops the build.
    pub(crate) const fn add(&mut self, op: u8, row: Row<B>) {
        assert!(self.0[op as usize].is_none(), "duplicate opcode");
        self.0[op as usize] = Some(row);
    }

    /// Takes an opcode out, for another row. One that is not there stops the
    /// build.
    pub(crate) const fn remove(&mut self, op: u8) {
        assert!(self.0[op as usize].is_some(), "no such opcode");
        self.0[op as usize] = None;
    }

    const fn build() -> Self {
        let mut t = Table([None; 256]);
        registers::add(&mut t);
        flags::add(&mut t);
        branches::add(&mut t);
        math::add(&mut t);
        control::add(&mut t);
        if B::CMOS {
            cmos::add(&mut t);
        }
        t
    }
}

impl<B: Bus> Cpu<B> {
    const TABLE: &'static Table<B> = &Table::build();
}

pub(crate) fn lookup<B: Bus>(op: u8) -> Option<&'static Row<B>> {
    Cpu::<B>::TABLE.0[usize::from(op)].as_ref()
}

/// The number of opcodes the processor executes.
pub fn opcode_count() -> usize {
    (0..=255).filter(|&op| lookup::<Flat>(op).is_some()).count()
}

/// The base cycles of an opcode, or `None` when it is undocumented.
pub fn opcode_cycles(op: u8) -> Option<u64> {
    lookup::<Flat>(op).map(|row| u64::from(row.cycles))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FlatCmos;

    // The compiler builds the table, which coverage cannot see; here it is
    // built while the test runs.
    #[test]
    fn a_table_built_at_run_time_is_the_same() {
        compare::<Flat>();
        compare::<FlatCmos>();
    }

    fn compare<B: Bus>() {
        let table = Table::<B>::build();
        for op in 0..=255 {
            let (built, used) = (&table.0[usize::from(op)], lookup::<B>(op));
            assert_eq!(built.is_some(), used.is_some(), "${op:02X}");
            if let (Some(a), Some(b)) = (built, used) {
                assert_eq!((a.bytes, a.cycles, a.flow), (b.bytes, b.cycles, b.flow));
                assert_eq!(
                    (a.mnemonic, a.mode, a.missing),
                    (b.mnemonic, b.mode, b.missing)
                );
            }
        }
    }

    #[test]
    #[should_panic(expected = "no such opcode")]
    fn only_a_known_opcode_is_removed() {
        Table::<Flat>::build().remove(0x64);
    }

    #[test]
    #[should_panic(expected = "duplicate opcode")]
    fn a_duplicate_is_refused() {
        flags::add(&mut Table::<Flat>::build());
    }
}
