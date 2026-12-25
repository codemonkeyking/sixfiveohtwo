//! The scene of examples/bin/xmas.c: the curtain, the greeting, the tree and
//! its lights, the mountains and the sky.

mod common;

use std::collections::{HashMap, HashSet};
use std::f64::consts::{PI, TAU};

use common::*;
use go65_cpu::Stop;
use go65_examples::*;

#[test]
fn the_scene_is_set_behind_the_curtain() {
    let mut s = Show::new("xmas.c");
    while s.result.stop == Stop::Halt {
        s.step();
    }
    assert_eq!((s.result.stop, s.memory(0x28)), (Stop::Brk, 1));
    assert!(
        s.cycles() - s.start <= HZ,
        "{} cycles to the first frame",
        s.cycles() - s.start
    );
    assert!(s.page().iter().all(|&v| is_curtain(v)));
    s.ready();
    assert!(s.cycles() - s.start <= 6 * HZ);
    open(&mut s);
    let page = s.page();
    let (star, _, star_middle) = place(page, STAR);
    let (tree_top, tree_bottom, _) = place(page, GREEN);
    let (_, edge_bottom, tree_middle) = place(page, EDGE);
    assert!(star < tree_top && place(page, TRUNK).0 > tree_bottom);
    assert_eq!((star_middle, tree_middle), (160, 160));
    // The locomotive and its tender are on the page, and the cars are not.
    for (row, picture) in band(page).chunks(320).zip(band(s.page_2()).chunks(320)) {
        assert!(row[TRAIN_START..] == picture[..320 - TRAIN_START]);
    }
    assert_eq!(runs(page, 178, RED, 10).len(), 1);
    assert_eq!(runs(page, 186, WOOD, 1).len(), 0);
    let lights = areas(page, |_, _| true, is_light).len();
    assert!(lights >= 12, "{lights} lights");
    // A tier ends where the outline steps in.
    let of_tree = |v: &&u8| is_green(**v) || is_light(**v) || is_decor(**v) || **v == BLACK;
    let widths = rows(page, tree_top, edge_bottom).chunks(320);
    let widths: Vec<_> = widths
        .map(|row| row.iter().filter(of_tree).count())
        .collect();
    let tiers = 1 + widths.windows(2).filter(|w| w[1] + 10 < w[0]).count();
    assert!(tiers >= 3, "{tiers} tiers");
}

/// The column of the train's picture at the first frame.
const TRAIN_START: usize = 214;

/// Reads a centered line of the hires font back from the page.
fn read_line(s: &Show, top: usize, length: usize) -> String {
    let (page, font) = (s.page(), &s.m.cpu.bus.text()[0xf800..]);
    let left = (320 - 8 * length) / 2;
    let character = |i: usize| {
        let row = |y: usize| {
            let from = (top + y) * 320 + left + 8 * i;
            page[from..from + 8]
                .iter()
                .fold(0, |bits, &v| bits << 1 | u8::from(v != page[0]))
        };
        let glyph: Vec<u8> = (0..8).map(row).collect();
        let c = (0..95).find(|c| font[8 * c..8 * c + 8] == glyph[..]);
        c.map_or('?', |c| char::from(c as u8 + b' '))
    };
    (0..length).map(character).collect()
}

#[test]
fn it_greets_above_the_star() {
    let s = opened();
    let (star, _, _) = place(s.page(), STAR);
    for (top, text) in [
        (2, "Merry Christmas and Happy New Year,"),
        (12, "Great Northern JJ"),
    ] {
        assert_eq!(read_line(&s, top, text.len()), text);
        assert!(top + 8 <= star);
    }
}

/// The curtain rises straight up as the train is about to start, with its
/// fringe along its lower edge.
#[test]
fn the_curtain_rises() {
    let mut s = Show::new("xmas.c");
    s.ready();
    let first = s.cycles();
    // The number of rows down to the lowest with any of it.
    let low = |page: &[u8]| {
        page.iter()
            .rposition(|&v| is_curtain(v))
            .map_or(0, |i| i / 320 + 1)
    };
    let (mut last, mut began, mut gold) = (low(s.page()), None, 0);
    let up = loop {
        s.frames(1);
        let at = (s.cycles() - first) as f64 / HZ as f64;
        let now = low(s.page());
        assert!(
            at <= 8.0 && now <= last,
            "{at:.1} s: from row {last} to {now}"
        );
        assert!(
            last - now <= 6 || last == 200,
            "{at:.1} s: from row {last} to {now}"
        );
        if now < 200 {
            began.get_or_insert(at);
        }
        if now == 0 {
            break at;
        }
        if (12..200).contains(&now) {
            let row = rows(s.page(), now - 1, now - 1);
            gold += row.iter().filter(|&&v| v >= CLOTH + 6).count();
        }
        last = now;
    };
    let began = began.unwrap();
    assert!(
        (0.5..=2.5).contains(&began) && up - began >= 2.0 && up <= 6.0,
        "{began} to {up} s"
    );
    assert!(gold >= 500, "{gold} pixels of gold");
}

#[test]
fn the_lights_blink_by_palette() {
    let mut s = opened();
    let page = s.page().to_vec();
    let colors =
        |s: &Show| [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15].map(|i| s.color(i));
    let text = colors(&s);
    let mut history = Vec::new();
    for _ in 0..61 {
        history.push([0, 1, 2, 3].map(|group| s.level(LIGHT + group)));
        s.frames(1);
    }
    let top = [0, 1, 2, 3].map(|g| history.iter().map(|levels| levels[g]).max().unwrap());
    let blinks = |g: usize| history.iter().any(|levels| levels[g] < top[g]);
    assert!((0..4).all(blinks), "{history:?}");
    // One is at its brightest while the next is not.
    let mixed = |levels: &[u32; 4]| {
        (0..4).any(|g| levels[g] == top[g] && levels[(g + 1) % 4] < top[(g + 1) % 4])
    };
    assert!(history.iter().any(mixed), "all groups change together");
    assert_eq!(difference(&page, s.page()), None);
    assert_eq!(colors(&s), text);
}

/// The tree wears a garland and tinsel on every tier and balls in three colors,
/// all on the tree.
#[test]
fn the_tree_is_decorated() {
    let s = opened();
    let page = s.page();
    // Half the width of the tree in a row.
    let half = |y: usize| {
        let tiers = [(100, 150, 22), (64, 112, 10), (40, 76, 2)];
        let widths = tiers
            .iter()
            .filter(|(top, bottom, _)| (*top..=*bottom).contains(&y));
        widths.map(|(top, _, wide)| wide + (y - top) * 5 / 8).max()
    };
    let mut balls = [0; 3];
    for (i, &v) in page.iter().enumerate().filter(|(_, v)| is_decor(**v)) {
        let (x, y) = (i % 320, i / 320);
        assert!(
            half(y).is_some_and(|h| x.abs_diff(160) <= h),
            "{x},{y} is not on the tree"
        );
        // The pixel at its hook.
        if v >= BALL && (v - BALL) % 16 == 4 {
            balls[usize::from(v - BALL) / 16] += 1;
        }
    }
    assert!(
        balls.iter().sum::<u32>() >= 8 && !balls.contains(&0),
        "{balls:?}"
    );
    let is_bead = |v: u8| v & !1 == BEADS;
    // Rows that only one tier has.
    for (top, bottom) in [(40, 63), (77, 99), (113, 150)] {
        for side in [-1, 1] {
            let edge = |y: usize| (160 + side * half(y).unwrap() as isize) as usize;
            let bead = (top..=bottom).any(|y| is_bead(page[y * 320 + edge(y)]));
            assert!(bead, "no garland from side to side in rows {top}-{bottom}");
        }
    }
    for bottom in [76, 112, 150] {
        let tinsel = rows(page, bottom - 4, bottom)
            .iter()
            .filter(|&&v| v & !1 == BEADS + 2);
        assert!(tinsel.count() >= 10, "above row {bottom}");
    }
}

/// The lights are small, longer than they are wide, whole, and hang at
/// different angles.
#[test]
fn the_lights_hang_from_a_string() {
    let s = opened();
    let lights = areas(s.page(), |a, b| a == b, is_light);
    assert_eq!(lights.len(), 20);
    let mut angles = HashSet::new();
    for light in &lights {
        let n = light.len() as f64;
        assert!((8..=14).contains(&light.len()), "{light:?}");
        let points = || light.iter().map(|i| ((i % 320) as f64, (i / 320) as f64));
        let mean = points().fold((0.0, 0.0), |(x, y), p| (x + p.0 / n, y + p.1 / n));
        let (mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0);
        for (x, y) in points() {
            let (dx, dy) = (x - mean.0, y - mean.1);
            (xx, yy, xy) = (xx + dx * dx, yy + dy * dy, xy + dx * dy);
        }
        // The axes of its shape.
        let d = (xx - yy).hypot(2.0 * xy);
        assert!(
            xx + yy + d >= 1.8 * (xx + yy - d),
            "a round light at {mean:?}"
        );
        angles.insert(((2.0 * xy).atan2(xx - yy) * 90.0 / PI).round() as i32);
    }
    assert!(angles.len() >= 5, "{angles:?}");
}

/// The boughs have two more greens, a light one and a dark one, in every part
/// of the tree, in patches that are neither single dots nor whole rows.
#[test]
fn the_boughs_have_three_greens() {
    let s = opened();
    let page = s.page();
    for from in (45..145).step_by(20) {
        let part = rows(page, from, from + 19);
        let count = |slot| part.iter().filter(|&&v| v == slot).count();
        let total = count(GREEN) + count(TIP) + count(DEEP);
        for slot in [TIP, DEEP] {
            let share = count(slot) * 100 / total;
            assert!(
                (10..=40).contains(&share),
                "rows from {from}: {share}% of green {slot}"
            );
            for y in from..from + 20 {
                let long = runs(page, y, slot, 16);
                assert_eq!(long, [], "row {y}: green {slot}");
            }
        }
        assert!(count(GREEN) * 100 / total >= 35, "rows from {from}");
    }
}

/// Mt. St. Helens stands left of the tree, wide and flat with a crater, and Mt.
/// Hood right of it, with a sharp peak. Both have snow on top and rock below.
#[test]
fn there_are_mountains() {
    let s = opened();
    let page = s.page();
    let mountain = |x: usize, y: usize| (ROCK..ROCK + 3).contains(&page[y * 320 + x]);
    for (name, columns, wide, crater) in [
        ("Mt. St. Helens", 0..120, 16..=40, true),
        ("Mt. Hood", 200..320, 1..=14, false),
    ] {
        let places = (0..154).flat_map(|y| columns.clone().map(move |x| (x, y)));
        let places: Vec<_> = places.filter(|&(x, y)| mountain(x, y)).collect();
        let top = places[0].1;
        assert!(
            (102..=125).contains(&top),
            "{name}: its top is at row {top}"
        );
        let (rock, snow): (Vec<_>, Vec<_>) =
            places.iter().partition(|(x, y)| page[y * 320 + x] == ROCK);
        let height =
            |part: &[&(usize, usize)]| part.iter().map(|p| p.1).sum::<usize>() / part.len();
        assert!(snow.len() >= 300 && rock.len() >= 300, "{name}");
        let (snow, rock): (Vec<_>, Vec<_>) = (snow.iter().collect(), rock.iter().collect());
        assert!(height(&snow) < height(&rock), "{name}");
        // The top five rows.
        let mut ridge = columns.clone().filter(|&x| mountain(x, top + 4));
        let first = ridge.next().unwrap();
        let last = ridge.next_back().unwrap_or(first);
        assert!(
            wide.contains(&(last - first + 1)),
            "{name}: columns {first} to {last}"
        );
        let gaps = (first..=last).filter(|&x| !mountain(x, top + 1)).count();
        if crater {
            assert!(mountain(first + 4, top) && gaps > 4, "{name} has no crater");
        }
    }
}

/// The garland, the tinsel and the star change color, not pixels.
#[test]
fn the_decorations_glitter() {
    let mut s = opened();
    let page = s.page().to_vec();
    let slots = [BEADS, BEADS + 1, BEADS + 2, BEADS + 3, STAR];
    let mut seen = slots.map(|_| HashSet::new());
    for _ in 0..61 {
        for (slot, seen) in slots.iter().zip(&mut seen) {
            seen.insert(s.color(*slot));
        }
        s.frames(1);
        assert_eq!(difference(&page, s.page()), None);
    }
    assert!(seen.iter().all(|colors| colors.len() >= 2), "{seen:?}");
}

/// Shooting stars cross the sky on both sides of the tree, a streak at a time,
/// down and to the left, and leave the sky as it was.
#[test]
fn shooting_stars_cross_the_sky() {
    let mut s = opened();
    let first = s.page().to_vec();
    let mut streaks: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut flying = false;
    for f in 0..60 * 60 {
        s.frames(1);
        let page = s.page();
        assert_eq!(difference(&first, page), None, "frame {f}");
        let lit = (0..BAND_TOP * 320).filter(|&i| is_meteor(page[i]));
        let head = lit.fold(None, |head: Option<(usize, usize)>, i| {
            let (x, y) = head.unwrap_or((320, 0));
            Some((x.min(i % 320), y.max(i / 320)))
        });
        if let Some(head) = head {
            if !flying {
                streaks.push(Vec::new());
            }
            streaks.last_mut().unwrap().push(head);
        }
        flying = head.is_some();
    }
    assert!(
        (8..=30).contains(&streaks.len()),
        "{} in a minute",
        streaks.len()
    );
    streaks.pop(); // it may still fly
    for streak in &streaks {
        assert!(
            streak.is_sorted_by(|a, b| b.0 <= a.0 && b.1 >= a.1),
            "{streak:?}"
        );
        let (from, to) = (streak[0], streak[streak.len() - 1]);
        assert!(
            from.0 - to.0 >= 30 && to.1 - from.1 >= 10 && streak.len() <= 60,
            "{streak:?}"
        );
    }
    let left = streaks.iter().filter(|streak| streak[0].0 < 160).count();
    assert!(
        left > 0 && left < streaks.len(),
        "{left} of {} on the left",
        streaks.len()
    );
}

/// The scene looks north from Portland: the stars go round the pole, which is
/// at the star on the tree, to the left, and behind whatever is in front.
#[test]
fn the_stars_go_round_the_pole() {
    const MINUTES: u32 = 2; // most of the stars are still in view then
    let mut s = opened();
    let sky = rows(s.page_2(), 0, 153).to_vec();
    let stars = |s: &Show| -> Vec<(f64, f64)> {
        let night = rows(s.page_2(), 0, 153)
            .iter()
            .enumerate()
            .filter(|(_, v)| **v == NIGHT);
        night
            .map(|(i, _)| ((i % 320) as f64, (i / 320) as f64))
            .collect()
    };
    let first = stars(&s);
    assert!((12..=40).contains(&first.len()), "{} stars", first.len());
    for f in 0..60 * 60 * MINUTES {
        s.frames(1);
        let among = f % 60 == 0 && rows(s.page(), 0, 20).contains(&NIGHT);
        assert!(!among, "second {}: a star among the letters", f / 60);
    }
    let now = stars(&s);
    // How many stars of the first frame are where a turn takes them, of those
    // that stay in the open sky.
    let fits = |angle: f64| {
        let (sin, cos) = angle.sin_cos();
        let turned = first.iter().map(|(x, y)| (x - 160.0, y - 32.0));
        let turned = turned.map(|(x, y)| (160.0 + x * cos + y * sin, 32.0 + y * cos - x * sin));
        let clear = |&(x, y): &(f64, f64)| {
            let inside = (2.0..=317.0).contains(&x) && (24.0..=151.0).contains(&y);
            let near = |oy: isize, ox: isize| {
                sky.get(((y as isize + oy) * 320 + x as isize + ox) as usize)
            };
            let open = |v: Option<&u8>| v.is_none_or(|v| [SKY, NIGHT].contains(v));
            inside && (-3..=3).all(|oy| (-3..=3).all(|ox| open(near(oy, ox))))
        };
        let expected: Vec<_> = turned.filter(clear).collect();
        let hit = |at: &&(f64, f64)| now.iter().any(|n| (n.0 - at.0).hypot(n.1 - at.1) < 2.5);
        (expected.iter().filter(hit).count(), expected.len())
    };
    let (mut best, mut of, mut turn) = (0, 1, 0.0);
    for step in 0..628 {
        let angle = f64::from(step) * 0.01 - PI;
        let (hit, all) = fits(angle);
        if all >= 6 && hit * of > best * all {
            (best, of, turn) = (hit, all, angle);
        }
    }
    let round = TAU / turn * f64::from(MINUTES);
    assert!(
        best >= of * 9 / 10 && (30.0..=45.0).contains(&round),
        "{best} of {of}, {round} min"
    );
}

/// The Christmas star has a white middle in a glow that swells and fades.
#[test]
fn the_christmas_star_shines() {
    let mut s = opened();
    let (top, bottom, middle) = place(s.page(), SHINE + 2); // the rays
    let (core_top, core_bottom, core_middle) = place(s.page(), SHINE + 3);
    assert_eq!(middle, core_middle);
    assert!(core_top > top && core_bottom < bottom && bottom - top >= 40);
    let row = (core_top + core_bottom) / 2;
    assert!(
        top >= 20 && row <= place(s.page(), GREEN).0 + 30,
        "row {row}"
    );
    assert_eq!(s.page()[row * 320 + middle], SHINE + 3);
    let sky = s.level(SKY);
    let mut glows = vec![s.level(SHINE + 1)];
    for _ in 0..60 * 6 {
        s.frames(1);
        let [outer, glow, _, core] = [0, 1, 2, 3].map(|i| s.level(SHINE + i));
        assert!(
            core >= 740 && sky < outer && outer < glow,
            "{outer} {glow} {core}"
        );
        glows.push(glow);
    }
    let range = glows.iter().max().unwrap() - glows.iter().min().unwrap();
    let changes = glows.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(
        range >= 60 && changes >= 12,
        "by {range} in {changes} changes"
    );
}

/// Smoke is gray, darker the higher it is, and cut off at the edges.
#[test]
fn smoke_turns_gray() {
    let mut s = opened();
    for gray in 0..GRAYS {
        for shade in 1..4 {
            let slot = SMOKE + 16 * gray + shade;
            let [r, g, b, _] = s.color(slot);
            assert!(
                r.max(g).max(b) - r.min(g).min(b) <= 16,
                "slot {slot} is not gray"
            );
            assert!(
                gray == 0 || s.level(slot) < s.level(slot - 16),
                "slot {slot} is not darker"
            );
        }
    }
    assert!(s.level(SMOKE + 2) >= 600);
    s.frames(60 * 75);
    let (mut trails, mut left, mut right) = (0, false, false);
    let mut used = HashSet::new();
    for f in 0..60 * 40 {
        s.frames(1);
        let mut rows: HashMap<u8, Vec<usize>> = HashMap::new();
        let (mut low, mut high) = (320, 0);
        for (i, &v) in s.page().iter().enumerate().filter(|(_, v)| is_smoke(**v)) {
            assert!(
                (102..BAND_TOP).contains(&(i / 320)),
                "frame {f}: smoke in row {}",
                i / 320
            );
            rows.entry((v - SMOKE) / 16).or_default().push(i / 320);
            (low, high) = (low.min(i % 320), high.max(i % 320));
        }
        if rows.is_empty() {
            continue;
        }
        used.extend(rows.keys().copied());
        (left, right) = (left || low == 0, right || high == 319);
        assert!(
            high - low <= 90,
            "frame {f}: smoke from column {low} to {high}"
        );
        if low < 100 || high > 220 {
            continue;
        }
        let height = |gray| {
            let rows: &Vec<usize> = rows.get(&gray)?;
            Some(rows.iter().sum::<usize>() / rows.len())
        };
        let heights: Vec<_> = (0..GRAYS).filter_map(height).collect();
        assert!(
            heights.len() >= 3 && heights.is_sorted_by(|a, b| a > b),
            "{f}: {heights:?}"
        );
        trails += 1;
    }
    assert_eq!(used.len(), usize::from(GRAYS));
    assert!(
        trails >= 60 && left && right,
        "{trails} frames with a trail, {left} {right}"
    );
}
