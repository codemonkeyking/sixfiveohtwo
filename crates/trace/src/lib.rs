//! What the parity programs share (ADR 0133): a generator, a digest, and the
//! printing of blocks of cases. `internal/parity/trace` is the same in Go.

use std::io::{self, BufWriter, Write};

/// splitmix64.
pub struct Random(pub u64);

impl Random {
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.draw() % n
    }
}

/// Where a digest starts.
pub const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
pub const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// 64-bit FNV-1a.
pub fn digest(h: u64, data: &[u8]) -> u64 {
    data.iter()
        .fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME))
}

/// Takes the text of a case.
pub type Line<'a> = &'a mut dyn FnMut(&str);

/// Collects the cases of the blocks. With `only` set it prints that block in
/// full; otherwise it prints a digest of each.
pub struct Trace<W: Write> {
    pub out: W,
    pub only: Option<String>,
    pub n: u32,
}

impl<W: Write> Trace<W> {
    /// Runs `f` unless another block was asked for. The generator is seeded
    /// by the name, so a block gives the same cases by itself.
    pub fn block(&mut self, name: &str, f: impl FnOnce(&mut Random, Line)) -> io::Result<()> {
        let full = self.only.is_some();
        if self.only.as_deref().is_some_and(|only| only != name) {
            return Ok(());
        }
        self.n += 1;
        let mut h = FNV_BASIS;
        let mut result = Ok(());
        let out = &mut self.out;
        f(&mut Random(digest(FNV_BASIS, name.as_bytes())), &mut |s| {
            if full && result.is_ok() {
                result = writeln!(out, "{s}");
            }
            h = digest(digest(h, s.as_bytes()), b"\n");
        });
        if !full {
            writeln!(self.out, "{name}: {h:016X}")?;
        }
        result
    }
}

/// Lets `f` trace its blocks to standard output, and ends with the line that
/// the comparison asks for, so that a trace cut short is not taken for a whole
/// one.
pub fn run(
    only: Option<String>,
    f: impl FnOnce(&mut Trace<BufWriter<io::StdoutLock>>) -> io::Result<()>,
) -> io::Result<()> {
    let mut t = Trace {
        out: BufWriter::new(io::stdout().lock()),
        only,
        n: 0,
    };
    f(&mut t)?;
    if t.only.is_none() {
        writeln!(t.out, "end: {} blocks", t.n)?;
    }
    t.out.flush()
}

// internal/parity/trace has the same values in its tests.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_are_splitmix64() {
        let mut r = Random(0);
        let got = [r.draw(), r.draw(), r.draw()];
        let want = [0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f];
        assert_eq!(got, want);
    }

    #[test]
    fn digest_is_fnv1a() {
        assert_eq!(digest(FNV_BASIS, b""), 0xcbf29ce484222325);
        assert_eq!(digest(FNV_BASIS, b"a"), 0xaf63dc4c8601ec8c);
        assert_eq!(digest(FNV_BASIS, b"foobar"), 0x85944171f73967e8);
    }
}
