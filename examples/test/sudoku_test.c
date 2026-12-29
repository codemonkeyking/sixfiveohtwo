/* sudoku_test.c: the solver of sudoku, ../lib/sudoku/solver.h. The positions were
 * made for these tests, and their steps worked out by another program. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/sudoku/solver.h"
#include "../lib/sudoku/maker.h"
#include "../lib/sudoku/game.h"
#define TEST_BRIEF              /* the puzzles fill the strings */
#include "../lib/test/test.h"

/* The program looks at its keys here. */
static unsigned char press;    /* in so many calls */

static void watch(void)
{
    if (press && !--press) {
        stop = 1;
    }
}

/* By the first step of its kind that each needs. */
static const char easy23[] =
    "5..8.6.........2.7..1.....3...6...19.5..3..7.84...7...9.....4..7.8.........3.9..2";
static const char solved23[] =
    "573826941684193257291475683327648519156932874849517326962751438738264195415389762";
static const char triple1[] =
    ".5.97.3.........6.6..3....5.12.4.5..5.......8..6.2.14.9....1..4.4.........1.34.7.";
static const char triple2[] =
    "..7...81..9....3..81.37.....6375..2.....2.....2..3645.....63.81..4....6..85...2..";
static const char triple3[] =
    "....6.........1.54.61.8.7.....5..98..8....17.192..7.....3....2.82.9.........5....";
static const char wing1[] =
    "1..7...9...8.513.......2..1.14.....5.5.2.4.1.6.....42.9..4.......168.7...8...3..6";
static const char wing2[] =
    "...1....331.....2..752..4....79..8..85.6.........83..1.....4.67.....6.....25...34";
static const char wing3[] =
    "..4..63.2...8...4..6...9..7...9...23..82.17..92...3...8..7...6..1...4...6.25..9..";
static const char pair1[] =
    "..618.5..8....9......4...7..2..1..4.4.78.51.9.8..2..6..7...1......5....3..1.489..";
static const char pair2[] =
    ".7..5....2...97....3.1...8...42....1..37815..1....96...8...3.1....41...2....2..9.";
static const char guess1[] =
    ".4......3....437.....91.....83........9.72..1..6.9.8...1...7.4..2.15...9.......8.";
static const char guess2[] =
    "1....67..5..28.4.9.......8.7...6.1..9.....5..82641..7.....4.......67..9.69...8...";
static const char guess6[] =
    "2.38...468....1....6.....7....4.2..9..........36.7...4.....7..834.61.9....2....6.";

static unsigned char given[81];

/* A puzzle of 81 characters as the position. */
static unsigned char set(const char* s)
{
    unsigned char i;

    for (i = 0; i < 81; ++i) {
        given[i] = s[i] == '.' ? 0 : s[i] - '0';
    }
    return start(given);
}

/* Does the position have the digits of s? */
static unsigned char same(const char* s)
{
    unsigned char i;

    for (i = 0; i < 81; ++i) {
        if (digit[i] != s[i] - '0') {
            return 0;
        }
    }
    return 1;
}

/* Take steps up to the first of this kind. */
static unsigned char until(unsigned char kind)
{
    while (find_step(WING)) {
        if (step_kind == kind) {
            return 1;
        }
        apply_step();
    }
    return 0;
}

/* What the step rules out in a cell. */
static unsigned gone(unsigned char at)
{
    unsigned char i;

    for (i = 0; i < step_outs; ++i) {
        if (step_out[i] == at) {
            return step_gone[i];
        }
    }
    return 0;
}

static unsigned char rests_on(unsigned char at)
{
    return memchr(step_cells, at, step_count) != 0;
}

static void setting_a_digit(void)
{
    unsigned char i, n = 0;

    EQ(set(easy23), 1);
    EQ(open, 58);
    memset(given, 0, 81);
    EQ(start(given), 1);
    EQ(candidates(40), 511);
    place(40, 9);
    EQ(digit[40], 9);
    EQ(candidates(40), 0);
    EQ(open, 80);
    for (i = 0; i < 81; ++i) {
        n += candidates(i) == 255;
    }
    EQ(n, 20);
    EQ(candidates(36), 255);
    EQ(candidates(4), 255);
    EQ(candidates(30), 255);
    EQ(candidates(0), 511);
    place(0, 1);
    EQ(candidates(8), 510);
    EQ(candidates(10), 510);
    EQ(candidates(36), 254);
}

static void the_same_digit_twice(void)
{
    static char s[82];

    strcpy(s, easy23);
    s[1] = '5';
    EQ(set(s), 0);
    strcpy(s, easy23);
    s[80] = '1';
    EQ(set(s), 1);
}

static void a_single_candidate(void)
{
    memset(given, 0, 81);
    given[1] = 1;
    given[2] = 2;
    given[3] = 3;
    given[4] = 4;
    given[9] = 5;
    given[18] = 6;
    given[27] = 7;
    given[36] = 8;
    start(given);
    EQ(find_step(WING), SINGLE);
    EQ(step_cells[0], 0);
    EQ(step_digits, 256);
    apply_step();
    EQ(digit[0], 9);
}

static void an_only_place(void)
{
    set(easy23);
    EQ(find_step(WING), ONLY);
    EQ(step_house, 19);
    EQ(step_cells[0], 14);
    EQ(step_digits, 4);
    apply_step();
    EQ(digit[14], 3);
}

/* Each kind of house gives a step when only that one has it. */
static void only_places_in_lines(void)
{
    unsigned char i;

    memset(given, 0, 81);
    start(given);
    for (i = 1; i < 9; ++i) {           /* 1 is out of row 1 but for its first cell */
        low[i] &= 254;
    }
    EQ(find_step(WING), ONLY);
    EQ(step_house, 0);
    EQ(step_cells[0], 0);
    start(given);
    for (i = 9; i < 81; i += 9) {
        high[i] = 0;
    }
    EQ(find_step(WING), ONLY);
    EQ(step_house, 9);
    EQ(step_digits, 256);
}

static void pointing(void)
{
    set(triple1);
    EQ(until(POINTING), 1);
    EQ(step_house, 18);
    EQ(step_other, 10);
    EQ(step_digits, 2);
    EQ(step_count, 2);
    EQ(rests_on(10) && rests_on(19), 1);
    EQ(step_outs, 2);
    EQ(gone(55), 2);
    EQ(gone(73), 2);
    apply_step();
    EQ(candidates(55) & 2, 0);
}

/* The places of a digit in a line lie in one box. */
static void pointing_from_a_line(void)
{
    unsigned char i;

    memset(given, 0, 81);
    start(given);
    for (i = 3; i < 9; ++i) {
        low[i] &= 254;
    }
    EQ(find_step(WING), POINTING);
    EQ(step_house, 0);
    EQ(step_other, 18);
    EQ(step_count, 3);
    EQ(step_outs, 6);
    EQ(gone(9) == 1 && gone(20) == 1, 1);
    apply_step();
    EQ(find_step(WING), 0);             /* and once it is done it helps no more */
}

static void a_naked_pair(void)
{
    set(pair1);
    EQ(until(PAIR), 1);
    EQ(step_hidden, 0);
    EQ(step_house, 10);
    EQ(step_digits, 36);
    EQ(rests_on(37) && rests_on(73), 1);
    EQ(step_outs, 3);
    EQ(gone(1), 4);
    EQ(gone(19), 4);
    EQ(gone(64), 32);
}

static void a_hidden_pair(void)
{
    set(pair2);
    while (until(PAIR) && !step_hidden) {
        apply_step();
    }
    EQ(step_hidden, 1);
    EQ(step_house, 24);
    EQ(step_digits, 68);
    EQ(rests_on(63) && rests_on(72), 1);
    EQ(gone(63), 304);
    EQ(gone(72), 24);
}

static void triples(void)
{
    set(triple2);
    EQ(until(TRIPLE), 1);
    EQ(step_hidden, 0);
    EQ(step_house, 12);
    EQ(step_digits, 385);
    EQ(step_count, 3);
    EQ(rests_on(39) && rests_on(48) && rests_on(75), 1);
    EQ(gone(3), 256);
    EQ(gone(12), 129);
    set(triple1);
    EQ(until(TRIPLE), 1);
    EQ(step_hidden, 1);
    EQ(step_house, 26);
    EQ(step_digits, 21);
    EQ(gone(61), 130);
    EQ(gone(70), 130);
    EQ(gone(71), 34);
}

/* Three cells with two candidates each: 12, 23 and 13. */
static void a_triple_of_twos(void)
{
    memset(given, 0, 81);
    start(given);
    low[0] = 3;
    low[4] = 6;
    low[8] = 5;
    high[0] = high[4] = high[8] = 0;
    EQ(find_step(WING), TRIPLE);
    EQ(step_hidden, 0);
    EQ(step_house, 0);
    EQ(step_digits, 7);
    EQ(step_outs, 6);
}

static void x_wings(void)
{
    set(wing1);
    EQ(until(WING), 1);
    EQ(step_house, 1);
    EQ(step_other, 7);
    EQ(step_digits, 2);
    EQ(step_count, 4);
    EQ(rests_on(10) && rests_on(17) && rests_on(64) && rests_on(71), 1);
    EQ(step_outs, 4);
    EQ(gone(1) == 2 && gone(8) == 2 && gone(55) == 2 && gone(62) == 2, 1);
    set(wing3);
    EQ(until(WING), 1);
    EQ(step_house, 10);
    EQ(step_other, 14);
    EQ(step_digits, 16);
    EQ(step_outs, 4);
    EQ(gone(9) == 16 && gone(11) == 16 && gone(15) == 16 && gone(17) == 16, 1);
}

static void solving_with_guesses(void)
{
    set(guess1);
    EQ(solve(), 1);
    EQ(open, 0);
    EQ(guesses > 0, 1);
    set(guess6);
    EQ(solve(), 1);
    EQ(guesses > 1, 1);
    set(easy23);
    EQ(solve(), 1);
    EQ(guesses, 0);
    EQ(same(solved23), 1);
    set(wing2);
    EQ(solve(), 1);
    EQ(guesses, 0);
}

static void counting_solutions(void)
{
    static char s[82];

    set(easy23);
    EQ(solutions(), 1);
    EQ(memcmp(digit, solved, 81), 0);
    EQ(same(solved23), 1);
    set(guess2);
    EQ(solutions(), 1);
    strcpy(s, guess2);
    s[0] = '.';
    s[5] = '.';
    s[9] = '.';
    set(s);
    EQ(solutions(), 2);
    memset(given, 0, 81);
    start(given);
    EQ(solutions(), 2);
    strcpy(s, solved23);                /* a cell that nothing fits in */
    s[0] = '.';
    s[1] = '.';
    s[80] = '.';
    s[8] = '5';
    EQ(set(s), 0);
    strcpy(s, easy23);
    s[80] = '1';
    set(s);
    EQ(solutions(), 0);
}

static void grades(void)
{
    static char s[82];

    strcpy(s, easy23);
    s[80] = '2';
    s[79] = '6';
    set(s);
    EQ(open, 81 - 24);
    EQ(grade(), EASY);
    set(pair1);
    EQ(grade(), MEDIUM);
    set(pair2);
    EQ(grade(), MEDIUM);
    set(triple3);
    EQ(grade(), HARD);
    set(wing2);
    EQ(grade(), HARD);
    set(guess1);
    EQ(grade(), GUESS);
}

/* Each step of every puzzle against its solution, and that the quick way through the
 * singles comes to the same end. */
static void no_step_is_wrong(void)
{
    static const char* const all[] = {
        easy23, triple1, triple2, triple3, wing1, wing2, wing3, pair1, pair2,
        guess1, guess2, guess6
    };
    static unsigned char known[81], end[81];
    unsigned char i, k, wrong = 0, hardest_step;

    for (i = 0; i < 12; ++i) {
        set(all[i]);
        EQ(solutions(), 1);
        memcpy(known, solved, 81);
        set(all[i]);
        hardest_step = 0;
        while (find_step(WING)) {
            if (step_kind > hardest_step) {
                hardest_step = step_kind;
            }
            apply_step();
            for (k = 0; k < 81; ++k) {
                if (digit[k] ? digit[k] != known[k] : !(candidates(k) & bit(known[k]))) {
                    ++wrong;
                }
            }
        }
        memcpy(end, digit, 81);
        set(all[i]);
        reason(WING);
        EQ(memcmp(end, digit, 81), 0);
        EQ(hardest, hardest_step < POINTING ? 0 : hardest_step);
    }
    EQ(wrong, 0);
}

/* ---- making puzzles ---- */

static unsigned char count_given(void)
{
    unsigned char i, n = 0;

    for (i = 0; i < 81; ++i) {
        n += puzzle[i] != 0;
    }
    return n;
}

/* The puzzle has one solution, which is the answer. */
static unsigned char is_sound(void)
{
    return start(puzzle) && solutions() == 1 && memcmp(solved, answer, 81) == 0;
}

static unsigned char grade_of(const unsigned char* p)
{
    start(p);
    return grade();
}

static void a_full_board(void)
{
    static unsigned char first[81];
    unsigned char h, i;
    unsigned all;

    RNDSEED = 77;
    fill();
    memcpy(first, digit, 81);
    for (h = 0; h < 27; ++h) {
        all = 0;
        for (i = 0; i < 9; ++i) {
            all |= bit(digit[houses[h * 9 + i]]);
        }
        EQ(all, 511);
    }
    fill();
    EQ(memcmp(first, digit, 81) != 0, 1);
}

static void an_easy_puzzle(void)
{
    unsigned char i;

    for (i = 0; i < 5; ++i) {
        EQ(attempt(EASY), 1);
        EQ(count_given() >= 36, 1);
        EQ(count_given() <= 37, 1);
        EQ(is_sound(), 1);
        EQ(grade_of(puzzle), EASY);
    }
}

static void a_medium_puzzle(void)
{
    unsigned char i;

    for (i = 0; i < 40 && !attempt(MEDIUM); ++i) {
        ;
    }
    EQ(i < 40, 1);
    EQ(is_sound(), 1);
    EQ(grade_of(puzzle), MEDIUM);
}

/* Another look: digits, rows, columns, and turned over. */
static void another_look(void)
{
    static unsigned char before[81];
    unsigned char kind;

    for (kind = 1; kind < 16; kind <<= 1) {
        set(wing1);
        memcpy(puzzle, given, 81);
        memcpy(before, given, 81);
        change(kind);
        EQ(memcmp(puzzle, before, 81) != 0, 1);
        EQ(count_given(), 28);
        EQ(start(puzzle), 1);
        EQ(solutions(), 1);
        EQ(grade_of(puzzle), HARD);
    }
}

static void stored_puzzles(void)
{
    unsigned char i;

    for (i = 0; i < STORED; ++i) {
        EQ(set(stored[i]), 1);
        EQ(solutions(), 1);
        EQ(grade_of(given), i < 4 ? EASY : i < 8 ? MEDIUM : HARD);
    }
}

/* Without any time it is a stored one, but never as it is stored. */
static void when_the_time_is_over(void)
{
    static unsigned char last[81];
    unsigned char want;

    patience = 0;
    for (want = EASY; want <= HARD; ++want) {
        EQ(make_puzzle(want), 1);
        EQ(is_sound(), 1);
        EQ(grade_of(puzzle), want);
        memcpy(last, puzzle, 81);
        EQ(make_puzzle(want), 1);
        EQ(memcmp(puzzle, last, 81) != 0, 1);
    }
}

static void a_key_ends_the_making(void)
{
    patience = 60000u;
    press = 5;
    EQ(make_puzzle(HARD), 0);
    EQ(press, 0);
}

/* ---- the game ---- */

/* Begin a game with this puzzle. */
static void play(const char* s)
{
    set(s);
    memcpy(puzzle, given, 81);
    solutions();
    memcpy(answer, solved, 81);
    begin_game();
}

static void entries(void)
{
    play(easy23);
    EQ(enter(0, 3), 0);                 /* given */
    EQ(entry[0], 5);
    EQ(enter(1, 7), 1);
    EQ(entry[1], 7);
    EQ(enter(1, 0), 1);
    EQ(entry[1], 0);
    EQ(enter(1, 0), 0);
}

static void notes_by_hand(void)
{
    play(easy23);
    EQ(note(1, 3), 1);
    EQ(note(1, 9), 1);
    EQ(notes(1), 4 | 256);
    EQ(note(1, 3), 1);
    EQ(notes(1), 256);
    EQ(note(0, 3), 0);
    enter(1, 7);
    EQ(note(1, 3), 0);
    EQ(notes(1), 256);
}

static void notes_follow_entries(void)
{
    play(easy23);
    note(1, 4);
    note(8, 4);
    note(10, 4);
    note(80 - 9, 4);
    enter(7, 4);
    EQ(notes(1), 0);
    EQ(notes(8), 0);
    EQ(notes(10), 8);
    EQ(undo(), 1);
    EQ(entry[7], 0);
    EQ(notes(1), 8);
    EQ(notes(8), 8);
}

static void filled_in_notes(void)
{
    unsigned char i, wrong = 0;

    play(pair1);
    note(0, 9);
    note(0, 5);
    fill_notes();
    set(pair1);
    for (i = 0; i < 81; ++i) {
        wrong += notes(i) != candidates(i);
    }
    EQ(wrong, 0);
    undo();
    EQ(notes(0), 256 | 16);
    EQ(notes(1), 0);
}

static void taking_back(void)
{
    unsigned char i;

    play(easy23);
    EQ(undo(), 0);
    for (i = 0; i < 41; ++i) {
        note(1, i % 9 + 1);             /* 1 to 9 four times over, and then 1 to 5 */
    }
    EQ(notes(1), 31);
    for (i = 0; i < 40; ++i) {
        EQ(undo(), 1);
    }
    EQ(undo(), 0);
    EQ(notes(1), 1);
}

static void wrong_entries(void)
{
    play(easy23);
    enter(1, 5);                        /* 5 is given beside it */
    find_clashes();
    EQ(clash[1], 1);
    EQ(clash[0], 1);
    EQ(clash[5], 0);
    EQ(clash[2], 0);
    enter(1, 3);                        /* 7 is right */
    find_clashes();
    EQ(clash[1], 0);
    EQ(clash[0], 0);
    EQ(wrong[1], 0);
    check();
    EQ(wrong[1], 1);
    EQ(wrong[0], 0);
    enter(1, 7);
    EQ(wrong[1], 0);
    check();
    EQ(wrong[1], 0);
}

static void the_end(void)
{
    unsigned char i;

    play(easy23);
    for (i = 0; i < 81; ++i) {
        EQ(is_solved(), i == 80);       /* the last one is given */
        enter(i, answer[i]);
    }
    EQ(is_solved(), 1);
    hint();
    EQ(hinted, 0);
}

static void a_hint_for_a_digit(void)
{
    unsigned char i, k;

    play(easy23);
    hint();
    EQ(hinted, STEP);
    EQ(entry[14], 0);
    EQ(hint_marks(14), 1);              /* the whole box */
    EQ(hint_marks(3), 1);
    EQ(hint_marks(15), 0);
    STREQ(told[0], "ONLY PLACE");
    STREQ(told[1], "In box 2 one");
    for (i = 0; i < TOLD; ++i) {
        for (k = 0; told[i][k]; ++k) {
            EQ(told[i][k] == '3', 0);
        }
    }
    hint();
    EQ(hinted, 0);
    EQ(entry[14], 3);
    undo();
    EQ(entry[14], 0);
}

/* Enter what single candidates and only places give, up to the first other step. */
static void up_to_a_hard_step(const char* s)
{
    play(s);
    for (;;) {
        hint();
        if (step_kind >= POINTING) {
            hinted = 0;
            return;
        }
        hint();
    }
}

static void a_hint_that_rules_out(void)
{
    unsigned char kind, house, first;
    unsigned what;

    up_to_a_hard_step(pair1);
    fill_notes();
    hint();
    kind = step_kind;
    house = step_house;
    first = step_out[0];
    what = step_gone[0];
    EQ(kind, POINTING);
    EQ(notes(first) & what, what);
    hint();
    EQ(notes(first) & what, 0);
    hint();
    EQ(step_kind != kind || step_house != house || step_out[0] != first, 1);
    hinted = 0;
    fill_notes();                       /* they stay away */
    EQ(notes(first) & what, 0);
}

static void what_the_notes_show(void)
{
    unsigned char first, i;
    unsigned what;

    up_to_a_hard_step(pair1);
    fill_notes();
    hint();
    first = step_out[0];
    what = step_gone[0];
    hinted = 0;
    for (i = 0; i < step_outs; ++i) {
        note(step_out[i], digit_of(step_gone[i]));
    }
    hint();
    EQ(step_out[0] != first || step_gone[0] != what, 1);
    /* but empty cells show nothing */
    up_to_a_hard_step(pair1);
    hint();
    EQ(step_out[0], first);
}

static void wrong_notes_do_no_harm(void)
{
    unsigned char i, n;

    play(pair2);
    fill_notes();
    for (i = 0; i < 81; ++i) {
        if (!entry[i] && notes(i) & bit(answer[i])) {
            note(i, answer[i]);
        }
    }
    for (n = 0; n < 200 && !is_solved(); ++n) {
        hint();
        EQ(hinted == STEP, 1);
        hint();
    }
    EQ(is_solved(), 1);
}

static void a_hint_after_an_error(void)
{
    play(easy23);
    enter(1, 4);
    step_digits = 0;                    /* as at the start, before any step */
    hint();
    EQ(hinted, ERROR);
    EQ(wrong[1], 0);
    STREQ(told[0], "WRONG ENTRY");
    hint();
    EQ(hinted, 0);
    EQ(wrong[1], 1);
    EQ(entry[1], 4);
}

static void a_hint_without_a_step(void)
{
    unsigned char i, n = 0, before = 0;

    play(guess1);
    do {
        hint();
        if (hinted == STEP) {
            hint();
        }
    } while (hinted == 0);
    EQ(hinted, NOSTEP);
    STREQ(told[0], "NO STEP HELPS");
    for (i = 0; i < 81; ++i) {
        before += entry[i] != 0;
    }
    hint();
    for (i = 0; i < 81; ++i) {
        n += entry[i] != 0;
        EQ(entry[i] == 0 || entry[i] == answer[i], 1);
    }
    EQ(n, before + 1);
}

/* Hints alone solve the hardest, and every text fits. */
static void only_hints(void)
{
    static const char* const all[] = { triple1, triple2, triple3, wing1, wing2, wing3 };
    unsigned char i, k, n;

    for (i = 0; i < 6; ++i) {
        play(all[i]);
        for (n = 0; n < 200 && !is_solved(); ++n) {
            hint();
            EQ(hinted, STEP);
            for (k = 0; k < TOLD; ++k) {
                EQ(strlen(told[k]) < 16, 1);
            }
            hint();
        }
        EQ(is_solved(), 1);
    }
}

/* The longest texts of each kind. */
static void reasons(void)
{
    step_house = 11;
    step_other = 13;
    step_count = 3;
    step_hidden = 0;
    step_digits = 16;
    step_kind = SINGLE;
    tell(STEP);
    STREQ(told[0], "SINGLE");
    step_kind = ONLY;
    tell(STEP);
    STREQ(told[1], "In column 3 one");
    step_kind = POINTING;
    step_other = 20;
    tell(STEP);
    STREQ(told[0], "POINTING TRIPLE");
    STREQ(told[1], "5 of column 3");
    STREQ(told[3], "box 3, so");
    step_kind = PAIR;
    step_digits = 18;
    tell(STEP);
    STREQ(told[2], "column 3 have");
    STREQ(told[3], "only 2 and 5.");
    step_kind = TRIPLE;
    step_digits = 256 + 18;
    tell(STEP);
    STREQ(told[0], "TRIPLE");
    STREQ(told[3], "only 2, 5, 9.");
    step_hidden = 1;
    tell(STEP);
    STREQ(told[0], "HIDDEN TRIPLE");
    STREQ(told[1], "In column 3 the");
    STREQ(told[2], "digits 2, 5, 9");
    STREQ(told[3], "fit three cells");
    step_kind = WING;
    step_digits = 4;
    step_other = 13;
    tell(STEP);
    STREQ(told[0], "X-WING");
    STREQ(told[1], "Columns 3 and 5");
    STREQ(told[2], "have the 3 in");
    STREQ(told[4], "rows, so not");
}

static void the_machine_goes_on(void)
{
    unsigned char n;

    play(guess1);
    enter(0, answer[0] == 1 ? 2 : 1);
    enter(2, answer[2]);
    begin_solving();
    EQ(entry[0], 0);
    EQ(entry[2], answer[2]);
    for (n = 0; n < 200 && !is_solved(); ++n) {
        go_on();
    }
    EQ(is_solved(), 1);
    undo();                             /* all at once */
    EQ(entry[0] != 0, 1);
    EQ(is_solved(), 0);
}

int main(void)
{
    set_up();
    patience = 60000u;
    RUN(setting_a_digit);
    RUN(the_same_digit_twice);
    RUN(a_single_candidate);
    RUN(an_only_place);
    RUN(only_places_in_lines);
    RUN(pointing);
    RUN(pointing_from_a_line);
    RUN(a_naked_pair);
    RUN(a_hidden_pair);
    RUN(triples);
    RUN(a_triple_of_twos);
    RUN(x_wings);
    RUN(solving_with_guesses);
    RUN(counting_solutions);
    RUN(grades);
    RUN(no_step_is_wrong);
    RUN(a_full_board);
    RUN(an_easy_puzzle);
    RUN(a_medium_puzzle);
    RUN(another_look);
    RUN(stored_puzzles);
    RUN(when_the_time_is_over);
    RUN(a_key_ends_the_making);
    RUN(entries);
    RUN(notes_by_hand);
    RUN(notes_follow_entries);
    RUN(filled_in_notes);
    RUN(taking_back);
    RUN(wrong_entries);
    RUN(the_end);
    RUN(a_hint_for_a_digit);
    RUN(a_hint_that_rules_out);
    RUN(what_the_notes_show);
    RUN(wrong_notes_do_no_harm);
    RUN(a_hint_after_an_error);
    RUN(a_hint_without_a_step);
    RUN(only_hints);
    RUN(reasons);
    RUN(the_machine_goes_on);
    return test_end();
}
