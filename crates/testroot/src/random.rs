//! Numbers and digests that are the same on every run.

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
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// 64-bit FNV-1a.
pub fn digest(h: u64, data: &[u8]) -> u64 {
    data.iter()
        .fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME))
}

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
