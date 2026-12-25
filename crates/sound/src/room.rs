const LINES: usize = 8;
/// The room counts a sample level of 1 as this.
pub(crate) const ROOM_ONE: i64 = 256;

/// How much of each new level a line lets through at once, in 1/256. The rest
/// smooths it, so high tones fade sooner.
const TREBLE: i64 = 154;

// The lengths, in samples, share no factors, so that the echoes never pile
// up. The lines are 32 to 66 ms; the shorter stages before them spread a sound
// out before it enters.
const LINE_LENGTH: [usize; LINES] = [1433, 1601, 1867, 2053, 2251, 2399, 2617, 2903];
const SPREAD_LENGTH: [usize; 3] = [241, 557, 1051];

/// What is left of a level a sample later, in 1/2^64, for each room: a fall of
/// 60 dB in 0.3, 0.4, 0.5, 0.6, 0.75, 0.9, 1.1, 1.4, 1.7, 2.1, 2.7, 3.3, 4.2,
/// 5.2, 6.4 and 8 seconds.
const KEEPS: [u64; 16] = [
    18437115023573487590,
    18439521814790698695,
    18440966040326653344,
    18441928920191769686,
    18442891850332865746,
    18443533831692659314,
    18444117470502505458,
    18444680282560536763,
    18445044464220131306,
    18445368187287429006,
    18445673930956739518,
    18445868497748587949,
    18446056117670115007,
    18446188414915865580,
    18446292599664721929,
    18446382893589712644,
];

/// A ring of samples.
#[derive(Clone, Debug)]
struct Delay {
    ring: Box<[i64]>,
    at: usize,
}

impl Delay {
    fn new(length: usize) -> Self {
        Delay {
            ring: vec![0; length].into(),
            at: 0,
        }
    }

    /// The sample that went in a whole ring ago.
    fn oldest(&self) -> i64 {
        self.ring[self.at]
    }

    fn push(&mut self, v: i64) {
        self.ring[self.at] = v;
        self.at += 1;
        if self.at == self.ring.len() {
            self.at = 0;
        }
    }
}

/// A space that the sound rings in: delay lines that feed each other. Every
/// division rounds toward zero, so the ringing ends.
#[derive(Clone, Debug)]
pub(crate) struct Room {
    /// 1 to 15.
    wet: i64,
    gain: [i64; LINES],
    /// Keeps a long room as loud as a short one, in 1/2^32.
    scale: i64,
    line: [Delay; LINES],
    smooth: [i64; LINES],
    spread: [Delay; SPREAD_LENGTH.len()],
}

impl Room {
    fn new() -> Self {
        Room {
            wet: 0,
            gain: [0; LINES],
            scale: 0,
            line: LINE_LENGTH.map(Delay::new),
            smooth: [0; LINES],
            spread: SPREAD_LENGTH.map(Delay::new),
        }
    }

    /// Takes the room register. Without a level there is no room, and one that
    /// is there keeps ringing when it changes.
    pub fn set(room: &mut Option<Self>, setting: u8) {
        let wet = i64::from(setting & 15);
        if wet == 0 {
            *room = None;
            return;
        }
        let room = room.get_or_insert_with(Room::new);
        room.wet = wet;
        let keep = KEEPS[usize::from(setting >> 4)];
        room.gain = LINE_LENGTH.map(|length| (power(keep, length) >> 32) as i64);
        let middle = power(keep, LINE_LENGTH[LINES / 2]) >> 32;
        room.scale = root(((1 << 32) - ((middle * middle) >> 32)) << 32) as i64;
    }

    /// Takes the next sample and returns what the room adds to it.
    pub fn step(&mut self, mut input: i64) -> i64 {
        for d in &mut self.spread {
            let out = d.oldest() - input / 2;
            d.push(input + out / 2);
            input = out;
        }
        let (mut out, mut shared) = (0, 0);
        let mut back = [0; LINES];
        for i in 0..LINES {
            let v = self.line[i].oldest();
            out += v;
            self.smooth[i] = (v * TREBLE + self.smooth[i] * (256 - TREBLE)) / 256;
            back[i] = self.smooth[i] * self.gain[i] / (1 << 32);
            shared += back[i];
        }
        // Each line hears all the others, and nothing is gained or lost by it.
        shared /= LINES as i64 / 2;
        for (line, back) in self.line.iter_mut().zip(back) {
            line.push(back - shared + input);
            input = -input;
        }
        // Eight unrelated lines add up to about 2.8 times one.
        out * self.scale / (1 << 32) * 91 / 256 * self.wet / 15
    }
}

/// `x` to the `n`, both in 1/2^64.
fn power(mut x: u64, mut n: usize) -> u64 {
    let high = |a: u64, b: u64| ((u128::from(a) * u128::from(b)) >> 64) as u64;
    let mut out = u64::MAX;
    while n > 0 {
        if n & 1 != 0 {
            out = high(out, x);
        }
        x = high(x, x);
        n >>= 1;
    }
    out
}

/// The square root, rounded down.
fn root(x: u64) -> u64 {
    let mut out = 0;
    for bit in (0..32).rev() {
        let next = out | 1 << bit;
        if next * next <= x {
            out = next;
        }
    }
    out
}
