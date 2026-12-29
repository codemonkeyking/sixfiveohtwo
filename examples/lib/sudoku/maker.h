/* maker.h: sudoku puzzles by chance, for ../../bin/sudoku.c. It needs solver.h.
 *
 * It fills a board and takes digits away as long as the steps of the grade still solve
 * it. Each step holds in every solution, so there is only one. When no puzzle of the
 * grade was found in time, a stored one gets another look, with the same grade.
 * Of a hundred attempts at a hard one only one succeeds, so patience is 0 for these. */

#define FEWEST  36              /* digits of an easy puzzle */

static unsigned char puzzle[81];
static unsigned char answer[81];
static unsigned patience;       /* ticks that a puzzle may take */
static unsigned begun;

static unsigned ticks(void)
{
    unsigned char ticked = TMRCNT;

    return ticked | TMRCNTH << 8;
}

/* A number by chance below n. */
static unsigned char below(unsigned char n)
{
    return (unsigned)k_rnd() * n >> 8;
}

static void shuffle(unsigned char* list, unsigned char n)
{
    unsigned char i, kept;

    while (n > 1) {
        i = below(n--);
        kept = list[i];
        list[i] = list[n];
        list[n] = kept;
    }
}

static unsigned char list[81];

static void count_up(unsigned char n, unsigned char from)
{
    unsigned char i;

    for (i = 0; i < n; ++i) {
        list[i] = from++;
    }
}

/* All 81 digits. Three boxes that share no line are free, and the rest follows. */
static void fill(void)
{
    unsigned char b, i;

    memset(puzzle, 0, 81);
    for (b = 18; b < 27; b += 4) {
        count_up(9, 1);
        shuffle(list, 9);
        for (i = 0; i < 9; ++i) {
            puzzle[houses[b * 9 + i]] = list[i];
        }
    }
    start(puzzle);
    search(ONLY, 1);
}

/* Is the puzzle still good without these two digits, or this one if they are the same?
 * best is the hardest step so far, and must not become easier. */
static unsigned char best;

static unsigned char can_go(unsigned char a, unsigned char b, unsigned char most)
{
    unsigned char da = puzzle[a], db = puzzle[b];

    puzzle[a] = 0;
    puzzle[b] = 0;
    start(puzzle);
    if (bits[low[a]] + high[a] == 1 && bits[low[b]] + high[b] == 1) {
        return 1;                       /* they come back at once */
    }
    reason(most);
    if (!open && hardest >= best) {
        best = hardest;
        return 1;
    }
    puzzle[a] = da;
    puzzle[b] = db;
    return 0;
}

/* Look at the keys and the time. */
static unsigned char over(void)
{
    watch();
    return stop || ticks() - begun >= patience;
}

/* Make one puzzle. 0 if its grade is not the one that is wanted, or it is over. */
static unsigned char attempt(unsigned char want)
{
    unsigned char i, at, left = 81;

    fill();
    if (stop) {
        return 0;
    }
    memcpy(answer, digit, 81);
    memcpy(puzzle, digit, 81);
    best = 0;
    count_up(41, 0);                    /* pairs that lie opposite each other, */
    shuffle(list, 41);
    for (i = 0; i < 41; ++i) {
        at = list[i];
        if (can_go(at, 80 - at, ONLY)) {
            left -= at == 40 ? 1 : 2;
            if (want == EASY && left < FEWEST + 2) {
                return 1;
            }
        }
        if (over()) {
            return 0;
        }
    }
    if (want == EASY) {
        return 1;
    }
    count_up(81, 0);                    /* and then single ones that need more */
    shuffle(list, 81);
    for (i = 0; i < 81; ++i) {
        at = list[i];
        if (puzzle[at]) {
            if (can_go(at, at, want == MEDIUM ? PAIR : WING)
                    && best >= (want == MEDIUM ? POINTING : TRIPLE)) {
                return 1;
            }
            if (over()) {
                return 0;
            }
        }
    }
    return 0;
}

/* ---- stored ones ---- */

#define STORED  24

/* Four easy ones, four medium ones and sixteen hard ones, which this maker made in more
 * time than a person waits. */
static const char* const stored[STORED] = {
    "31..927.....1..4.9.24.75...6...5...34.23819.67...4...1...82.39.8.3..9.....756..14",
    "..3.5..4.74......9.12.493.8.5.2...9667..9..3242...5.7.1.547.68.8......24.6..3.7..",
    ".8...1.4.45..2.189.2..893......5.413.3..1..9.178.9......986..3.315.7..64.6.1...7.",
    "..5.1..797139.2.....93.7....81...4372...3...6396...51....7.12.....5.974117..2.9..",
    "...7......641.......5.3...6..7.6.358.26...79..4....6..7...8.9.5.....7.4....5.3...",
    "6.53.2...4..51.2......4....5.8.....6...4.1...1.....4.5....9......6..4.28..17.65.3",
    "..2...4.9...6.2.8........27.7.2.5.34..6...7..34.9.6...2..5......1.8.3...8.4...9..",
    ".8......9..9....3.4...5.12......3.18....2....29.7.5...924.6...7.1....3..3..2...6.",
    "...51.........641......23.6.6....1..8.4...7.5..7....9.3.874.....452.........59...",
    "4....3.5...5.4.......7.5..38..5...9.2..3.68.7.3...4..69..6.1.......3.9...6.9..7.4",
    "5...8.....716.........3..75.98...7.22.......16.7...39.34..21........328.....9...3",
    "..25.7.....78.....8.....24...1.3...493.....6.4...1.7...24.....6.....9....6...14..",
    ".....9.3..5.2..4.6...86......2......53..4..69......5.2....38...4.8....1....4..2..",
    "9.61...2.1....7..353.......3..........46.27.........65.......59...2.4........82.7",
    "7..6....9...28..76.....513...6.79....5.4.6.9.....1......78.....49..57...6.8..4..5",
    "...5.7.4..7..3.2..4......587..1..3.5.........3.8..4..7.2......1..1.9.....6.8.3...",
    "...25..8.......3.9...4....14.67.35...8.....1...59.68.77........2.1.......3..21...",
    "....7....5.6.....8..16..3....2.8...1....3....3..467.....5..91..9.31..4.5....5....",
    ".......43.6..7..2.9.2...6..5...9..8....8.3....1..4...2..56..9.7.7..1..6.19....8..",
    "..12...468...9......5..6..8.3..1......8...5......4..3.6..5..7...8..7...274...13..",
    "4..62.5....1.3..6..5...1.3.5.....32....2.8....92.....1.6.8...7.....4.9....8.75..3",
    ".......75..46....9..14..6.8.8...27.6...3.7...7..8...5.8.2..19..5....31..16.......",
    "...14...6.2......73.....8.12....7.5.....6.9...1.5....45.2.....86......2.7...38...",
    ".8.........9..2..44...8.276....45..3.6....8..5..7.....235.7...81..9..5.........2."
};

#define DIGITS  1
#define LINES   2
#define ACROSS  4
#define OVER    8

/* Put 0 to 8 into to so that lines stay in their bands of three. */
static void mix(unsigned char* to)
{
    unsigned char bands[3], in[3], b, i;

    for (i = 0; i < 3; ++i) {
        bands[i] = i * 3;
    }
    shuffle(bands, 3);
    for (b = 0; b < 3; ++b) {
        for (i = 0; i < 3; ++i) {
            in[i] = i;
        }
        shuffle(in, 3);
        for (i = 0; i < 3; ++i) {
            *to++ = bands[b] + in[i];
        }
    }
}

/* Give the puzzle another look: other digits, rows and columns, or turned over its
 * diagonal. It needs the same steps as before. */
static void change(unsigned char how)
{
    unsigned char rows[9], columns[9], r, c, from, at = 0;
    static unsigned char old[81];

    memcpy(old, puzzle, 81);
    for (r = 0; r < 9; ++r) {
        rows[r] = columns[r] = r;
    }
    count_up(9, 1);
    if (how & DIGITS) {
        shuffle(list, 9);
    }
    if (how & LINES) {
        mix(rows);
    }
    if (how & ACROSS) {
        mix(columns);
    }
    for (r = 0; r < 9; ++r) {
        for (c = 0; c < 9; ++c) {
            from = how & OVER ? old[columns[c] * 9 + rows[r]] : old[rows[r] * 9 + columns[c]];
            puzzle[at++] = from ? list[from - 1] : 0;
        }
    }
}

static void take_stored(unsigned char want)
{
    unsigned char i;
    const char* s = stored[want == HARD ? 8 + below(16) : (want - 1) * 4 + below(4)];

    for (i = 0; i < 81; ++i) {
        puzzle[i] = s[i] == '.' ? 0 : s[i] - '0';
    }
    change(DIGITS | LINES | ACROSS | (k_rnd() & OVER));
    start(puzzle);
    solve();
    memcpy(answer, solved, 81);
}

/* Make a puzzle of this grade, and its answer. 0 if stop was set. */
static unsigned char make_puzzle(unsigned char want)
{
    begun = ticks();
    stop = 0;
    while (ticks() - begun < patience) {
        if (attempt(want)) {
            return 1;
        }
        if (stop) {
            return 0;
        }
    }
    take_stored(want);
    return 1;
}
