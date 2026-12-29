/* solver.h: a sudoku solver that reasons as a person does, for ../../bin/sudoku.c.
 *
 * It takes the first of these steps that helps: a single candidate, the only place of
 * a digit, pointing pairs, pairs, triples and X-wings. Only when none does it guess.
 * The hardest step that a puzzle needs is its grade, and a hint shows the next one.
 *
 * Call set_up() once and start() for a puzzle. The program has a function watch(),
 * which is called now and then while a search runs, and may set stop. */

#define NONE    255

/* The kinds of steps, from easy to hard. */
#define SINGLE   1              /* a cell has one candidate */
#define ONLY     2              /* a digit has one place in a house */
#define POINTING 3              /* the places in one house are all in another too */
#define PAIR     4              /* two cells have two digits for themselves */
#define TRIPLE   5
#define WING     6              /* in two lines a digit has the same two places */

#define EASY     1
#define MEDIUM   2
#define HARD     3
#define GUESS    4

/* ---- a position ---- */

/* Cells count from 0 at the top left to 80, and a digit d is bit d - 1. The bits of
 * the digits 1 to 8 are apart from that of 9, so that each index is one byte. A cell
 * with a digit has no candidates. */
static unsigned char digit[81];
static unsigned char low[81];
static unsigned char high[81];
static unsigned char open;      /* cells without a digit */
static unsigned char broken;    /* some cell has neither digit nor candidate */

/* The houses are 9 rows, 9 columns and 9 boxes, with 9 cells each. */
#define ROWS    0
#define COLUMNS 9
#define BOXES   18
static unsigned char houses[243];
static unsigned char inrow[81]; /* where the houses of a cell begin in houses[] */
static unsigned char incolumn[81];
static unsigned char inbox[81];
static unsigned char bits[512]; /* how many bits a number has */

static const unsigned bit_of[10] = { 0, 1, 2, 4, 8, 16, 32, 64, 128, 256 };
#define bit(d) bit_of[d]

static void set_up(void)
{
    static const unsigned char third[9] = { 0, 0, 0, 1, 1, 1, 2, 2, 2 };
    static const unsigned char in_third[9] = { 0, 1, 2, 0, 1, 2, 0, 1, 2 };
    unsigned char r, c, box, across, at = 0;
    unsigned n, i;

    for (r = 0; r < 9; ++r) {
        across = 81;
        for (c = 0; c < 9; ++c) {
            box = 162 + third[r] * 27 + third[c] * 9;
            inrow[at] = at - c;
            incolumn[at] = across;
            inbox[at] = box;
            houses[at] = at;                    /* the rows are the cells in order */
            houses[across + r] = at;
            houses[box + in_third[r] * 3 + in_third[c]] = at;
            across += 9;
            ++at;
        }
    }
    for (n = 1; n < 512; n <<= 1) {
        for (i = 0; i < n; ++i) {
            bits[n + i] = bits[i] + 1;
        }
    }
}

static unsigned candidates(unsigned char at)
{
    return low[at] | high[at] << 8;
}

static void rule_out(unsigned char at, unsigned gone)
{
    low[at] &= ~gone;
    high[at] &= ~(gone >> 8);
}

/* The digit of the lowest bit. */
static unsigned char digit_of(unsigned mask)
{
    unsigned char d = 1;

    for (; !(mask & 1); mask >>= 1) {
        ++d;
    }
    return d;
}

#include "solver.asm"

/* Set a digit, which the other cells of its houses can no longer have. */
void place(unsigned char at, unsigned char d);

/* Begin with 81 digits, 0 where there is none. 0 if a house has one twice. */
unsigned char start(const unsigned char* from);

/* ---- the steps ---- */

/* The step that was found. It rests on these cells and digits of a house, or of two.
 * Of a digit to be set there is one cell and one digit; other steps rule candidates
 * out. */
static unsigned char step_kind;
static unsigned char step_house;
static unsigned char step_other;        /* the second house, of POINTING and WING */
static unsigned char step_hidden;       /* a pair or triple of digits, not of cells */
static unsigned step_digits;
static unsigned char step_cells[6];
static unsigned char step_count;
static unsigned char step_out[21];      /* cells that lose candidates, */
static unsigned step_gone[21];          /* and which */
static unsigned char step_outs;

/* The places of digit d in house h are bits for its cells, at index h * 9 + d - 1. */
static unsigned char wherelow[243];
static unsigned char wherehigh[243];

void find_places(void);

static unsigned places(unsigned char k)
{
    return wherelow[k] | wherehigh[k] << 8;
}

/* Note that a cell loses those of its candidates that are in mask. */
static void loses(unsigned char at, unsigned mask)
{
    mask &= candidates(at);
    if (mask) {
        step_out[step_outs] = at;
        step_gone[step_outs++] = mask;
    }
}

/* The cells of house h whose bits are in mask are those that the step rests on. */
static void rest_on(unsigned char h, unsigned mask)
{
    unsigned char k = h * 9;

    for (; mask; mask >>= 1, ++k) {
        if (mask & 1) {
            step_cells[step_count++] = houses[k];
        }
    }
}

/* Boxes first, as they are the easiest to see. */
static const unsigned char order[27] = {
    18, 19, 20, 21, 22, 23, 24, 25, 26,
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17
};

static unsigned char find_single(void)
{
    unsigned char i;

    for (i = 0; i < 81; ++i) {
        if (bits[candidates(i)] == 1) {
            step_cells[0] = i;
            step_digits = candidates(i);
            return 1;
        }
    }
    return 0;
}

static unsigned char find_only(void)
{
    unsigned char n, d, h, k;

    for (n = 0; n < 27; ++n) {
        h = order[n];
        k = h * 9;
        for (d = 1; d < 10; ++d, ++k) {
            if (bits[wherelow[k]] + wherehigh[k] == 1) {
                step_house = h;
                step_digits = bit(d);
                rest_on(h, places(k));
                return 1;
            }
        }
    }
    return 0;
}

/* These look for a step that rules something out, and note where it is: step_house,
 * and step_other and found, a digit less one, or the group. */
static unsigned char found;
static unsigned group_these;    /* the cells of the group in the house, or its digits, */
static unsigned group_all;      /* and all digits that they have, or cells */

unsigned char point(void);
unsigned char group(unsigned char size);
unsigned char wing(void);

static unsigned char find_pointing(void)
{
    unsigned char i, k, at;

    if (!point()) {
        return 0;
    }
    step_digits = bit(found + 1);
    rest_on(step_house, places(step_house * 9 + found));
    k = step_other * 9;
    for (i = 0; i < 9; ++i) {
        at = houses[k++];
        if (memchr(step_cells, at, step_count) == NULL) {
            loses(at, step_digits);
        }
    }
    return 1;
}

/* Some cells of a house that have only as many digits among them, or, hidden, some
 * digits that have only as many cells. */
static unsigned char find_group(unsigned char size)
{
    unsigned char i, k;
    unsigned these;

    if (!group(size)) {
        step_hidden = 1;
        if (!group(size)) {
            step_hidden = 0;
            return 0;
        }
        rest_on(step_house, group_all);
        step_digits = group_these;
        for (i = 0; i < size; ++i) {
            loses(step_cells[i], ~group_these);
        }
        return 1;
    }
    rest_on(step_house, group_these);
    step_digits = group_all;
    k = step_house * 9;
    for (these = group_these, i = 0; i < 9; ++i, these >>= 1) {
        if (!(these & 1)) {
            loses(houses[k + i], group_all);
        }
    }
    return 1;
}

/* Two lines with the same two places for a digit, so it is in no other line there. */
static unsigned char find_wing(void)
{
    unsigned char base, i, k;
    unsigned w, c;

    if (!wing()) {
        return 0;
    }
    step_digits = bit(found + 1);
    w = places(step_house * 9 + found);
    rest_on(step_house, w);
    rest_on(step_other, w);
    base = step_house < COLUMNS ? ROWS : COLUMNS;
    for (i = base; i < base + 9; ++i) {
        if (i != step_house && i != step_other) {
            k = i * 9;
            for (c = w; c; c >>= 1, ++k) {
                if (c & 1) {
                    loses(houses[k], step_digits);
                }
            }
        }
    }
    return 1;
}

/* Find a step from POINTING on, but none that is harder than most. find_places was
 * called. The result is its kind, or 0. */
static unsigned char find_hard(unsigned char most)
{
    step_count = 0;
    step_outs = 0;
    step_hidden = 0;
    step_kind = 0;
    if (most >= POINTING && find_pointing()) {
        step_kind = POINTING;
    } else if (most >= PAIR && find_group(2)) {
        step_kind = PAIR;
    } else if (most >= TRIPLE && find_group(3)) {
        step_kind = TRIPLE;
    } else if (most >= WING && find_wing()) {
        step_kind = WING;
    }
    return step_kind;
}

/* The same for all steps. */
static unsigned char find_step(unsigned char most)
{
    step_count = 1;
    step_outs = 0;
    step_hidden = 0;
    if (find_single()) {
        return step_kind = SINGLE;
    }
    find_places();
    step_count = 0;
    if (find_only()) {
        return step_kind = ONLY;
    }
    return find_hard(most);
}

static void apply_step(void)
{
    unsigned char i;

    if (step_kind < POINTING) {
        place(step_cells[0], digit_of(step_digits));
        return;
    }
    for (i = 0; i < step_outs; ++i) {
        rule_out(step_out[i], step_gone[i]);
    }
}

/* ---- to the end ---- */

static unsigned char hardest;   /* the hardest step that was needed, 0 for easy ones */
static unsigned char guesses;
static unsigned char stop;      /* watch sets it */
static unsigned char solved[81];

static void watch(void);

/* Look for an open cell with the fewest candidates. broken is set if one has none. */
unsigned char fewest(void);

/* Set all digits that single candidates and only places give, one after the other.
 * broken is set if a cell has no candidates left. */
void sweep(void);

/* Go on with steps up to most as long as one helps. */
static void reason(unsigned char most)
{
    hardest = 0;
    for (;;) {
        sweep();
        if (broken || !open || most < POINTING) {
            return;
        }
        find_places();
        if (!find_hard(most)) {
            return;
        }
        if (step_kind > hardest) {
            hardest = step_kind;
        }
        apply_step();
    }
}

/* The levels of guessing in bank 1, a position in each. A guess takes a cell of the
 * at most 64 that are open. */
#define LEVELS  0x4000u

static void keep(unsigned char level)
{
    unsigned to = LEVELS + level * 243;

    mm_stash(digit, 1, to, 81);
    mm_stash(low, 1, to + 81, 81);
    mm_stash(high, 1, to + 162, 81);
}

static void bring_back(unsigned char level)
{
    unsigned from = LEVELS + level * 243;
    unsigned char i;

    mm_fetch(digit, 1, from, 81);
    mm_fetch(low, 1, from + 81, 81);
    mm_fetch(high, 1, from + 162, 81);
    broken = 0;
    open = 0;
    for (i = 0; i < 81; ++i) {
        if (!digit[i]) {
            ++open;
        }
    }
}

/* Count solutions up to want of them, with steps up to most and guesses. The first
 * is kept in solved. */
static unsigned char search(unsigned char most, unsigned char want)
{
    unsigned char at, d, level = 0, found = 0;

    guesses = 0;
    stop = 0;
    for (;;) {
        reason(most);
        if (!broken && !open) {
            if (!found) {
                memcpy(solved, digit, 81);
            }
            if (++found == want) {
                return found;
            }
        } else if (!broken) {
            watch();
            if (stop) {
                return found;
            }
            at = fewest();
            d = digit_of(candidates(at));
            rule_out(at, bit(d));       /* for when it was wrong */
            keep(level++);
            place(at, d);
            if (guesses < 255) {
                ++guesses;
            }
            continue;
        }
        if (!level) {
            return found;
        }
        bring_back(--level);
    }
}

/* Solve as a person does. guesses says how often no step helped. */
static unsigned char solve(void)
{
    return search(WING, 1);
}

/* 0, 1, or 2 for more than one. */
static unsigned char solutions(void)
{
    return search(ONLY, 2);
}

static unsigned char grade(void)
{
    reason(WING);
    return open ? GUESS : hardest < POINTING ? EASY : hardest < TRIPLE ? MEDIUM : HARD;
}
