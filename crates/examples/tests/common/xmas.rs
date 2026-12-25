//! What xmas.c draws: its palette slots and where things are on the page.

use go65_examples::Show;

pub const SKY: u8 = 16;
pub const SNOW: u8 = 17;
pub const GREEN: u8 = 18;
pub const EDGE: u8 = 19;
pub const TRUNK: u8 = 20;
/// The light green of the boughs.
pub const TIP: u8 = 21;
/// And the next two.
pub const GIFT: u8 = 22;
pub const WHITE: u8 = 26;
pub const BLACK: u8 = 27;
pub const IRON: u8 = 28;
pub const RED: u8 = 29;
/// The dark green of the boughs.
pub const DEEP: u8 = 30;
pub const WOOD: u8 = 31;
/// And the next three.
pub const LIGHT: u8 = 32;
/// Head to tail, with the next three.
pub const METEOR: u8 = 36;
/// The Christmas star, outer glow to middle, with the next three.
pub const SHINE: u8 = 40;
/// The garland's two, then the tinsel's two.
pub const BEADS: u8 = 44;
/// Three palette rows of ornaments.
pub const BALL: u8 = 48;
/// The middle color of palette row 6.
pub const STAR: u8 = 98;
/// The driver rods.
pub const STEEL: u8 = 100;
/// The stars in the sky.
pub const NIGHT: u8 = 101;
/// The mountains, then their snow in the light and in the shade.
pub const ROCK: u8 = 102;
/// Five palette rows, young to old.
pub const SMOKE: u8 = 112;
/// Reindeer, then Rudolph's and the sleigh's palette rows.
pub const DEER: u8 = 192;
/// The curtain's palette row.
pub const CLOTH: u8 = 240;

pub const GRAYS: u8 = 5;

pub fn is_curtain(v: u8) -> bool {
    (CLOTH + 1..CLOTH + 8).contains(&v)
}

pub fn is_meteor(v: u8) -> bool {
    (METEOR..METEOR + 4).contains(&v)
}

pub fn is_smoke(v: u8) -> bool {
    (SMOKE..SMOKE + 16 * GRAYS).contains(&v)
}

pub fn is_santa(v: u8) -> bool {
    (DEER..DEER + 48).contains(&v)
}

pub fn is_light(v: u8) -> bool {
    (LIGHT..LIGHT + 4).contains(&v)
}

pub fn is_green(v: u8) -> bool {
    matches!(v, GREEN | EDGE | TIP | DEEP)
}

/// Garland, tinsel or an ornament.
pub fn is_decor(v: u8) -> bool {
    (BEADS..BEADS + 4).contains(&v) || (BALL..BALL + 48).contains(&v)
}

/// The rows the train drives through. Nothing but smoke may change elsewhere.
pub const BAND_TOP: usize = 158;
pub const BAND_BOTTOM: usize = 195;
/// The columns of the train's picture on page 2.
pub const TRAIN_WIDE: usize = 292;

/// The rows from one to another of a page.
pub fn rows(page: &[u8], top: usize, bottom: usize) -> &[u8] {
    &page[top * 320..(bottom + 1) * 320]
}

pub fn band(page: &[u8]) -> &[u8] {
    rows(page, BAND_TOP, BAND_BOTTOM)
}

/// The first and last row with a slot, and its middle column.
#[track_caller]
pub fn place(page: &[u8], slot: u8) -> (usize, usize, usize) {
    let found = || (0..page.len()).filter(|&i| page[i] == slot);
    let top = found()
        .next()
        .unwrap_or_else(|| panic!("slot {slot} is not on the page"))
        / 320;
    let columns = || found().map(|i| i % 320);
    let middle = (columns().min().unwrap() + columns().max().unwrap()) / 2;
    (top, found().next_back().unwrap() / 320, middle)
}

/// The first and last column of each stretch of a slot in a row that is at
/// least `wide` columns.
pub fn runs(page: &[u8], y: usize, slot: u8, wide: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    for part in rows(page, y, y).chunk_by(|a, b| (*a == slot) == (*b == slot)) {
        if part[0] == slot && part.len() >= wide {
            out.push((from, from + part.len() - 1));
        }
        from += part.len();
    }
    out
}

/// Takes the separate areas of what `same` holds together out of a page.
pub fn areas(
    page: &[u8],
    same: impl Fn(u8, u8) -> bool,
    wanted: fn(u8) -> bool,
) -> Vec<Vec<usize>> {
    let mut page = page.to_vec();
    let mut out = Vec::new();
    for start in 0..page.len() {
        let slot = page[start];
        if !wanted(slot) {
            continue;
        }
        let (mut area, mut todo) = (Vec::new(), vec![start]);
        while let Some(at) = todo.pop() {
            if page.get(at).is_some_and(|&v| wanted(v) && same(slot, v)) {
                page[at] = 0;
                area.push(at);
                todo.extend([at.wrapping_sub(1), at + 1, at.wrapping_sub(320), at + 320]);
            }
        }
        out.push(area);
    }
    out
}

/// The first pixel outside the train's rows that changed, other than where
/// smoke or Santa is or was, or a shooting star is in the open sky.
pub fn difference(before: &[u8], after: &[u8]) -> Option<String> {
    let sky = |v| v == SKY || v == NIGHT;
    let changed = |i: usize| {
        let (a, b) = (before[i], after[i]);
        let train = (BAND_TOP..=BAND_BOTTOM).contains(&(i / 320));
        let moving = [a, b].into_iter().any(|v| is_santa(v) || is_smoke(v));
        a != b && !train && !moving && !(sky(a) && (sky(b) || is_meteor(b)))
    };
    let i = (0..before.len()).find(|&i| changed(i))?;
    Some(format!(
        "{},{} went from {} to {}",
        i % 320,
        i / 320,
        before[i],
        after[i]
    ))
}

/// Runs until the curtain is up.
pub fn open(s: &mut Show) {
    s.ready();
    for _ in 0..60 * 6 {
        if !s.page().iter().any(|&v| is_curtain(v)) {
            return;
        }
        s.frames(1);
    }
    panic!("the curtain is not up after 6 s");
}

/// The show with the curtain up.
pub fn opened() -> Show {
    let mut s = Show::new("xmas.c");
    open(&mut s);
    s
}

/// Runs until the whole train is on the page, well inside both edges.
pub fn arrive(s: &mut Show) {
    for _ in 0..60 * 90 {
        let lines = band(s.page()).chunks(320).zip(band(s.page_2()).chunks(320));
        let mut lines = lines.map(|(row, picture)| (&row[14..], &picture[..TRAIN_WIDE]));
        if lines.all(|(row, picture)| row.starts_with(picture)) {
            return;
        }
        s.frames(1);
    }
    panic!("the train did not arrive in 90 s");
}
