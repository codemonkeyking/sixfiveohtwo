/* game.h: a game of sudoku, for ../../bin/sudoku.c: what the person entered and noted,
 * and hints. It needs solver.h and maker.h, and knows neither page nor keys. */

static unsigned char entry[81];         /* the digits on the board, also the given ones */
static unsigned char notelow[81];       /* the person's candidates, as low and high */
static unsigned char notehigh[81];
static unsigned char wrong[81];         /* marked as wrong */

/* What hints ruled out so far. It is so in the only solution, so it stays. */
static unsigned char ruledlow[81];
static unsigned char ruledhigh[81];

/* ---- undo ---- */

/* The last states in bank 1, behind the levels of solver.h: entry and notes. */
#define UNDOS   40
#define UNDO    0x7D00u

static unsigned char undos;     /* how many there are, */
static unsigned char undo_next; /* and where the next one goes */
static unsigned char solving;   /* all that the solver does is one change */

static void keep_state(void)
{
    unsigned to = UNDO + undo_next * 243;

    if (solving) {
        return;
    }
    mm_stash(entry, 1, to, 81);
    mm_stash(notelow, 1, to + 81, 81);
    mm_stash(notehigh, 1, to + 162, 81);
    undo_next = undo_next == UNDOS - 1 ? 0 : undo_next + 1;
    if (undos < UNDOS) {
        ++undos;
    }
}

/* 0 if there is nothing to take back. */
static unsigned char undo(void)
{
    static unsigned char was[81];
    unsigned char i;
    unsigned from;

    if (!undos) {
        return 0;
    }
    --undos;
    undo_next = undo_next ? undo_next - 1 : UNDOS - 1;
    from = UNDO + undo_next * 243;
    memcpy(was, entry, 81);
    mm_fetch(entry, 1, from, 81);
    mm_fetch(notelow, 1, from + 81, 81);
    mm_fetch(notehigh, 1, from + 162, 81);
    for (i = 0; i < 81; ++i) {
        if (entry[i] != was[i]) {
            wrong[i] = 0;
        }
    }
    return 1;
}

/* ---- entries and notes ---- */

static unsigned char hinted;    /* what the last hint told, or 0 */

static void begin_game(void)
{
    memcpy(entry, puzzle, 81);
    memset(notelow, 0, 81);
    memset(notehigh, 0, 81);
    memset(ruledlow, 0, 81);
    memset(ruledhigh, 0, 81);
    memset(wrong, 0, 81);
    undos = 0;
    solving = 0;
    hinted = 0;
}

static unsigned notes(unsigned char at)
{
    return notelow[at] | notehigh[at] << 8;
}

static void unnote(unsigned char at, unsigned gone)
{
    notelow[at] &= ~gone;
    notehigh[at] &= ~(gone >> 8);
}

/* Enter a digit, or none with 0. The result is 0 if that changes nothing. */
static unsigned char enter(unsigned char at, unsigned char d)
{
    unsigned char i;

    if (puzzle[at] || entry[at] == d) {
        return 0;
    }
    keep_state();
    entry[at] = d;
    wrong[at] = 0;
    if (d) {
        for (i = 0; i < 9; ++i) {
            unnote(houses[inrow[at] + i], bit(d));
            unnote(houses[incolumn[at] + i], bit(d));
            unnote(houses[inbox[at] + i], bit(d));
        }
    }
    return 1;
}

/* Note a candidate, or take it away. */
static unsigned char note(unsigned char at, unsigned char d)
{
    if (entry[at]) {
        return 0;
    }
    keep_state();
    notelow[at] ^= bit(d);
    notehigh[at] ^= bit(d) >> 8;
    return 1;
}

static unsigned char clash[81];         /* its digit is in one of its houses twice */

#include "game.asm"

void find_clashes(void);

/* All candidates of the empty cells, but for those that hints ruled out. */
static void fill_notes(void)
{
    unsigned char i, k;
    unsigned taken;

    keep_state();
    for (i = 0; i < 81; ++i) {
        if (!entry[i]) {
            taken = 0;
            for (k = 0; k < 9; ++k) {
                taken |= bit(entry[houses[inrow[i] + k]]) | bit(entry[houses[incolumn[i] + k]])
                        | bit(entry[houses[inbox[i] + k]]);
            }
            notelow[i] = ~taken & ~ruledlow[i];
            notehigh[i] = ~(taken >> 8) & ~ruledhigh[i] & 1;
        }
    }
}

static unsigned char is_wrong(unsigned char at)
{
    return entry[at] && entry[at] != answer[at];
}

static void check(void)
{
    unsigned char i;

    for (i = 0; i < 81; ++i) {
        wrong[i] = is_wrong(i);
    }
}

static unsigned char is_solved(void)
{
    return memcmp(entry, answer, 81) == 0;
}

/* ---- hints ---- */

#define STEP    1               /* the next step, */
#define ERROR   2               /* that an entry is wrong, */
#define NOSTEP  3               /* or that no step helps */

#define TOLD    6               /* lines of at most 15 characters */
static char told[TOLD][16];

static char* house_name(char* s, unsigned char h)
{
    sprintf(s, h < COLUMNS ? "row %d" : h < BOXES ? "column %d" : "box %d", h % 9 + 1);
    return s;
}

/* The digits of a step: 2 and 5, or 2, 5, 9. */
static char* digit_names(char* s)
{
    unsigned char d[3], n = 0, i;

    for (i = 1; i < 10; ++i) {
        if (step_digits & bit(i)) {
            d[n++] = i;
        }
    }
    if (n == 2) {
        sprintf(s, "%d and %d", d[0], d[1]);
    } else {
        sprintf(s, "%d, %d, %d", d[0], d[1], d[2]);
    }
    return s;
}

/* Put what a hint says into told. A digit that is to be set stays a secret. */
static void tell(unsigned char what)
{
    char s[16];
    unsigned char i, d, three = step_kind == TRIPLE;

    for (i = 0; i < TOLD; ++i) {
        told[i][0] = 0;
    }
    if (what == ERROR) {
        strcpy(told[0], "WRONG ENTRY");
        strcpy(told[1], "Some entry is");
        strcpy(told[2], "not right.");
        return;
    }
    if (what == NOSTEP) {
        strcpy(told[0], "NO STEP HELPS");
        strcpy(told[1], "Only a guess is");
        strcpy(told[2], "left.");
        return;
    }
    d = digit_of(step_digits);
    house_name(s, step_house);
    switch (step_kind) {
    case SINGLE:
        strcpy(told[0], "SINGLE");
        strcpy(told[1], "The marked cell");
        strcpy(told[2], "can have only");
        strcpy(told[3], "one digit.");
        break;
    case ONLY:
        strcpy(told[0], "ONLY PLACE");
        sprintf(told[1], "In %s one", s);
        strcpy(told[2], "digit has only");
        strcpy(told[3], "one place left.");
        break;
    case POINTING:
        strcpy(told[0], step_count == 3 ? "POINTING TRIPLE" : "POINTING PAIR");
        sprintf(told[1], "%d of %s", d, s);
        strcpy(told[2], "must be in");
        sprintf(told[3], "%s, so", house_name(s, step_other));
        strcpy(told[4], "not elsewhere");
        strcpy(told[5], "in it.");
        break;
    case WING:
        i = step_house < COLUMNS;
        strcpy(told[0], "X-WING");
        sprintf(told[1], "%s %d and %d", i ? "Rows" : "Columns", step_house % 9 + 1,
                step_other % 9 + 1);
        sprintf(told[2], "have the %d in", d);
        strcpy(told[3], "the same two");
        sprintf(told[4], "%s, so not", i ? "columns" : "rows");
        strcpy(told[5], "elsewhere.");
        break;
    default:
        if (step_hidden) {
            strcpy(told[0], three ? "HIDDEN TRIPLE" : "HIDDEN PAIR");
            sprintf(told[1], "In %s the", s);
            sprintf(told[2], "digits %s", digit_names(s));
            strcpy(told[3], three ? "fit three cells" : "fit two cells,");
            strcpy(told[4], "so nothing else");
            strcpy(told[5], "goes there.");
        } else {
            strcpy(told[0], three ? "TRIPLE" : "PAIR");
            strcpy(told[1], three ? "Three cells of" : "Two cells of");
            sprintf(told[2], "%s have", s);
            sprintf(told[3], "only %s.", digit_names(s));
            strcpy(told[4], "No other cell");
            strcpy(told[5], "there has them.");
        }
    }
}

/* Does a hint mark this cell? */
static unsigned char hint_marks(unsigned char at)
{
    if (hinted != STEP) {
        return 0;
    }
    if (step_kind == ONLY) {
        return memchr(houses + step_house * 9, at, 9) != NULL;
    }
    return memchr(step_cells, at, step_count) != NULL;
}

/* Do the notes show already that the step rules nothing out? A cell without any shows
 * nothing. */
static unsigned char is_seen(void)
{
    unsigned char i;

    for (i = 0; i < step_outs; ++i) {
        if (!notes(step_out[i]) || (notes(step_out[i]) & step_gone[i])) {
            return 0;
        }
    }
    return 1;
}

static void keep_ruled(void)
{
    unsigned char i, at;

    for (i = 0; i < step_outs; ++i) {
        at = step_out[i];
        ruledlow[at] |= step_gone[i];
        ruledhigh[at] |= step_gone[i] >> 8;
    }
}

/* Find what to tell: a step from what is on the board, not from the notes. */
static void look(void)
{
    unsigned char i;

    for (i = 0; i < 81; ++i) {
        if (is_wrong(i)) {
            hinted = ERROR;
            return;
        }
    }
    start(entry);
    for (i = 0; i < 81; ++i) {
        low[i] &= ~ruledlow[i];
        high[i] &= ~ruledhigh[i];
    }
    while (find_step(WING)) {
        if (step_kind < POINTING || !is_seen()) {
            hinted = STEP;
            return;
        }
        keep_ruled();
        apply_step();
    }
    hinted = NOSTEP;
}

static void carry_out(void)
{
    unsigned char i, at;

    if (hinted == ERROR) {
        check();
    } else if (hinted == NOSTEP) {
        at = fewest();
        enter(at, answer[at]);
    } else if (step_kind < POINTING) {
        enter(step_cells[0], digit_of(step_digits));
    } else {
        keep_state();
        keep_ruled();
        for (i = 0; i < step_outs; ++i) {
            unnote(step_out[i], step_gone[i]);
        }
    }
    hinted = 0;
}

/* Tell the next step, and when it was told carry it out. */
static void hint(void)
{
    if (hinted) {
        carry_out();
    } else if (!is_solved()) {
        look();
        tell(hinted);
    }
}

/* ---- the machine solves ---- */

/* From here on all is one change, until solving is 0 again. */
static void begin_solving(void)
{
    unsigned char i;

    keep_state();
    solving = 1;
    hinted = 0;
    for (i = 0; i < 81; ++i) {
        if (is_wrong(i)) {
            enter(i, 0);
        }
    }
}

/* One step, which told describes. */
static void go_on(void)
{
    look();
    tell(hinted);
    carry_out();
}
