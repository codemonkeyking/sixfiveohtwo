/* quarry.c: a game of falling blocks on the text page, through six.h
 * (ADR 0195).
 *
 * Run it from the OS shell as `quarry`. Cut stones of four blocks fall into a
 * pit, and a row without a gap goes away. Left and Right or A and D move a
 * stone, Up or W turns it, Down or S lowers it, and Space drops it. P pauses,
 * and Esc or q returns to the shell.
 *
 * Every 10 rows the level rises, up to 10, and stones fall faster. The best
 * eight scores are in /lib/quarry.best, with a name for each.
 *
 * The rules come first and only change variables, so that
 * test/quarry_test.c can call them. What is seen and heard comes after them.
 * The page is written, but never read back. */

#include <six.h>
#include <stdio.h>
#include <string.h>

/* ---- the rules ---- */

#define WIDE     12
#define DEEP     20
#define ROW      16             /* from one row of the pit to the next */
#define EMPTY    0
#define SOLID    0xFF           /* wall or floor */
#define KINDS    7
#define LEVELS   10
#define BESTS    8
#define NAMELEN  8

/* The pit has two columns of wall at each side, a row above it and three below,
 * so that a block of a stone is always at a place that exists. */
#define SPOT(y)  (((y) + 1) * ROW + 2)
static unsigned char pit[(DEEP + 4) * ROW];

/* Four quarter turns, clockwise, of each kind. A block is at row * 16 + column,
 * and each has one in its first row, so that it can turn at the top. */
static const unsigned char stones[KINDS * 16] = {
    0x00, 0x01, 0x02, 0x03,  0x02, 0x12, 0x22, 0x32,
    0x00, 0x01, 0x02, 0x03,  0x02, 0x12, 0x22, 0x32,

    0x01, 0x02, 0x11, 0x12,  0x01, 0x02, 0x11, 0x12,
    0x01, 0x02, 0x11, 0x12,  0x01, 0x02, 0x11, 0x12,

    0x00, 0x01, 0x02, 0x11,  0x01, 0x10, 0x11, 0x21,
    0x01, 0x10, 0x11, 0x12,  0x00, 0x10, 0x11, 0x20,

    0x01, 0x02, 0x10, 0x11,  0x00, 0x10, 0x11, 0x21,
    0x01, 0x02, 0x10, 0x11,  0x00, 0x10, 0x11, 0x21,

    0x00, 0x01, 0x11, 0x12,  0x01, 0x10, 0x11, 0x20,
    0x00, 0x01, 0x11, 0x12,  0x01, 0x10, 0x11, 0x20,

    0x00, 0x10, 0x11, 0x12,  0x00, 0x01, 0x10, 0x20,
    0x00, 0x01, 0x02, 0x12,  0x01, 0x11, 0x20, 0x21,

    0x02, 0x10, 0x11, 0x12,  0x00, 0x10, 0x20, 0x21,
    0x00, 0x01, 0x02, 0x10,  0x00, 0x01, 0x11, 0x21
};

/* What a kind is drawn with, and its color: (foreground << 4) | background on
 * the default palette. Kind 0 is an empty place. */
static const char marks[KINDS + 1] = {' ', '=', '#', '+', '%', ':', '@', 'o'};
static const unsigned char colors[KINDS + 1] = {0x00, 0xF8, 0x07, 0xB3, 0xF6, 0x03, 0xF1, 0x78};

static unsigned char kind;      /* of the falling stone, 1 to KINDS */
static unsigned char turn;      /* its quarter turns */
static unsigned spot;           /* its place in the pit */
static unsigned score;
static unsigned rows;
static unsigned char level;

struct best {
    char name[NAMELEN + 1];
    unsigned char level;
    unsigned score;
};
static struct best bests[BESTS];
static unsigned char count;     /* of best scores */

static const unsigned char* shape(unsigned char k, unsigned char t)
{
    return stones + ((k - 1) * 4 + t) * 4;
}

static void clear_pit(void)
{
    unsigned char y;

    k_mfill(pit, SOLID, sizeof(pit));
    for (y = 0; y < DEEP; ++y) {
        k_mfill(pit + SPOT(y), EMPTY, WIDE);
    }
}

/* Whether the stone has room at a place, with these quarter turns. */
static unsigned char fits(unsigned char t, unsigned at)
{
    const unsigned char* s = shape(kind, t);
    unsigned char* p = pit + at;

    return !(p[s[0]] || p[s[1]] || p[s[2]] || p[s[3]]);
}

/* Move the stone, by 1, -1 or ROW. Returns 0 when there is no room. */
static unsigned char move(int by)
{
    if (!fits(turn, spot + by)) {
        return 0;
    }
    spot += by;
    return 1;
}

/* Turn the stone clockwise, up to two blocks aside if it must. */
static unsigned char turn_stone(void)
{
    static const signed char asides[5] = {0, -1, 1, -2, 2};
    unsigned char t = (turn + 1) & 3;
    unsigned char i;

    for (i = 0; i < 5; ++i) {
        if (fits(t, spot + asides[i])) {
            turn = t;
            spot += asides[i];
            return 1;
        }
    }
    return 0;
}

/* The stone becomes a part of the pit. */
static void land(void)
{
    const unsigned char* s = shape(kind, turn);
    unsigned char i;

    for (i = 0; i < 4; ++i) {
        pit[spot + s[i]] = kind;
    }
}

static unsigned char full(unsigned char y)
{
    return memchr(pit + SPOT(y), EMPTY, WIDE) == NULL;
}

/* Take the full rows away. Returns how many there were. */
static unsigned char clear_rows(void)
{
    unsigned char y, n = 0;

    for (y = 0; y < DEEP; ++y) {
        if (full(y)) {
            k_mcopy(pit + SPOT(1), pit + SPOT(0), y * ROW);
            k_mfill(pit + SPOT(0), EMPTY, WIDE);
            ++n;
        }
    }
    return n;
}

/* What n rows with one stone are worth. */
static unsigned points(unsigned char n)
{
    static const unsigned char worth[5] = {0, 10, 30, 60, 100};

    return worth[n] * level;
}

static void add(unsigned n)
{
    score = score > 65535u - n ? 65535u : score + n;
}

/* The jiffies of waiting from one row to the next. */
static unsigned char interval(void)
{
    return 33 - 3 * level;
}

/* Count n more rows. Returns 1 when the level rises. */
static unsigned char count_rows(unsigned char n)
{
    unsigned char old = level;
    unsigned now;

    rows += n;
    now = rows / 10 + 1;
    level = now > LEVELS ? LEVELS : now;
    return level != old;
}

/* The place of a score among the best, or BESTS when it has none. */
static unsigned char place_score(unsigned s)
{
    unsigned char i;

    if (s == 0) {
        return BESTS;
    }
    for (i = 0; i < count && bests[i].score >= s; ++i) {
    }
    return i;
}

/* Enter a score at its place, and the others move down. */
static void enter_score(unsigned char at, unsigned s, const char* name)
{
    unsigned char i;

    if (count < BESTS) {
        ++count;
    }
    for (i = count - 1; i > at; --i) {
        memcpy(&bests[i], &bests[i - 1], sizeof(struct best));
    }
    strcpy(bests[at].name, name);
    bests[at].level = level;
    bests[at].score = s;
}

/* ---- the best scores in their file ---- */

#define MARK     "QRY1"         /* another one when the structs change */
static const char records[] = "/lib/quarry.best";

/* A file that is missing or damaged is an empty list. */
static void read_bests(void)
{
    char mark[4];
    FILE* f = fopen(records, "r");

    count = 0;
    if (!f) {
        return;
    }
    if (fread(mark, 1, 4, f) == 4 && memcmp(mark, MARK, 4) == 0 && fread(&count, 1, 1, f) == 1) {
        if (count > BESTS || fread(bests, sizeof(struct best), count, f) != count) {
            count = 0;
        }
    }
    fclose(f);
}

/* Returns 0 when the file cannot be written. */
static unsigned char write_bests(void)
{
    FILE* f = fopen(records, "w");
    unsigned char good;

    if (!f) {
        return 0;
    }
    good = fwrite(MARK, 1, 4, f) == 4 && fwrite(&count, 1, 1, f) == 1
        && fwrite(bests, sizeof(struct best), count, f) == count;
    return fclose(f) == 0 && good;
}

/* ---- the page ---- */

#define LEFT     28             /* the first column of the pit, */
#define TOP      2              /* and its first row */
#define NEXTX    57
#define NEXTY    4
#define MESSAGE  23             /* the row for messages */

#define C_TEXT   0x70
#define C_TITLE  0xB0
#define C_WALL   0x38
#define C_FULL   0x0F

static char text[40];

static void say(unsigned char x, unsigned char y, const char* s)
{
    k_plot(x, y);
    k_print(s);
}

/* Write s in the middle of the last row, instead of what was there. Column 79
 * stays free, or the page would scroll. */
static void message(const char* s)
{
    k_setcol(C_TITLE);
    memset(text, ' ', sizeof(text) - 1);
    text[sizeof(text) - 1] = 0;
    say(0, MESSAGE, text);
    k_print(text);
    say(40 - strlen(s) / 2, MESSAGE, s);
}

/* One block of a kind, or an empty place for 0. */
static void block(unsigned char x, unsigned char y, unsigned char k)
{
    k_plot(x, y);
    k_setcol(colors[k]);
    k_chrout(marks[k]);
    k_chrout(marks[k]);
}

/* The falling stone as kind k, so that 0 takes it off the page. */
static void draw_stone(unsigned char k)
{
    const unsigned char* s = shape(kind, turn);
    unsigned at;
    unsigned char i;

    for (i = 0; i < 4; ++i) {
        at = spot + s[i];
        block(LEFT - 4 + (at & 15) * 2, TOP - 1 + (at >> 4), k);
    }
}

static void draw_pit(void)
{
    const unsigned char* p;
    unsigned char x, y;

    for (y = 0; y < DEEP; ++y) {
        p = pit + SPOT(y);
        for (x = 0; x < WIDE; ++x) {
            block(LEFT + 2 * x, TOP + y, p[x]);
        }
    }
}

static void draw_numbers(void)
{
    k_setcol(C_TEXT);
    sprintf(text, "SCORE %u", score);
    say(4, 4, text);
    sprintf(text, "LEVEL %u", level);
    say(4, 5, text);
    sprintf(text, "ROWS %u", rows);
    say(4, 6, text);
}

static void draw_bests(void)
{
    unsigned char i;

    k_setcol(C_TITLE);
    say(2, 9, "BEST SCORES");
    k_setcol(C_TEXT);
    for (i = 0; i < count; ++i) {
        sprintf(text, "%u %s         ", i + 1, bests[i].name);
        text[NAMELEN + 2] = 0;
        say(2, 10 + i, text);
        sprintf(text, " %5u %2u", bests[i].score, bests[i].level);
        k_print(text);
    }
}

/* ---- sounds, which fade by themselves ---- */

static void thud(void)
{
    SNDCTL = SNDNOI;
    SNDPER = 9000;
    SNDAD = 0x04;
    SNDSR = 0;
    SNDCTL = SNDNOI | SNDGATE;
}

/* The more rows, the higher: C, E, G and C. */
static void chime(unsigned char n)
{
    static const unsigned periods[4] = {1955, 1552, 1304, 977};

    SNDCTL = SNDPUL;
    SNDPER = periods[n - 1];
    SNDAD = 0x09;
    SNDSR = 0;
    SNDCTL = SNDPUL | SNDGATE;
}

static void rise(void)
{
    SNDCTL2 = SNDTRI;
    SNDPER2 = 652;
    SNDAD2 = 0x0A;
    SNDSR2 = 0;
    SNDCTL2 = SNDTRI | SNDGATE;
}

static void collapse(void)
{
    SNDCTL = SNDSAW;
    SNDPER = 14000;
    SNDAD = 0x0B;
    SNDSR = 0;
    SNDCTL = SNDSAW | SNDGATE;
}

/* ---- the game ---- */

#define KEY_BACK 0x08           /* also the left arrow */
#define KEY_DOWN 0x0E
#define KEY_UP   0x10
#define KEY_RIGHT 0x15
#define KEY_RET  0x0D
#define KEY_ESC  0x1B
#define KEY_DEL  0x7F

static unsigned char next;      /* the kind that comes next */
static unsigned char left;      /* jiffies until the stone falls */

/* The key latched at the last frame, or 0. */
static unsigned char take_key(void)
{
    unsigned char key = KEYLAT;

    KEYLAT = 0;
    return key & 0x80 ? key & 0x7F : 0;
}

/* Wait for a key, frame by frame. */
static unsigned char wait_key(void)
{
    unsigned char key;

    do {
        k_frame();
        key = take_key();
    } while (key == 0);
    return key;
}

/* Hold what is on the page for some jiffies. Keys pressed then are lost. */
static void hold(unsigned char jiffies)
{
    k_frame();
    k_wait(jiffies);
    k_frame();
    KEYLAT = 0;
}

static unsigned char quits(unsigned char key)
{
    return key == KEY_ESC || key == 'q' || key == 'Q';
}

/* A kind by chance. One that comes twice in a row is drawn once more. */
static unsigned char pick(void)
{
    unsigned char i, r, k;

    for (i = 0; i < 2; ++i) {
        do {
            r = k_rnd();
        } while (r >= 252);
        k = r % KINDS + 1;
        if (k != next) {
            break;
        }
    }
    return k;
}

/* The next stone comes to the top. Returns 0 when it has no room. */
static unsigned char bring(void)
{
    const unsigned char* s;
    unsigned char i;

    kind = next;
    turn = 0;
    spot = SPOT(0) + 4;
    left = interval();
    next = pick();
    k_setcol(C_TEXT);
    say(NEXTX, NEXTY, "        ");
    say(NEXTX, NEXTY + 1, "        ");
    s = shape(next, 0);
    for (i = 0; i < 4; ++i) {
        block(NEXTX + (s[i] & 15) * 2, NEXTY + (s[i] >> 4), next);
    }
    if (!fits(turn, spot)) {
        return 0;
    }
    draw_stone(kind);
    return 1;
}

/* The page of a new game, before its first stone. */
static void new_game(void)
{
    unsigned char y;

    clear_pit();
    score = 0;
    rows = 0;
    level = 1;
    k_setcol(C_TEXT);
    k_cls();
    k_setcol(C_WALL);
    for (y = TOP; y < TOP + DEEP; ++y) {
        say(LEFT - 2, y, "XX");
        say(LEFT + 2 * WIDE, y, "XX");
    }
    say(LEFT - 2, TOP + DEEP, "XXXXXXXXXXXXXXXXXXXXXXXXXXXX");
    k_setcol(C_TITLE);
    say(4, 2, "QUARRY");
    say(NEXTX, 2, "NEXT");
    k_setcol(C_TEXT);
    say(NEXTX, 10, "LEFT RIGHT  MOVE");
    say(NEXTX, 11, "UP          TURN");
    say(NEXTX, 12, "DOWN        LOWER");
    say(NEXTX, 13, "SPACE       DROP");
    say(NEXTX, 14, "P           PAUSE");
    say(NEXTX, 15, "ESC         QUIT");
    draw_numbers();
    draw_bests();
}

static void start(void)
{
    next = 0;
    next = pick();
    bring();
}

/* The stone stays where it is, full rows go, and the next one comes. Returns 0
 * when that has no room. */
static unsigned char settle(void)
{
    unsigned char x, y, n = 0;

    land();
    for (y = 0; y < DEEP; ++y) {
        if (full(y)) {
            ++n;
            k_setcol(C_FULL);
            for (x = 0; x < WIDE; ++x) {
                k_plot(LEFT + 2 * x, TOP + y);
                k_chrout('-');
                k_chrout('-');
            }
        }
    }
    if (n) {
        chime(n);
        add(points(n));
        hold(8);
        clear_rows();
        draw_pit();
        if (count_rows(n)) {
            rise();
        }
    } else {
        thud();
    }
    draw_numbers();
    return bring();
}

/* One row down, or the stone lands. Returns 0 at the end of the game. */
static unsigned char lower(void)
{
    left = interval();
    draw_stone(0);
    if (move(ROW)) {
        draw_stone(kind);
        return 1;
    }
    draw_stone(kind);
    return settle();
}

static unsigned char drop(void)
{
    draw_stone(0);
    while (move(ROW)) {
        add(1);
    }
    draw_stone(kind);
    return settle();
}

/* Hide the pit until a key comes. Returns 0 when that quits. */
static unsigned char pause(void)
{
    unsigned char y;

    k_setcol(C_TEXT);
    for (y = TOP; y < TOP + DEEP; ++y) {
        say(LEFT, y, "                        ");
    }
    message("PAUSED");
    if (quits(wait_key())) {
        return 0;
    }
    message("");
    draw_pit();
    draw_stone(kind);
    return 1;
}

/* Play until the pit is full, or until a key quits: then it returns 0.
 *
 * Each turn shows the page and takes a key, then waits for a jiffy. The host
 * sleeps off the wait at the next frame, so a key acts within one. */
static unsigned char play(void)
{
    unsigned char key;

    for (;;) {
        k_frame();
        key = take_key();
        if (quits(key)) {
            return 0;
        }
        switch (key) {
        case KEY_BACK:
        case 'a':
        case 'A':
            draw_stone(0);
            move(-1);
            draw_stone(kind);
            break;
        case KEY_RIGHT:
        case 'd':
        case 'D':
            draw_stone(0);
            move(1);
            draw_stone(kind);
            break;
        case KEY_UP:
        case 'w':
        case 'W':
            draw_stone(0);
            turn_stone();
            draw_stone(kind);
            break;
        case KEY_DOWN:
        case 's':
        case 'S':
            if (!lower()) {
                return 1;
            }
            break;
        case ' ':
            if (!drop()) {
                return 1;
            }
            break;
        case 'p':
        case 'P':
            if (!pause()) {
                return 0;
            }
            break;
        }
        k_wait(1);
        if (--left == 0 && !lower()) {
            return 1;
        }
    }
}

/* Ask for the name of a score. Returns 0 when Esc leaves it out. A name does not
 * begin with a space, as those are often meant for the game that has ended. */
static unsigned char ask_name(char* name)
{
    unsigned char key, n = 0;

    message("GAME OVER    YOUR NAME:            ");
    for (;;) {
        name[n] = 0;
        say(47, MESSAGE, name);
        k_print("_ ");
        key = wait_key();
        if (key == KEY_ESC) {
            return 0;
        }
        if (key == KEY_RET) {
            break;
        }
        if (key == KEY_BACK || key == KEY_DEL) {
            if (n) {
                --n;
            }
        } else if (key > ' ' || (key == ' ' && n)) {
            if (n < NAMELEN) {
                name[n++] = key;
            }
        }
    }
    if (n == 0) {
        strcpy(name, "nobody");
    }
    return 1;
}

/* What follows a full pit. Returns 0 when a key quits. */
static unsigned char finish(void)
{
    char name[NAMELEN + 1];
    unsigned char key, at, saved = 1;

    collapse();
    message("GAME OVER");
    hold(30);
    at = place_score(score);
    if (at < BESTS && ask_name(name)) {
        enter_score(at, score, name);
        saved = write_bests();
        draw_bests();
    }
    message(saved ? "GAME OVER    RETURN PLAYS AGAIN, ESC QUITS"
                  : "GAME OVER    NOT SAVED    RETURN PLAYS AGAIN, ESC QUITS");
    for (;;) {
        key = wait_key();
        if (quits(key)) {
            return 0;
        }
        if (key == KEY_RET) {
            return 1;
        }
    }
}

/* Show the page until a key starts the game. The frames until then decide which
 * stones come. Returns 0 when the key quits. */
static unsigned char open(void)
{
    unsigned frames = 0;
    unsigned char key;

    new_game();
    message("ANY KEY STARTS");
    KEYLAT = 0;
    do {
        k_frame();
        ++frames;
        key = take_key();
    } while (key == 0);
    RNDSEED = RNDSEED + frames;
    if (RNDSEED == 0) {
        RNDSEED = 1;
    }
    message("");
    return !quits(key);
}

int main(void)
{
    k_text();
    read_bests();
    while (open()) {
        start();
        if (!play() || !finish()) {
            break;
        }
    }
    k_setcol(C_TEXT);
    k_cls();
    KEYLAT = 0;
    return 0;
}
