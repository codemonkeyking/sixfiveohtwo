//! The reference for a hires page, drawn one pixel at a time.

use go65_computer::Computer;

use super::page;

pub const WIDTH: i32 = 320;
pub const HEIGHT: i32 = 200;

pub type Point = (i32, i32);

#[derive(Clone, PartialEq)]
pub struct Canvas(pub Vec<u8>);

impl Canvas {
    pub fn new(color: u8) -> Self {
        Canvas(vec![color; 64000])
    }

    pub fn set(&mut self, x: i32, y: i32, color: u8) {
        if (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
            self.0[(y * WIDTH + x) as usize] = color;
        }
    }

    /// Steps as LINE does, on an unbounded page.
    pub fn line(&mut self, mut a: Point, b: Point, color: u8) {
        let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
        let (sx, sy) = (
            if b.0 < a.0 { -1 } else { 1 },
            if b.1 < a.1 { -1 } else { 1 },
        );
        let mut e = dx - dy;
        loop {
            self.set(a.0, a.1, color);
            if a == b {
                return;
            }
            let twice = 2 * e;
            if twice + dy > 0 {
                e -= dy;
                a.0 += sx;
            }
            if twice - dx < 0 {
                e += dx;
                a.1 += sy;
            }
        }
    }

    pub fn poly(&mut self, points: &[Point], color: u8) {
        for (a, b) in edges(points) {
            self.line(a, b, color);
        }
    }

    /// Sets the outline and every pixel inside by the even-odd rule.
    pub fn filled_poly(&mut self, points: &[Point], color: u8) {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let crossings = edges(points).filter(|&(a, b)| {
                    let (a, b) = if a.1 > b.1 { (b, a) } else { (a, b) };
                    // The crossing at row y is right of x.
                    a.1 <= y && y < b.1 && (b.0 - a.0) * (y - a.1) > (x - a.0) * (b.1 - a.1)
                });
                if crossings.count() % 2 == 1 {
                    self.set(x, y, color);
                }
            }
        }
        self.poly(points, color);
    }

    pub fn oval(&mut self, center: Point, [rx, ry]: [i32; 2], color: u8, fill: bool) {
        let inside = |dx: i32, dy: i32| {
            let [dx, dy, rx, ry] = [dx, dy, rx, ry].map(i64::from);
            dx.abs() <= rx
                && dy.abs() <= ry
                && dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry
        };
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let mut around = [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter();
                let edge = around.any(|(x, y)| !inside(dx + x, dy + y));
                if inside(dx, dy) && (fill || edge) {
                    self.set(center.0 + dx, center.1 + dy, color);
                }
            }
        }
    }

    pub fn rect(&mut self, a: Point, b: Point, color: u8, fill: bool) {
        let (left, right) = (a.0.min(b.0), a.0.max(b.0));
        let (top, bottom) = (a.1.min(b.1), a.1.max(b.1));
        for y in top..=bottom {
            for x in left..=right {
                if fill || x == left || x == right || y == top || y == bottom {
                    self.set(x, y, color);
                }
            }
        }
    }

    /// Compares hires page 1, and that nothing past it was written.
    #[track_caller]
    pub fn check(&self, m: &mut Computer, what: impl Fn() -> String) {
        let page = page(m, 1);
        if page[..64000] == self.0[..] && page[64000..].iter().all(|&b| b == 0) {
            return;
        }
        let want = |i: usize| self.0.get(i).copied().unwrap_or(0);
        let at = (0..page.len()).find(|&i| page[i] != want(i)).unwrap();
        panic!(
            "{}: pixel ({}, {}) is {}, want {}",
            what(),
            at % 320,
            at / 320,
            page[at],
            want(at)
        );
    }
}

/// The edges of a closed polygon.
fn edges(points: &[Point]) -> impl Iterator<Item = (Point, Point)> {
    let next = points.iter().cycle().skip(1);
    points.iter().copied().zip(next.copied())
}
