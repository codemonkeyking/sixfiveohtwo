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
        "#define main game\n#include \"rails.c\"\n#undef main\n#pragma paged\n{functions}\nstatic void probe(void) {{\n{body}\n}}\n#pragma resident\nint main(void) {{ probe(); return 0; }}\n"
    );
    let w = Workshop::with_source(&source);
    w.root.copy("examples/bin/rails.c", "bin/rails.c");
    let all = w.build("").enter("./prog");
    let out = all
        .strip_prefix("./prog\n")
        .and_then(|out| out.strip_suffix("/$ "));
    out.unwrap_or_else(|| panic!("{all:?}")).to_owned()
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
/// says what a step costs, if it is allowed, after what the way there costs.
fn cheapest(starts: &[usize], price: impl Fn(usize, usize, usize) -> Option<usize>) -> Vec<usize> {
    let mut costs = vec![255; POSTS];
    let mut open: BTreeSet<(usize, usize)> = starts.iter().map(|&n| (0, n)).collect();
    while let Some((cost, n)) = open.pop_first() {
        if costs[n] != 255 {
            continue;
        }
        costs[n] = cost;
        for m in neighbors(n) {
            open.extend(price(cost, n, m).map(|more| (cost + more, m)));
        }
    }
    costs
}

/// Who has each piece of track, a bit for each railroad, by milepost and direction.
type Owners = Vec<[usize; 6]>;

/// What new track from n to m costs a railroad, or 0 for its own. A piece has one
/// owner. Who has track at a city may lay more while a piece stays free for each
/// of the others that has none, and the last one of a home is kept for its
/// railroad. Pieces between two cities are free.
fn price(
    toll: &[usize],
    owners: &Owners,
    homes: &[usize],
    who: usize,
    cost: usize,
    (n, m): (usize, usize),
) -> Option<usize> {
    let d = neighbors(n).iter().position(|&x| x == m).unwrap();
    if owners[n][d] >> who & 1 == 1 {
        return Some(0);
    }
    let city = |n: usize| toll[n] == 3;
    let may = |n: usize, passes: bool| {
        let free = (0..6).filter(|&d| {
            let m = neighbors(n)[d];
            owners[n][d] == 0 && toll[m] > 0 && !city(m)
        });
        let has = |k: usize| owners[n].iter().any(|o| o >> k & 1 == 1);
        let lacks: Vec<_> = (0..homes.len()).filter(|&k| k != who && !has(k)).collect();
        let at_home = lacks.iter().filter(|&&k| homes[k] == n).count();
        let kept = if has(who) || passes {
            lacks.len()
        } else {
            at_home
        };
        free.count() > kept + usize::from(passes)
    };
    let allowed = match (city(n), city(m)) {
        (true, false) => may(n, cost > 0),
        (false, true) => may(m, false),
        _ => true,
    };
    (toll[m] > 0 && owners[n][d] == 0 && allowed).then_some(toll[m])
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
        "for (n = 0; n < WAYS * POSTS; ++n) printf(\"%d \", on(n % POSTS, n / POSTS));\nputs(\"\");\n",
        print("cost"),
        print("cost")
    ));
    let lines: Vec<_> = out.lines().map(numbers).collect();
    let toll = &lines[0];
    assert!(toll.iter().filter(|&&t| t > 0).count() > 330, "{toll:?}");

    // Lay the four ways again here, and compare each with the cheapest.
    let mut owners = vec![[0; 6]; POSTS];
    let mut nets = [vec![], vec![]];
    let homes = [lines[1][1], lines[2][1]];
    for line in &lines[1..5] {
        let (who, home, steps) = (line[0], line[1], &line[3..]);
        assert_eq!(steps.len(), line[2]);
        nets[who].push(home);
        let price = |cost, n, m| price(toll, &owners, &homes, who, cost, (n, m));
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
                sum += price(sum, n, m)?;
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
    let any = cheapest(&nets[who], |cost, n, m| {
        price(toll, &owners, &homes, who, cost, (n, m))
    });
    assert_eq!(lines[6], any);
    let run = cheapest(&[nets[who][0]], |_, n, m| {
        let d = neighbors(n).iter().position(|&x| x == m).unwrap();
        let own = owners[n][d] >> who & 1 == 1;
        (owners[n][d] > 0).then_some(if own { 1 } else { 2 })
    });
    assert_eq!(lines[7], run);
}

/// Four railroads that lay track to every city, in turns and with all the money
/// they want, share no piece, and each can still run to every city.
#[test]
fn no_city_is_shut_off() {
    let out = with_the_game(
        "unsigned n; unsigned char i, k; unsigned char left = 0;\ncount = 4;\ndraw_map();\nset_up(0);\n\
         for (n = 0; n < POSTS; ++n) printf(\"%d \", toll[n]);\nputs(\"\");\n\
         for (i = 0; i < CITIES; ++i) for (who = 0; who < 4; ++who) {\n\
         me = &roads[who]; bit = 1 << who; me->funds = me->cash = 200; k = (i * 7 + who * 5) % CITIES;\n\
         if (search(TO_REACH, 0, post[k]) == FAR) { ++left; } else { trace(post[k]); lay(); } }\n\
         for (who = 0; who < 4; ++who) {\nbit = 1 << who; search(TO_RUN, post[homes[who]], 0);\n\
         for (i = 0; i < CITIES; ++i) left += cost[post[i]] == FAR;\n}\n\
         printf(\"%d\\n\", left);\n\
         for (n = 0; n < WAYS * POSTS; ++n) printf(\"%d \", on(n % POSTS, n / POSTS));\nputs(\"\");\n\
         for (n = 0; n < POSTS; ++n) printf(\"%d \", net[n]);\nputs(\"\");\n",
    );
    let lines: Vec<_> = out.lines().map(numbers).collect();
    let [toll, left, track, net] = &lines[..] else {
        panic!("{out}")
    };
    assert_eq!(left, &[0], "somebody is shut off");
    let track: Vec<_> = track.chunks(POSTS).collect();
    let (mut laid, mut there) = (0, 0);
    for n in (32..POSTS - 32).filter(|&n| toll[n] > 0) {
        for (d, m) in neighbors(n).into_iter().enumerate() {
            let owner = track[d][n];
            assert!(
                owner == 0 || owner.is_power_of_two(),
                "{n}, way {d}: {owner}"
            );
            assert_eq!(owner, track[(d + 3) % 6][m], "{n}, way {d}");
            laid += usize::from(owner > 0);
        }
        if toll[n] == 3 {
            there += net[n].count_ones();
        }
    }
    assert!(laid > 400 && there > 40, "{laid} {there}");
}

/// Track of others is open for a dollar a piece, which its owner gets.
#[test]
fn the_track_of_others_costs_a_fee() {
    let out = page_2_of(
        "count = 2; draw_map(); set_up(0);\n\
         who = 0; me = roads; bit = 1; me->funds = me->cash = 200;\n\
         search(TO_LAY, 0, post[3]); trace(post[3]); out[0] = steps; lay();\n\
         who = 1; me = &roads[1]; bit = 2; me->at = post[0]; me->cash = 50; me->moves = 99;\n\
         roads[0].cash = 10; me->load[0] = me->load[1] = COAL;\n\
         me->good[0] = me->good[1] = me->good[2] = FISH;\n\
         out[1] = search(TO_LAY, post[0], post[3]) > 0;\n\
         out[2] = search(TO_RUN, me->at, post[3]); trace(post[3]); run();\n\
         out[3] = me->cash; out[4] = roads[0].cash; out[5] = me->at == post[3];\n\
         out[6] = net[post[4]] & 2;\n",
        7,
    );
    let steps = out[0];
    assert!(steps > 5);
    // The way to lay costs money, the way to run counts double and pays by the piece.
    let want = [steps, 1, 2 * steps, 50 - steps, 10 + steps, 1, 0];
    assert_eq!(out, want);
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
        let costs = cheapest(&[start], |_, n, m| {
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
    // They are kept on page 2, because the game leaves little memory.
    let program = r#"
        static void keep(unsigned char n) { mm_rect(BANKP1, (PANEL + 8 * n) * WIDTH, WIDTH, BANKP2, (PANEL + 8 * n) * WIDTH, WIDTH, WIDTH, 8); }
        static unsigned char lost(unsigned char n) {
            unsigned char x, y, i, sum = 0;
            unsigned at;
            memset(cost, 0, 80);
            for (y = 0; y < 8; ++y) {
                mm_fetch(open, BANKP1, (PANEL + 8 * n + y) * WIDTH, WIDTH);
                mm_fetch(from, BANKP2, (PANEL + 8 * n + y) * WIDTH, WIDTH);
                for (x = 0; x < 40; ++x) for (i = 0; i < 8; ++i) {
                    at = 8 * x + i;
                    if (from[at] != PAPER) cost[x] = 1;
                    if (from[at] != open[at]) cost[x + 40] = 1;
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
    enter(&mut s, b'l');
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

/// How many pixels of the map show where goods are made.
fn sources(s: &Show) -> usize {
    let map = &s.page()[10 * 320..160 * 320];
    map.iter().filter(|&&b| b == KEYS).count()
}

/// The number of a contract shows where its goods are made, G goes to the next
/// goods, and Esc back to the turn.
#[test]
fn the_map_shows_where_goods_are_made() {
    let mut s = Show::with_args(&image(&bin("rails.c")), EVENING, Disc::default(), "1 0");
    s.ready();
    enter(&mut s, 0);
    assert_eq!(sources(&s), 0);
    let mut seen = BTreeSet::new();
    for key in *b"123" {
        assert!(keys(&s, 0) > 0, "nothing shows that 1 is a key");
        enter(&mut s, key);
        assert!(sources(&s) > 0, "no city for {key}");
        enter(&mut s, 0x1b);
        assert_eq!(sources(&s), 0);
    }
    enter(&mut s, b'g');
    for _ in 0..10 {
        let page = s.page()[10 * 320..200 * 320].to_vec();
        assert!(sources(&s) > 0);
        seen.insert(page);
        enter(&mut s, b'g');
    }
    assert_eq!(seen.len(), 10, "ten kinds of goods");
}

/// Its texts have room, and each city that makes the goods is marked and named.
#[test]
fn each_source_is_marked_and_named() {
    let out = with_the_game(
        "unsigned char g, i, c;\ncount = 1; me = roads; bit = 1;\ndraw_map();\nset_up(1);\nBANKSEL = BANKP1;\n\
         for (i = 0; i < HANDS; ++i) me->pays[i] = 50;\n\
         for (g = 0; g < GOODS; ++g) {\nfor (i = 0; i < HANDS; ++i) me->good[i] = g;\n\
         show_goods(g);\nfor (i = 0; i < CITIES; ++i) {\n\
         mm_fetch(&c, BANKP1, (row_of(post[i]) - 5) * WIDTH + column_of(post[i]) - 5, 1);\n\
         printf(\"%d \", (c == KEYS) == makes(i, g));\n}\n\
         printf(\"%d %d %d\\n\", strlen(lines[0]), strlen(lines[1]), strlen(text));\n}\n",
    );
    assert_eq!(out.lines().count(), 10);
    for line in out.lines().map(numbers) {
        assert_eq!(line[..26], [1; 26], "{line:?}");
        assert!(line[26..].iter().all(|&n| n <= 40), "{line:?}");
        assert!(line[26] > 0);
    }
}

/// The page of the shares has a line for each railroad, over the turns and up to
/// the price of now, that goes up and down with it.
#[test]
fn the_prices_are_lines() {
    let out = with_the_game(
        "unsigned char i, t, c; unsigned x;\ncount = 4;\ndraw_map();\nset_up(1);\nBANKSEL = BANKP1; me = roads;\n\
         for (turn = 1; turn < 61; ++turn) { for (i = 0; i < 4; ++i) roads[i].price = (turn / 4 + 5 * i) % PRICES; note_prices(); }\n\
         for (i = 0; i < 4; ++i) roads[i].price = 3 + 4 * i;\n\
         turn = 60; chart();\n\
         for (i = 0; i < 4; ++i) {\nfor (t = 1; t < 62; ++t) {\n\
         x = chart_x(t);\nmm_fetch(&c, BANKP1, chart_y(i, t < 61 ? (t / 4 + 5 * i) % PRICES : 3 + 4 * i) * WIDTH + x, 1);\n\
         printf(\"%d \", c);\n}\nputs(\"\");\n}\n\
         printf(\"%d %d %d %d\\n\", chart_y(0, PRICES - 1), chart_y(3, 0), chart_x(1), chart_x(TURNS + 1));\n",
    );
    let lines: Vec<_> = out.lines().map(numbers).collect();
    for (i, line) in lines[..4].iter().enumerate() {
        // Lines cross, and then the later one is seen.
        let seen = line.iter().filter(|&&c| c == usize::from(ROAD) + i).count();
        assert!(seen > 50, "{i}: {line:?}");
        assert_eq!(line[60], usize::from(ROAD) + i, "the price of now");
    }
    let [high, low, left, right] = lines[4][..] else {
        panic!("{out}")
    };
    assert!(high > 14 && low < 156 && left > 30 && right < 312, "{out}");
}

/// S shows the chart where the map was, and Esc the map again.
#[test]
fn the_chart_goes_away() {
    let mut s = Show::with_args(&image(&bin("rails.c")), EVENING, Disc::default(), "1 1");
    s.ready();
    enter(&mut s, 0);
    let map = |s: &Show| s.page()[10 * 320..160 * 320].to_vec();
    let before = map(&s);
    enter(&mut s, b's');
    let chart = map(&s);
    let changed = before.iter().zip(&chart).filter(|(a, b)| a != b).count();
    assert!(changed > 20_000, "{changed}");
    enter(&mut s, b'1'); // buys, and the page stays
    assert!(map(&s) != before);
    enter(&mut s, 0x1b);
    assert!(map(&s) == before, "the map is not back");
}

const SAVED: &[u8] = b"/lib/rails/game";
const BEST: &[u8] = b"/lib/rails/best";

/// A file that the game wrote.
fn file(s: &Show, path: &[u8]) -> Option<Vec<u8>> {
    s.disc.borrow().saves.as_ref()?.get(path).cloned()
}

/// A disc with one file.
fn disc_with(path: &[u8], data: Vec<u8>) -> Disc {
    Disc {
        saves: Some([(path.to_vec(), data)].into()),
        ..Disc::default()
    }
}

/// A game goes on as it was, also in the middle of a turn.
#[test]
fn a_game_is_saved_and_goes_on() {
    let image = image(&bin("rails.c"));
    let mut s = Show::with_args(&image, EVENING, Disc::default(), "1 1");
    s.ready();
    for key in *b"\0\t\tbym" {
        enter(&mut s, key);
    }
    let (page, map) = (s.page().to_vec(), s.page_2().to_vec());
    assert!(track(&s)[0] > 50);
    // Esc plays on.
    enter(&mut s, b'q');
    enter(&mut s, 0x1b);
    assert!(s.page() == page, "the turn has changed");
    enter(&mut s, b'q');
    enter(&mut s, b's');
    assert!(!s.frame(), "the game goes on");
    let saved = file(&s, SAVED).expect("no file");

    let mut s = Show::image(&image, after(90), disc_with(SAVED, saved.clone()));
    s.ready();
    enter(&mut s, 0);
    assert!(s.page() != page);
    enter(&mut s, b'y');
    assert!(s.page_2() == map, "the map differs");
    assert!(s.page() == page, "the turn differs");
    // The computer goes on too.
    enter(&mut s, b'e');
    for _ in 0..10 {
        enter(&mut s, 0);
    }
    assert!(track(&s)[1] > 0, "the computer has laid nothing");
    enter(&mut s, b'q');
    enter(&mut s, b'l');
    assert!(!s.frame());
    assert_eq!(file(&s, SAVED), Some(saved));
}

/// Without a directory for the file the game says so and goes on, and a file that
/// is cut off or of something else starts a new game.
#[test]
fn a_game_that_cannot_be_saved_or_read() {
    let image = image(&bin("rails.c"));
    let disc = Disc {
        saves: None,
        ..Disc::default()
    };
    let mut s = Show::with_args(&image, EVENING, disc, "1 0");
    s.ready();
    enter(&mut s, 0);
    enter(&mut s, b'q');
    enter(&mut s, b's');
    assert!(s.frame(), "it has left");
    let page = s.page().to_vec();
    for damaged in [b"".to_vec(), b"LT1\0\x01\x01".to_vec(), vec![7; 5000]] {
        let mut s = Show::image(&image, EVENING, disc_with(SAVED, damaged));
        s.ready();
        enter(&mut s, 0);
        enter(&mut s, b'y');
        enter(&mut s, b'1');
        enter(&mut s, b'0');
        enter(&mut s, 0);
        // The same evening deals the same contracts.
        assert!(s.page()[..160 * 320] == page[..160 * 320]);
        assert_eq!(track(&s), [0; 4]);
    }
}

/// The four best results of persons are kept, best first, and a finished game is
/// no longer there to go on with.
#[test]
fn the_best_results_are_kept() {
    let source = "#define main game\n#include \"rails.c\"\n#undef main
        int main(void) {
            unsigned char i;
            TMRPER = JIFFY; TMRCTL = TMRRUN; count = 2; draw_map(); set_up(1); turn = 7;
            for (i = 0; i < 6; ++i) { roads[0].cash = 100 + (i * 5 % 6) * 40; roads[1].cash = 900; stored = 1; finish(); }
            TMRCTL = 0; return 0; }";
    let w = Workshop::with_source(source);
    w.root.copy("examples/bin/rails.c", "bin/rails.c");
    let disc = disc_with(SAVED, vec![1]);
    let mut s = Show::image(&w.build("").image(), EVENING, disc);
    for _ in 0..40 {
        enter(&mut s, b' ');
    }
    assert!(!s.frame());
    assert_eq!(file(&s, SAVED), None);
    let best = file(&s, BEST).expect("no file");
    // A result has the worth, the turn, the railroad and the date.
    let results: Vec<_> = best.chunks(8).collect();
    let worths: Vec<_> = results
        .iter()
        .map(|r| r[0] as u16 + 256 * r[1] as u16)
        .collect();
    let most = worths[0];
    assert_eq!(worths, [most, most - 40, most - 80, most - 120]);
    for result in results {
        assert_eq!(result[2..], [7, 0, 0xea, 0x07, 12, 24]);
    }
}

/// Runs rails.c with this for its main, whose output is on page 2, because it shows
/// frames on its way.
fn page_2_of(body: &str, n: usize) -> Vec<u8> {
    let source = format!(
        "#define main game\n#include \"rails.c\"\n#undef main\nstatic unsigned char out[64];\n#pragma paged\n\
         static void probe(void) {{\nTMRPER = JIFFY; TMRCTL = TMRRUN;\n{body}\nmm_stash(out, BANKP2, 0, 64); TMRCTL = 0;\n}}\n\
         #pragma resident\nint main(void) {{ probe(); return 0; }}\n"
    );
    let w = Workshop::with_source(&source);
    w.root.copy("examples/bin/rails.c", "bin/rails.c");
    let mut s = Show::image(&w.build("").image(), EVENING, Disc::default());
    s.finish();
    s.page_2()[..n].to_vec()
}

/// A strike stops the work in a city, a flood the engines around it, and snow
/// makes them slow in the mountains. All is over after the round.
#[test]
fn events_last_a_round() {
    let out = page_2_of(
        "count = 1; draw_map(); set_up(0); me = roads; who = 0; bit = 1;\n\
         me->good[0] = me->good[1] = me->good[2] = COAL; me->to[0] = me->to[1] = me->to[2] = 0;\n\
         event = STRIKE; place = 11; call(11); out[0] = me->load[0];\n\
         place = 12; call(11); out[1] = me->load[0];\n\
         me->cash = me->funds = 200; search(TO_LAY, 0, post[16]); trace(post[16]); lay();\n\
         event = FLOOD; place = 11; out[2] = shut(post[11]); out[3] = shut(post[11] + 1); out[4] = shut(post[11] + 2);\n\
         me->at = post[16]; me->moves = 60; out[5] = go(11); out[6] = apart(me->at, post[11]);\n\
         me->cash = me->funds = 200; search(TO_JOIN, post[12], post[24]); trace(post[24]); event = 0; lay();\n\
         event = SNOWED; me->moves = 60; me->at = post[24]; go(12); out[7] = 60 - me->moves; out[8] = steps;\n\
         { unsigned n = begins; unsigned char i; for (i = 0; i < steps; ++i) { n = onward(n, way[i]); out[9] += land[n] == 3; } }\n\
         event = 0; me->moves = 60; me->at = post[24]; go(12); out[10] = 60 - me->moves;\n",
        11,
    );
    assert_eq!(out[..5], [255, 0, 1, 1, 0]);
    assert_eq!(out[5..7], [0, 2], "it stops before the water");
    let (snow, steps, high) = (out[7], out[8], out[9]);
    assert!(high > 0);
    assert_eq!(snow, steps + high);
    assert_eq!(out[10], steps);
}

/// Events come in some rounds, of every kind and all over the map, but not at once.
#[test]
fn events_are_rare() {
    let out = with_the_game(
        "unsigned i;\ncount = 1; draw_map(); set_up(0);\n\
         for (turn = 1; turn < 3; ++turn) { choose_event(); printf(\"%d %d\\n\", event, place); }\n\
         for (i = 0; i < 400; ++i) { choose_event(); printf(\"%d %d\\n\", event, place); }\n\
         { static const unsigned char kinds[3] = { STRIKE, FLOOD, SNOWED };\n\
         for (i = 0; i < 3; ++i) { event = kinds[i]; place = 2; event_text(); printf(\"%d 0\\n\", strlen(text)); } }\n",
    );
    let lines: Vec<_> = out.lines().map(numbers).collect();
    assert!(lines[..2].iter().all(|l| l[0] == 0));
    let events: Vec<_> = lines[2..402].iter().filter(|l| l[0] > 0).collect();
    assert!((25..90).contains(&events.len()), "{}", events.len());
    let kinds: BTreeSet<_> = events.iter().map(|l| l[0]).collect();
    let places: BTreeSet<_> = events.iter().map(|l| l[1]).collect();
    assert!(
        kinds.len() == 3 && places.len() > 12,
        "{kinds:?} {places:?}"
    );
    assert!(lines[402..].iter().all(|l| l[0] <= 40), "{lines:?}");
}

/// Of two contracts that are worth the same, a computer takes the one that ends
/// where the next one begins, and with goods on board it does not go for more.
#[test]
fn computers_look_ahead() {
    // Coal from Pittsburgh to Boston or to Indianapolis. The third contract is for
    // fish of Boston, and then for grain of Indianapolis.
    let out = page_2_of(
        "unsigned char i;\ncount = 1; draw_map(); set_up(0); me = roads; who = 0; bit = 1; me->at = post[11];\n\
         memset(net, 0, sizeof(net)); net[post[11]] = net[post[6]] = net[post[9]] = net[post[18]] = net[post[16]] = 1;\n\
         me->cash = 200;\n\
         for (i = 0; i < 2; ++i) {\n\
         me->good[0] = me->good[1] = COAL; me->to[0] = 18; me->to[1] = 6; me->pays[0] = 52; me->pays[1] = 40;\n\
         me->good[2] = i ? GRAIN : FISH; me->to[2] = i ? 9 : 16; me->pays[2] = i ? 40 : 30;\n\
         think(); out[i] = me->plan; }\n\
         me->load[0] = CARS; me->good[2] = CARS; me->to[2] = 1; me->pays[2] = 40;\n\
         me->good[0] = me->good[1] = FISH; me->pays[0] = me->pays[1] = 20;\n\
         think(); out[2] = me->plan; out[3] = me->source;\n",
        4,
    );
    assert_eq!(out, [0, 1, 2, 255]);
}
