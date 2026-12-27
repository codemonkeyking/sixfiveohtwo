//! Lakes & Tidewater, the railroad game examples/bin/rails.c (ADR 0168).

use std::collections::BTreeSet;

use six_computer::timer::TMR_CTL;
use six_examples::*;

/// The palette slot of the first railroad.
const ROAD: u8 = 30;
const POSTS: usize = 32 * 19;

/// What a program prints that has the game's own code, with this for its main.
fn with_the_game(body: &str) -> String {
    with_the_game_and("", body)
}

/// The same with functions of its own.
fn with_the_game_and(functions: &str, body: &str) -> String {
    let source = format!(
        "#define main game\n#include \"rails.c\"\n#undef main\n{functions}\nint main(void) {{\n{body}\nreturn 0;\n}}\n"
    );
    let w = Workshop::with_source(&source);
    w.root.copy("examples/bin/rails.c", "bin/rails.c");
    let out = w.build("").enter("./prog");
    let out = out
        .strip_prefix("./prog\n")
        .and_then(|out| out.strip_suffix("/$ "));
    out.unwrap().to_owned()
}

fn numbers(line: &str) -> Vec<usize> {
    let words = line.split_whitespace();
    words.map(|word| word.parse().unwrap()).collect()
}

/// The six neighbors of a milepost, east first and then to the south. Every other
/// line lies half a place to the right.
fn neighbors(n: usize) -> [usize; 6] {
    if !(33..POSTS - 33).contains(&n) {
        [0; 6] // under water
    } else if n & 32 == 0 {
        [n + 1, n + 33, n + 32, n - 1, n - 32, n - 31]
    } else {
        [n + 1, n + 32, n + 31, n - 1, n - 33, n - 32]
    }
}

/// The cost of the cheapest way to every milepost, 255 where none leads. `price`
/// says what a step costs, if it is allowed.
fn cheapest(starts: &[usize], price: impl Fn(usize, usize) -> Option<usize>) -> Vec<usize> {
    let mut costs = vec![255; POSTS];
    let mut open: BTreeSet<(usize, usize)> = starts.iter().map(|&n| (0, n)).collect();
    while let Some((cost, n)) = open.pop_first() {
        if costs[n] != 255 {
            continue;
        }
        costs[n] = cost;
        for m in neighbors(n) {
            open.extend(price(n, m).map(|more| (cost + more, m)));
        }
    }
    costs
}

/// The search finds what another one finds, over open land, over track of its own,
/// and around that of others.
#[test]
fn the_ways_are_the_cheapest() {
    let print = |name: &str| {
        format!("for (n = 0; n < POSTS; ++n) printf(\"%d \", {name}[n]);\nputs(\"\");\n")
    };
    let goals = [18, 23, 0, 7]; // Boston, Washington, Chicago and Louisville
    let lay: String = goals
        .iter()
        .enumerate()
        .map(|(i, city)| {
            format!(
                "who = {}; me = &roads[who]; bit = 1 << who; me->funds = 200; me->cash = 200;\n\
                 net[post[homes[who]]] |= bit; search(TO_LAY, 0, post[{city}]); trace(post[{city}]);\n\
                 printf(\"%d %d %d \", who, post[homes[who]], steps);\n\
                 for (n = 0; n < steps; ++n) printf(\"%d \", way[n]);\nputs(\"\"); lay();\n",
                i % 2
            )
        })
        .collect();
    let out = with_the_game(&format!(
        "unsigned n;\ncount = 2;\ndraw_map();\n{}{lay}{}search(TO_LAY, 0, 0);\n{}search(TO_RUN, post[23], 0);\n{}",
        print("toll"),
        "for (n = 0; n < WAYS * POSTS; ++n) printf(\"%d \", track[n]);\nputs(\"\");\n",
        print("cost"),
        print("cost")
    ));
    let lines: Vec<_> = out.lines().map(numbers).collect();
    let toll = &lines[0];
    assert!(toll.iter().filter(|&&t| t > 0).count() > 330, "{toll:?}");

    // Lay the four ways again here, and compare each with the cheapest.
    let mut owners = vec![[0; 6]; POSTS];
    let mut nets = [vec![], vec![]];
    for line in &lines[1..5] {
        let (who, home, steps) = (line[0], line[1], &line[3..]);
        assert_eq!(steps.len(), line[2]);
        nets[who].push(home);
        let price = |n: usize, m: usize| {
            let d = neighbors(n).iter().position(|&x| x == m).unwrap();
            let owner = owners[n][d];
            let shared = toll[n] == 3 || toll[m] == 3;
            if owner >> who & 1 == 1 {
                Some(0)
            } else {
                (toll[m] > 0 && (owner == 0 || shared)).then_some(toll[m])
            }
        };
        let costs = cheapest(&nets[who], price);
        // It is walked backwards from the goal, which only the game knows: try
        // every place that the railroad has as the start.
        let ends = nets[who].iter().filter_map(|&start| {
            let (mut n, mut sum) = (start, 0);
            for &d in steps {
                let m = neighbors(n)[d];
                if !(32..POSTS - 32).contains(&m) {
                    return None; // off the map
                }
                sum += price(n, m)?;
                n = m;
            }
            (costs[n] == sum && toll[n] == 3).then_some(start)
        });
        let ends: Vec<_> = ends.collect();
        assert!(!ends.is_empty(), "no cheapest way: {line:?}");
        let mut n = ends[0];
        for &d in steps {
            let m = neighbors(n)[d];
            owners[n][d] |= 1 << who;
            owners[m][(d + 3) % 6] |= 1 << who;
            nets[who].push(m);
            n = m;
        }
    }
    for (n, owners) in owners.iter().enumerate() {
        for (d, &owner) in owners.iter().enumerate() {
            assert_eq!(lines[5][d * POSTS + n], owner, "milepost {n}, way {d}");
        }
    }
    let who = 1;
    let any = cheapest(&nets[who], |n, m| {
        let d = neighbors(n).iter().position(|&x| x == m).unwrap();
        let owner = owners[n][d];
        let shared = toll[n] == 3 || toll[m] == 3;
        if owner >> who & 1 == 1 {
            Some(0)
        } else {
            (toll[m] > 0 && (owner == 0 || shared)).then_some(toll[m])
        }
    });
    assert_eq!(lines[6], any);
    let run = cheapest(&[nets[who][0]], |n, m| {
        let d = neighbors(n).iter().position(|&x| x == m).unwrap();
        (owners[n][d] >> who & 1 == 1).then_some(1)
    });
    assert_eq!(lines[7], run);
}

/// From a place that a person has chosen all pieces are new, also to one that the
/// railroad has. So a loop can be closed.
#[test]
fn a_chosen_start_closes_a_loop() {
    let print = "printf(\"%d %d %d \", price, begins, post[7]);\n\
                 for (n = 0; n < steps; ++n) printf(\"%d \", way[n]);\nputs(\"\");\n";
    let out = with_the_game(&format!(
        "unsigned n; unsigned char price;\ncount = 1;\ndraw_map();\nme = roads; bit = 1;\n\
         me->funds = me->cash = 200; net[post[0]] = 1;\n\
         for (n = 0; n < POSTS; ++n) printf(\"%d \", toll[n]);\nputs(\"\");\n\
         price = search(TO_LAY, 0, post[7]); trace(post[7]);\n{print}lay();\n\
         printf(\"%d\\n\", search(TO_LAY, 0, post[7]));\n\
         price = search(TO_JOIN, post[0], post[7]); trace(post[7]);\n{print}\
         printf(\"%d %d\\n\", lay(), 200 - me->cash);\n"
    ));
    let lines: Vec<_> = out.lines().map(numbers).collect();
    let (toll, first, second) = (&lines[0], &lines[1], &lines[3]);
    assert_eq!(lines[2], [0], "the way there is not its own");
    let mut laid = BTreeSet::new();
    for line in [first, second] {
        let (start, goal) = (line[1], line[2]);
        let old = laid.clone();
        let costs = cheapest(&[start], |n, m| {
            (toll[m] > 0 && !old.contains(&(n, m))).then_some(toll[m])
        });
        let mut n = start;
        for &d in &line[3..] {
            let m = neighbors(n)[d];
            assert!(laid.insert((n, m)) && laid.insert((m, n)), "{n} to {m}");
            n = m;
        }
        assert_eq!((n, line[0]), (goal, costs[goal]));
    }
    assert_eq!(lines[4], [1, first[0] + second[0]]);
}

/// Money and shares: a delivery that is kept or shared out, and the market.
#[test]
fn the_money_is_right() {
    let state = "printf(\"%d %d %d %d %d\\n\", roads[0].cash, roads[1].cash, prices[roads[0].price], roads[0].holds[0], roads[1].holds[0]);\n";
    let turn =
        |who: u8| format!("who = {who}; me = &roads[who]; bit = 1 << who; me->traded = 0;\n");
    let out = with_the_game(&format!(
        "count = 2;\ndraw_map();\nset_up(0);\n{state}{}printf(\"%d %d \", buy(0), buy(0));\n{state}\
         {}settle(40, 1);\n{state}settle(40, 0);\n{state}printf(\"%d \", sell(0));\n{state}\
         me->cash = 63; printf(\"%d %d \", order(), order()); printf(\"%d %d %d\\n\", me->cash, me->engine, old(&roads[1]));\n\
         me->cash = 34; printf(\"%d %d %d\\n\", order(), old(&roads[1]), old(me));\n\
         roads[1].holds[0] = 5; roads[0].holds[0] = 5; roads[0].cash = 500; printf(\"%d\\n\", buy(0));\n",
        turn(1),
        turn(0),
    ));
    let lines: Vec<_> = out.lines().map(numbers).collect();
    let want: [&[usize]; 9] = [
        &[60, 60, 10, 5, 0],
        &[1, 0, 60, 50, 10, 5, 1], // one share a turn
        &[80, 54, 12, 5, 1],       // 5 and 1 tenths of 40, and the shares gain
        &[120, 54, 10, 5, 1],      // all of it, and they lose
        &[1, 130, 54, 9, 4, 1],    // sold for 10
        &[1, 1, 9, 2, 1],          // for 20 and 34, which makes the first engine old
        &[0, 1, 0],                // 48 is too much
        &[0],                      // none is free
        &[],
    ];
    for (got, want) in lines.iter().zip(want) {
        assert_eq!(got, want);
    }
    assert_eq!(lines.len(), 8, "{out}");
}

/// Every contract is for goods that are made somewhere else, at least five
/// mileposts away, and pays more the farther that is.
#[test]
fn contracts_can_be_met() {
    let out = with_the_game(
        "unsigned n; unsigned char c;\ncount = 1;\ndraw_map();\nset_up(0);\nme = roads;\n\
         for (n = 0; n < 200; ++n) {\ndeal(me, 0);\nprintf(\"%d %d %d\", me->good[0], me->to[0], me->pays[0]);\n\
         for (c = 0; c < CITIES; ++c) if (makes(c, me->good[0])) printf(\" %d\", apart(post[c], post[me->to[0]]));\nputs(\"\");\n}\n",
    );
    let mut goods = BTreeSet::new();
    let mut cities = BTreeSet::new();
    for line in out.lines().map(numbers) {
        let least = *line[3..].iter().min().unwrap();
        let pays = 8 + least + least / 2;
        assert!(
            least >= 5 && (pays..pays + 8).contains(&line[2]),
            "{line:?}"
        );
        goods.insert(line[0]);
        cities.insert(line[1]);
    }
    assert!(
        goods.len() == 10 && cities.len() > 18,
        "{goods:?} {cities:?}"
    );
}

/// The longest texts have room: what is written on the right of a line leaves what
/// is on its left, and no message is longer than 40 characters.
#[test]
fn long_texts_have_room() {
    // Counts the characters of lines that changed since they were kept, without
    // those that were blank.
    // They are kept where the track is, because the game leaves little memory.
    let program = r#"
        static void keep(unsigned char n) { mm_fetch(track, BANKP1, (PANEL + 8 * n) * WIDTH, 2560); }
        static unsigned char lost(unsigned char n) {
            unsigned char x, y, i, sum = 0;
            unsigned at;
            memset(cost, 0, 80);
            for (y = 0; y < 8; ++y) {
                mm_fetch(open, BANKP1, (PANEL + 8 * n + y) * WIDTH, WIDTH);
                for (x = 0; x < 40; ++x) for (i = 0; i < 8; ++i) {
                    at = 8 * x + i;
                    if (track[y * WIDTH + at] != PAPER) cost[x] = 1;
                    if (track[y * WIDTH + at] != open[at]) cost[x + 40] = 1;
                }
            }
            for (x = 0; x < 40; ++x) sum += cost[x] && cost[x + 40];
            return sum;
        }"#;
    let out = with_the_game_and(
        program,
        "unsigned char i, n;\ncount = 1; me = roads; bit = 1;\ndraw_map();\nset_up(1);\nBANKSEL = BANKP1;\n\
         for (i = 0; i < HANDS; ++i) { me->good[i] = TOBACCO; me->to[i] = 2; me->pays[i] = 50; }\n\
         for (n = 0; n < HANDS; ++n) {\nme->load[0] = me->load[1] = NONE; show_hands(); keep(n);\n\
         me->load[0] = me->load[1] = TOBACCO; show_hands(); printf(\"%d \", lost(n));\n}\n\
         me->cash = 199; turn = 60; me->engine = 2; newest = 4;\n\
         printf(\"%d \", strlen(names[0]) + 5 + (head(), strlen(text)));\n\
         engine_text(); printf(\"%d \", strlen(text));\n\
         load_text(TIMBER, 2); printf(\"%d\\n\", strlen(text));\n",
    );
    let got = numbers(out.trim());
    assert_eq!(got[..3], [0; 3], "loads cover a contract");
    // The title has a blank between its two parts.
    assert!(got[3] < 40, "{got:?}");
    assert!(got[4..].iter().all(|&n| n <= 40), "{got:?}");
}

/// The track of each railroad on the clean page.
fn track(s: &Show) -> [usize; 4] {
    let map = &s.page_2()[10 * 320..160 * 320];
    [0, 1, 2, 3].map(|i| map.iter().filter(|&&b| b == ROAD + i).count())
}

/// Computers play a game to its end by themselves, and another one the next minute.
#[test]
fn computers_play_to_the_end() {
    let image = image(&bin("rails.c"));
    let mut ends = Vec::new();
    for seconds in [0, 60] {
        let mut s = Show::with_args(&image, after(seconds), Disc::default(), "0 4");
        s.ready();
        let start = s.cycles();
        let mut last = start;
        while s.frame() {
            let ticks = (s.cycles() - last) / JIFFY;
            assert!(ticks < 600, "nothing is shown for {ticks} ticks");
            last = s.cycles();
        }
        let minutes = (s.cycles() - start) / HZ / 60;
        assert!((1..30).contains(&minutes), "{minutes} minutes");
        assert_eq!((s.load(TMR_CTL), s.memory(0x28)), (0, 0));
        assert_eq!(s.ears.borrow().notes.on, [false; 3]);
        let laid = track(&s);
        assert!(laid.iter().all(|&n| n > 100), "{laid:?}");
        ends.push(laid);
    }
    assert_ne!(ends[0], ends[1]);
}

/// The slot of the keys that can be used.
const KEYS: u8 = 34;

/// How many pixels of a line of the panel show keys.
fn keys(s: &Show, line: usize) -> usize {
    let row = (160 + 8 * line) * 320;
    let line = &s.page()[row..row + 8 * 320];
    line.iter().filter(|&&b| b == KEYS).count()
}

/// Presses a key and lets the game answer it.
fn enter(s: &mut Show, key: u8) {
    s.press(key);
    let end = s.cycles() + 200 * JIFFY;
    while s.cycles() < end && s.frame() {}
}

#[test]
fn a_person_lays_track_and_runs() {
    let mut s = Show::with_args(&image(&bin("rails.c")), EVENING, Disc::default(), "1 1");
    s.ready();
    enter(&mut s, 0); // the first picture
    assert_eq!(track(&s), [0; 4]);
    let (map, first) = (s.page_2().to_vec(), s.page().to_vec());
    // Two cities on, and see what the way there costs. No is an answer.
    for key in *b"\t\tbn" {
        enter(&mut s, key);
    }
    assert!(s.page_2() == map, "track is there that nobody ordered");
    enter(&mut s, b'b');
    enter(&mut s, b'y');
    let laid = track(&s);
    assert!(laid[0] > 50 && laid[1] == 0, "{laid:?}");
    let before = s.page().to_vec();
    enter(&mut s, b'm');
    assert!(s.page() != before && s.page() != first);
    let chuffs = s.ears.borrow().notes.notes[2].len();
    assert!(chuffs > 3, "the engine chuffs {chuffs} times");
    // The computer has its turn, and the person quits in the next.
    enter(&mut s, b'e');
    for _ in 0..10 {
        enter(&mut s, 0);
    }
    assert!(track(&s)[1] > 0, "the computer has laid nothing");
    enter(&mut s, b'q');
    enter(&mut s, b'y');
    assert!(!s.frame(), "the game goes on");
    assert_eq!((s.load(TMR_CTL), s.memory(0x27), s.memory(0x28)), (0, 0, 0));
}

/// A person chooses where track starts, goes on from its end, and comes back.
#[test]
fn a_person_closes_a_loop() {
    const LEFT: u8 = 0x08;
    const DOWN: u8 = 0x0e;
    const RIGHT: u8 = 0x15;
    let mut s = Show::with_args(&image(&bin("rails.c")), EVENING, Disc::default(), "1 0");
    s.ready();
    enter(&mut s, 0);
    let home = keys(&s, 4);
    for key in [DOWN, DOWN, RIGHT] {
        enter(&mut s, key);
    }
    // Build can be used here, but not Move or From.
    assert_ne!(keys(&s, 4), home);
    enter(&mut s, b'b');
    assert!(keys(&s, 4) > 0, "nothing shows that y and n are keys");
    enter(&mut s, b'y');
    let there = track(&s)[0];
    assert!(there > 0);
    // It has this place, so there is nothing to build, until it chooses a start.
    enter(&mut s, b'b');
    enter(&mut s, b'y');
    assert_eq!(track(&s)[0], there);
    enter(&mut s, b'f');
    for key in [RIGHT, RIGHT, b'b', b'y'] {
        enter(&mut s, key);
    }
    let beyond = track(&s)[0];
    assert!(beyond > there);
    // On from there, and back to where the first track ended.
    for key in [LEFT, LEFT, b'b', b'y'] {
        enter(&mut s, key);
    }
    assert!(track(&s)[0] > beyond, "the loop is open");
}
