/* sudoku.c - sudoku, with a solver that reasons (ADR 0200).
 *
 * sudoku makes an easy, a medium or a hard puzzle, and sudoku file takes one from a
 * file: 81 cells in rows, with a dot or 0 for an empty one. The arrows or the mouse
 * choose a cell, a digit goes into it, and 0 empties it. P switches to candidates and
 * back, A fills in all candidates, F and a digit highlight it, C marks what is wrong,
 * U takes a change back, H gives a hint and H again carries it out, S lets the machine
 * solve until a key is pressed, N begins a new puzzle and Q quits.
 *
 * The solver, the maker of puzzles and the game are in ../lib/sudoku. */
#include <stdio.h>
#include <string.h>
#include <six.h>
#include <text.h>

#include "../lib/sudoku/solver.h"
#include "../lib/sudoku/maker.h"
#include "../lib/sudoku/game.h"

#define JIFFY   17050
#define TIME    2700            /* ticks for a puzzle to be made, 45 seconds */

static unsigned char cursor = 40;
static unsigned char noting;    /* digit keys are for candidates */
static unsigned char lit;       /* the digit that is highlighted */
static unsigned char level;     /* the grade of the puzzle, 0 when there is none */
static unsigned char quit;
static unsigned char paged;     /* the page is there */

/* ---- the page ---- */

#define PANELX  200
#define SIZE    20              /* pixels of a cell */
#define WIDTH   320

/* The colors. */
#define EMPTY   16              /* the ground of a cell, */
#define GIVEN   17              /* of one that was given, */
#define MARKED  18              /* of one in a hint, */
#define FOUND   19              /* and of one with the highlighted digit */
#define RULE    20
#define DARK    21              /* digits that were given, */
#define BLUE    22              /* and entered */
#define SMALL   23
#define CURSOR  24
#define RED     25
#define PAPER   26
#define INK     27
#define DIM     28
#define KEYS    29
#define ALARM   30
#define COLORS  15

static const unsigned char colors[COLORS][4] = {
    { 250, 248, 240, 255 }, { 204, 206, 214, 255 }, { 255, 214, 130, 255 },
    { 168, 224, 176, 255 }, { 60, 64, 84, 255 }, { 16, 18, 28, 255 },
    { 30, 74, 190, 255 }, { 84, 88, 104, 255 }, { 232, 110, 20, 255 },
    { 206, 24, 36, 255 }, { 20, 24, 34, 255 }, { 226, 228, 234, 255 },
    { 138, 146, 164, 255 }, { 255, 196, 84, 255 }, { 255, 120, 96, 255 }
};

/* Digits of 16x16 pixels in bank 1, a byte for each, in both colors. */
#define FONT    0xF800u
#define DARKS   0x3000u
#define BLUES   0xA300u

static void load_digits(void)
{
    static unsigned char glyphs[72];
    static unsigned char dark[32], blue[32];    /* two rows, which are the same */
    unsigned char i, k, row, on;
    unsigned to = 0;

    mm_fetch(glyphs, 1, FONT + ('1' - ' ') * 8, 72);
    for (i = 0; i < 72; ++i) {
        row = glyphs[i];
        for (k = 0; k < 16; k += 2) {
            on = row & 128;
            row <<= 1;
            dark[k] = dark[k + 1] = on ? DARK : 0;
            blue[k] = blue[k + 1] = on ? BLUE : 0;
        }
        memcpy(dark + 16, dark, 16);
        memcpy(blue + 16, blue, 16);
        mm_stash(dark, 1, DARKS + to, 32);
        mm_stash(blue, 1, BLUES + to, 32);
        to += 32;
    }
}

/* Where a row or column of cells begins on the page: thin lines between them, and
 * thick ones around the boxes. */
static const unsigned char edge[9] = { 4, 25, 46, 69, 90, 111, 134, 155, 176 };

/* What a cell looks like, so that only what changed is drawn. */
#define F_GIVEN  1
#define F_CURSOR 2
#define F_MARKED 4
#define F_WRONG  8
#define F_CLASH  16
#define F_FOUND  32
#define UNKNOWN  255

static unsigned char shown[81];         /* the digit, */
static unsigned char shownlow[81];      /* the candidates, */
static unsigned char shownhigh[81];
static unsigned char looks[81];         /* and the flags */

static void draw_cell(unsigned char at, unsigned char flags)
{
    unsigned char r = inrow[at] / 9, d = entry[at], i;
    unsigned char x = edge[at - inrow[at]], y = edge[r], px, py;
    unsigned mask;
    char s[2];

    k_frect(x, y, x + SIZE - 1, y + SIZE - 1,
            flags & F_MARKED ? MARKED : flags & F_FOUND && d ? FOUND
            : flags & F_GIVEN ? GIVEN : EMPTY);
    if (d) {
        mm_rectkey(1, (flags & F_GIVEN ? DARKS : BLUES) + (d - 1) * 256, 16,
                   2, (unsigned)(y + 2) * WIDTH + x + 2, WIDTH, 16, 16, 0);
        if (flags & F_FOUND) {
            k_rect(x + 2, y + 2, x + SIZE - 3, y + SIZE - 3, RULE);
        }
        if (flags & F_CLASH) {
            k_frect(x + 3, y + SIZE - 4, x + SIZE - 4, y + SIZE - 3, RED);
        }
        if (flags & F_WRONG) {
            k_line(x + 2, y + SIZE - 3, x + SIZE - 3, y + 2, RED);
            k_line(x + 3, y + SIZE - 3, x + SIZE - 3, y + 3, RED);
        }
    } else {
        s[1] = 0;
        for (i = 0, mask = notes(at); mask; ++i, mask >>= 1) {
            if (mask & 1) {
                px = x + 3 + i % 3 * 6;
                py = y + 2 + i / 3 * 6;
                if (i + 1 == lit) {
                    k_frect(px - 1, py - 1, px + 3, py + 5, RULE);
                }
                s[0] = '1' + i;
                text_small(px, py, s, i + 1 == lit ? EMPTY : SMALL);
            }
        }
    }
    if (flags & F_CURSOR) {
        k_rect(x, y, x + SIZE - 1, y + SIZE - 1, CURSOR);
        k_rect(x + 1, y + 1, x + SIZE - 2, y + SIZE - 2, CURSOR);
    }
}

static void show_cell(unsigned char at)
{
    unsigned char d = entry[at], flags = puzzle[at] ? F_GIVEN : 0;

    if (at == cursor) {
        flags |= F_CURSOR;
    }
    if (hinted && hint_marks(at)) {
        flags |= F_MARKED;
    }
    if (wrong[at]) {
        flags |= F_WRONG;
    }
    if (clash[at]) {
        flags |= F_CLASH;
    }
    if (lit && (d ? d == lit : (notes(at) & bit(lit)) != 0)) {
        flags |= F_FOUND;
    }
    if (flags != looks[at] || d != shown[at] || notelow[at] != shownlow[at]
            || notehigh[at] != shownhigh[at]) {
        draw_cell(at, flags);
        looks[at] = flags;
        shown[at] = d;
        shownlow[at] = notelow[at];
        shownhigh[at] = notehigh[at];
    }
}

static void show_board(void)
{
    unsigned char at;

    find_clashes();
    for (at = 0; at < 81; ++at) {
        show_cell(at);
    }
}

/* Highlight another digit. A cell can have both the old and the new one. */
static void light(unsigned char d)
{
    unsigned char at;

    for (at = 0; at < 81; ++at) {
        if (looks[at] & F_FOUND) {
            looks[at] = UNKNOWN;
        }
    }
    lit = d;
}

/* Write a line of the panel: 15 characters, and nothing behind them. */
static void say(unsigned char row, const char* s, unsigned char color)
{
    static char blank[16];
    unsigned char n = 15 - text_width(s) / 8;

    text_put(PANELX, row * 8, s, color);
    memset(blank, ' ', n);
    blank[n] = 0;
    text_put(PANELX + 8 * (15 - n), row * 8, blank, color);
}

#define R_LEVEL 2
#define R_MODE  3
#define R_TOLD  5
#define R_MORE  11
#define R_KEYS  14

static void show_keys(void)
{
    static const char* const keys[10] = {
        "{1}-{9} set", "{0} empty", "{P}encil marks", "{A}ll candidates", "{F}ind a digit",
        "{C}heck", "{U}ndo", "{H}int", "{S}olve", "{N}ew     {Q}uit"
    };
    unsigned char i;

    for (i = 0; i < 10; ++i) {
        say(R_KEYS + i, keys[i], DIM);
    }
}

static void clear_told(void)
{
    unsigned char i;

    for (i = R_TOLD; i <= R_MORE; ++i) {
        say(i, "", INK);
    }
}

static void show_told(void)
{
    unsigned char i;

    for (i = 0; i < TOLD; ++i) {
        say(R_TOLD + i, told[i], i ? INK : KEYS);
    }
}

static unsigned char telling;           /* the panel has a hint, or something else */

static void show_game(void)
{
    static const char* const names[5] = { "", "EASY", "MEDIUM", "HARD", "GUESS" };

    show_board();
    say(R_LEVEL, names[level], INK);
    say(R_MODE, noting ? "CANDIDATES" : "DIGITS", noting ? KEYS : INK);
    if (hinted || solving) {
        show_told();
        say(R_MORE, solving ? "Any key stops" : hinted == STEP ? "{H}: do it"
            : hinted == ERROR ? "{H}: show it" : "{H}: a digit", DIM);
        telling = 1;
        return;
    }
    if (telling) {
        clear_told();
        telling = 0;
    }
    if (level && is_solved()) {
        say(R_TOLD, "SOLVED", ALARM);
        telling = 1;
    }
}

/* ---- keys ---- */

#define K_LEFT  0x08            /* also Backspace */
#define K_DOWN  0x0E
#define K_UP    0x10
#define K_RIGHT 0x15
#define K_ESC   0x1B
#define K_DEL   0x7F
#define CLICK   0x01            /* the mouse, at cursor */

/* The key that the last frame brought, or 0. */
static unsigned char take_key(void)
{
    unsigned char k = KEYLAT;

    KEYLAT = 0;
    if (!(k & 0x80)) {
        return 0;
    }
    k &= 0x7F;
    return k >= 'A' && k <= 'Z' ? k + 32 : k;
}

/* While a puzzle is made or solved: Esc, and a sign that it goes on. */
static void watch(void)
{
    static unsigned last;
    static unsigned char dots;
    static char line[4];

    k_frame();
    if (take_key() == K_ESC) {
        stop = 1;
    }
    if (paged && ticks() - last > 20) {
        last = ticks();
        dots = dots == 3 ? 0 : dots + 1;
        memset(line, '.', dots);
        line[dots] = 0;
        say(R_TOLD + 1, line, INK);
    }
}

/* The row or column of cells at a place on the page, or 9. */
static unsigned char cell_at(unsigned char v)
{
    unsigned char i;

    for (i = 0; i < 9; ++i) {
        if (v >= edge[i] && v < edge[i] + SIZE) {
            break;
        }
    }
    return i;
}

/* The key or click of this frame, or 0. */
static unsigned char poll(void)
{
    unsigned char k, c, r;

    k_frame();
    k = take_key();
    if (k) {
        return k;
    }
    if (MOUHIT) {
        k = MOUHIT;
        c = MOUX < PANELX ? cell_at(MOUX) : 9;
        r = cell_at(MOUY);
        MOUHIT = 0;
        if ((k & MOULEFT) && c < 9 && r < 9) {
            cursor = r * 9 + c;
            return CLICK;
        }
    }
    TMRHALT = 0;                        /* until the next tick */
    TMRSTAT = 0;
    return 0;
}

static unsigned char wait_key(void)
{
    unsigned char k;

    do {
        k = poll();
    } while (!k);
    return k;
}

/* ---- commands ---- */

static void move(unsigned char k)
{
    unsigned char c = cursor - inrow[cursor], r = inrow[cursor];

    if (k == K_LEFT) {
        c = c ? c - 1 : 8;
    } else if (k == K_RIGHT) {
        c = c == 8 ? 0 : c + 1;
    } else if (k == K_UP) {
        r = r ? r - 9 : 72;
    } else {
        r = r == 72 ? 0 : r + 9;
    }
    cursor = r + c;
}

/* Ask for a grade and make a puzzle of it. */
static void new_puzzle(void)
{
    unsigned char k;

    for (;;) {
        level = 0;
        memset(puzzle, 0, 81);
        memset(answer, 0, 81);
        begin_game();
        light(0);
        noting = 0;
        show_game();
        clear_told();
        say(R_TOLD, "NEW PUZZLE", KEYS);
        say(R_TOLD + 2, "{1} Easy", INK);
        say(R_TOLD + 3, "{2} Medium", INK);
        say(R_TOLD + 4, "{3} Hard", INK);
        do {
            k = wait_key();
            if (k == 'q' || k == K_ESC) {
                quit = 1;
                return;
            }
        } while (k < '1' || k > '3');
        RNDSEED = (RNDSEED ^ ticks() * 40503u) | 1;
        clear_told();
        say(R_TOLD, "MAKING ONE", KEYS);
        say(R_TOLD + 3, "{Esc} stops", DIM);
        k -= '0';
        patience = k == HARD ? 0 : TIME;
        if (make_puzzle(k)) {
            level = k;
            begin_game();
            clear_told();
            return;
        }
    }
}

/* The solver goes on, a step a second, until a key or the end. */
static void let_solve(void)
{
    unsigned last;

    if (is_solved()) {
        return;
    }
    begin_solving();
    while (!is_solved()) {
        go_on();
        show_game();
        last = ticks();
        do {
            if (poll()) {
                solving = 0;
                return;
            }
        } while (ticks() - last < 60);
    }
    solving = 0;
}

static void find_digit(void)
{
    unsigned char k;

    clear_told();
    say(R_TOLD, "FIND", KEYS);
    say(R_TOLD + 1, "Which digit?", INK);
    say(R_TOLD + 2, "{0} for none", INK);
    telling = 1;
    k = wait_key();
    if (k >= '0' && k <= '9') {
        light(k - '0');
    }
}

static void command(unsigned char k)
{
    if (k == 'h') {
        hint();
        return;
    }
    hinted = 0;
    if (k == '.' || k == K_DEL) {
        k = '0';
    }
    if (k >= '0' && k <= '9') {
        k -= '0';
        if (noting && k) {
            note(cursor, k);
        } else {
            enter(cursor, k);
        }
        return;
    }
    switch (k) {
    case 'p':
        noting = !noting;
        break;
    case 'a':
        fill_notes();
        break;
    case 'f':
        find_digit();
        break;
    case 'c':
        check();
        break;
    case 'u':
        undo();
        break;
    case 's':
        let_solve();
        break;
    case 'n':
        new_puzzle();
        break;
    case 'q':
    case K_ESC:
        quit = 1;
        break;
    }
}

/* ---- the program ---- */

static void open_page(void)
{
    unsigned char i, a;

    for (i = 0; i < COLORS; ++i) {
        k_setpal(EMPTY + i, colors[i]);
    }
    text_load();
    text_keys(KEYS);
    load_digits();
    BANKSEL = 2;
    mm_fill(2, 0, 64000u, PAPER);
    text_paper(PAPER);
    k_frect(1, 1, 198, 198, RULE);
    for (i = 0; i < 9; ++i) {
        for (a = 0; a < 9; ++a) {
            k_frect(edge[a], edge[i], edge[a] + SIZE - 1, edge[i] + SIZE - 1, EMPTY);
        }
    }
    memset(looks, UNKNOWN, 81);
    say(0, "SUDOKU", KEYS);
    show_keys();
    MOUHIT = 0;
    KEYLAT = 0;
    paged = 1;
    k_graph();
}

static void play(void)
{
    unsigned char k, old;

    while (!quit) {
        show_game();
        for (;;) {                      /* a move changes two cells at most */
            old = cursor;
            k = wait_key();
            if (k == K_LEFT || k == K_RIGHT || k == K_UP || k == K_DOWN) {
                move(k);
            } else if (k != CLICK) {
                break;
            }
            show_cell(old);
            show_cell(cursor);
        }
        command(k);
    }
}

/* Read a puzzle. The result is 0 when what is wrong was printed. */
static unsigned char read_puzzle(const char* name)
{
    FILE* f = fopen(name, "r");
    int c;
    unsigned n = 0;
    unsigned char set = 0;

    if (f == NULL) {
        printf("sudoku: %s: cannot open\n", name);
        return 0;
    }
    while ((c = fgetc(f)) != EOF) {
        if (c == ' ' || c == '\n' || c == '\r' || c == '\t') {
            continue;
        }
        if (c != '.' && (c < '0' || c > '9')) {
            printf("sudoku: %s: %c is no cell\n", name, c);
            fclose(f);
            return 0;
        }
        if (n < 81) {
            puzzle[n] = c == '.' ? 0 : c - '0';
            set += puzzle[n] != 0;
        }
        ++n;
    }
    fclose(f);
    if (n != 81) {
        printf("sudoku: %s: %u cells, not 81\n", name, n);
        return 0;
    }
    if (set < 17) {
        printf("sudoku: %s: %d digits, fewer than 17\n", name, set);
        return 0;
    }
    n = start(puzzle) ? solutions() : 0;
    if (stop) {
        return 0;
    }
    if (n != 1) {
        printf("sudoku: %s: %s solution\n", name, n ? "more than one" : "no");
        return 0;
    }
    memcpy(answer, solved, 81);
    start(puzzle);
    level = grade();
    return 1;
}

int main(int argc, char* argv[])
{
    unsigned char color = k_getcol();

    if (argc > 2 || (argc == 2 && argv[1][0] == '-')) {
        printf("sudoku: %s\nusage: sudoku [file]\n", argv[argc - 1]);
        return 1;
    }
    set_up();
    TMRPER = JIFFY;
    TMRCTL = TMRRUN;
    KEYLAT = 0;
    if (argc == 2 && !read_puzzle(argv[1])) {
        TMRCTL = 0;
        return 1;
    }
    open_page();
    if (level) {
        begin_game();
    } else {
        new_puzzle();
    }
    play();
    TMRCTL = 0;
    KEYLAT = 0;
    k_text();
    k_setcol(color);
    k_cls();
    return 0;
}
