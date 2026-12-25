//! The icon of the window: a glowing 65 over the horizon of the startup
//! screen (ADR 0149). It is drawn for the size that is asked for.
//!
//! Places and lengths are parts of the tile's side, with 0,0 at the top left.

type Color = [f32; 3];
type Point = (f32, f32);

const GROUND: Color = [6.0, 10.0, 19.0];
const CYAN: Color = [44.0, 230.0, 242.0];
const ORANGE: Color = [255.0, 154.0, 60.0];

/// The radius of the tile's corners.
const CORNER: f32 = 0.225;
const HORIZON: f32 = 0.69;
/// Half the width of a stroke, of the horizon and of a line of the grid.
const STROKE: f32 = 0.041;
const LINE: f32 = 0.011;
const THIN: f32 = 0.003;
/// How far the glow reaches.
const GLOW: f32 = 0.1;
/// The smallest icon with a grid, in pixels.
const GRID_FROM: usize = 64;
/// The lines across the grid, as parts of the way from the horizon down.
const ACROSS: [f32; 4] = [0.12, 0.3, 0.54, 0.84];

/// The strokes of the characters, from corner to corner.
const SIX: [Point; 11] = [
    (0.43, 0.2),
    (0.22, 0.2),
    (0.18, 0.24),
    (0.18, 0.52),
    (0.22, 0.56),
    (0.39, 0.56),
    (0.43, 0.52),
    (0.43, 0.42),
    (0.39, 0.38),
    (0.22, 0.38),
    (0.18, 0.42),
];
const FIVE: [Point; 8] = [
    (0.82, 0.2),
    (0.57, 0.2),
    (0.57, 0.38),
    (0.78, 0.38),
    (0.82, 0.42),
    (0.82, 0.52),
    (0.78, 0.56),
    (0.57, 0.56),
];

/// Draws the icon: `size` rows of `size` pixels, each red, green, blue and
/// alpha. `margin` is the part of the size that stays free on each side.
pub fn icon(size: usize, margin: f32) -> Vec<u8> {
    let side = size as f32 * (1.0 - 2.0 * margin);
    let place = |at: usize| (at as f32 + 0.5 - size as f32 * margin) / side;
    let mut out = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let at = (place(x), place(y));
            let color = color(at, side, size >= GRID_FROM);
            out.extend(color.map(|channel| channel.round() as u8));
            out.push((coverage(outside(at), side) * 255.0).round() as u8);
        }
    }
    out
}

/// The color at a place of a tile that is `side` pixels wide.
fn color(at: Point, side: f32, grid: bool) -> Color {
    let (x, y) = at;
    let mut color = GROUND;
    let depth = (y - HORIZON) / (1.0 - HORIZON);
    if depth > 0.0 {
        color = mix(color, CYAN, depth * 0.2);
        if grid {
            let gap = 0.07 + 0.2 * depth;
            let ray = (x - 0.5) / gap;
            let ray = (ray - ray.round()).abs() * gap;
            let across = ACROSS.map(|line| (depth - line).abs() * (1.0 - HORIZON));
            let line = across.into_iter().fold(ray, f32::min);
            color = mix(color, CYAN, 0.45 * coverage(line - THIN, side));
        }
    }
    // The line covers a whole row of pixels in the smallest icon too.
    let line = (y - HORIZON).abs() - LINE.max(1.0 / side);
    color = mix(color, ORANGE, 0.35 * glow(line, GLOW / 2.0));
    color = mix(color, ORANGE, coverage(line, side));
    let stroke = path(at, &SIX).min(path(at, &FIVE)) - STROKE;
    color = mix(color, CYAN, 0.5 * glow(stroke, GLOW));
    mix(color, CYAN, coverage(stroke, side))
}

/// How much of a pixel is inside an edge that is `distance` away. It is
/// negative inside.
fn coverage(distance: f32, side: f32) -> f32 {
    (0.5 - distance * side).clamp(0.0, 1.0)
}

/// From 1 at the edge to 0 where the glow ends.
fn glow(distance: f32, reach: f32) -> f32 {
    (1.0 - distance / reach).clamp(0.0, 1.0).powi(2)
}

fn mix(from: Color, to: Color, part: f32) -> Color {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * part)
}

/// The distance to the edge of the tile.
fn outside((x, y): Point) -> f32 {
    let beyond = |at: f32| (at - 0.5).abs() - 0.5 + CORNER;
    let (x, y) = (beyond(x), beyond(y));
    x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - CORNER
}

/// The distance to the nearest stroke of a character.
fn path(at: Point, points: &[Point]) -> f32 {
    let strokes = points.windows(2).map(|ends| stroke(at, ends[0], ends[1]));
    strokes.fold(f32::INFINITY, f32::min)
}

fn stroke((x, y): Point, (ax, ay): Point, (bx, by): Point) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let along = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy);
    let along = along.clamp(0.0, 1.0);
    (x - ax - along * dx).hypot(y - ay - along * dy)
}
