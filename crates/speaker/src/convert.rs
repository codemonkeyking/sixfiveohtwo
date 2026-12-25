use std::f64::consts::PI;

/// The samples around each new one that count.
const TAPS: usize = 32;

/// Turns samples at one rate into samples at another, so that the output can
/// keep its own rate.
pub struct Converter {
    /// Weights of the last samples, for each place between two of them.
    weights: Vec<[f32; TAPS]>,
    /// How far each new sample is from the one before, in such places.
    step: usize,
    place: usize,
    /// The last samples, oldest first.
    last: [f32; TAPS],
}

fn divisor(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { divisor(b, a % b) }
}

/// The weight of a sample that is `x` away: a sinc that ends softly (Blackman).
fn weight(x: f64, cutoff: f64) -> f64 {
    let half = TAPS as f64 / 2.0;
    let window = 0.42 + 0.5 * (PI * x / half).cos() + 0.08 * (2.0 * PI * x / half).cos();
    let angle = PI * x * cutoff;
    let sinc = if angle == 0.0 {
        1.0
    } else {
        angle.sin() / angle
    };
    sinc * window
}

impl Converter {
    pub fn new(from: u32, to: u32) -> Self {
        let common = divisor(from, to).max(1);
        let places = (to / common).max(1) as usize;
        // What a lower rate cannot carry is left out.
        let cutoff = (f64::from(to) / f64::from(from)).min(1.0);
        let weights = (0..places).map(|place| {
            let middle = (TAPS / 2 - 1) as f64 + place as f64 / places as f64;
            let row: [f64; TAPS] = std::array::from_fn(|tap| weight(tap as f64 - middle, cutoff));
            let sum: f64 = row.iter().sum();
            row.map(|weight| (weight / sum) as f32)
        });
        Converter {
            weights: weights.collect(),
            step: (from / common) as usize,
            // The first sample is the first one read.
            place: places,
            last: [0.0; TAPS],
        }
    }

    /// The next sample at the new rate. `read` gives the next at the old one.
    pub fn next(&mut self, mut read: impl FnMut() -> i16) -> f32 {
        while self.place >= self.weights.len() {
            self.place -= self.weights.len();
            self.last.rotate_left(1);
            self.last[TAPS - 1] = f32::from(read()) / 32768.0;
        }
        let weights = &self.weights[self.place];
        self.place += self.step;
        let sum: f32 = weights.iter().zip(&self.last).map(|(w, s)| w * s).sum();
        sum.clamp(-1.0, 1.0)
    }
}
