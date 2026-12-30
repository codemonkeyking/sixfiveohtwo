/* tower.c: watches a model railroad and answers it with rules (ADR 0202).
 *
 * Run it from the OS shell as `tower [-s] [rules]`, in a six that was started with
 * -dcc. The DCC port reads and builds what goes over the line (ADR 0201); this
 * program has the page, the keys and the rules.
 *
 * -s sends what the rules ask for. Without it tower only watches, and shows what it
 * would have sent. Space stops everything, g has the rules go on, and q or Esc
 * returns to the shell.
 *
 * ../lib/tower has acts.h, which sends now or later, and rules.h, the rules. */

#include <six.h>
#include <stdio.h>
#include <string.h>
#include "../lib/tower/acts.h"
#include "../lib/tower/rules.h"

#define JIFFY    17050
#define SILENCE  60             /* jiffies without a packet: the track has no power */

#define C_TEXT   0x70
#define C_TITLE  0xB0
#define C_NEW    0xF0
#define C_ALARM  0xF2

/* The page. */
#define TOP      4              /* of the turnouts, */
#define ROWS     8              /* so many in a column, */
#define COLUMNS  4
#define WIDE     19
#define PLACES   32             /* and so many in all */
#define EVENTS   14
#define LINES    7
#define NOTICE   22

/* ---- what is known, and what the page does not show yet ---- */

static unsigned char power = 2; /* 2 is not known */
static unsigned places[PLACES]; /* turnouts, in the order in which they came */
static unsigned char closed[PLACES];
static unsigned heard[PLACES];
static unsigned beat;
static unsigned char fresh[PLACES];
static unsigned char fresh_places;
static unsigned char fresh_top = 1;
static unsigned char fresh_notice;
static char notice[80];

struct entry {
    unsigned char what;         /* HEARD, or what report() was told */
    unsigned char kind;
    unsigned number;
    unsigned char value;
};
#define HEARD    ' '

static struct entry entries[LINES];
static unsigned char newest;    /* the place of the next one */
static unsigned char undrawn;

static void show(char* s)
{
    strncpy(notice, s, 76);
    notice[76] = 0;
    fresh_notice = 1;
}

static void report(unsigned char what, unsigned char kind, unsigned number, unsigned char value)
{
    static char off[60];
    struct entry* e = &entries[newest];

    e->what = what;
    e->kind = kind;
    e->number = number;
    e->value = value;
    newest = newest == LINES - 1 ? 0 : newest + 1;
    if (undrawn < LINES) {
        ++undrawn;
    }
    if (what == TRIPPED) {
        sprintf(off, "the rule of line %u is off, as it goes in a circle", number);
        show(off);
        fresh_top = 1;
    }
}

/* A turnout keeps its place. A new one gets a free place, or that of the one heard
 * longest ago. */
static void moved(unsigned number, unsigned char is_closed)
{
    unsigned char i, place = 0;
    unsigned age, most = 0;

    ++beat;
    for (i = 0; i < PLACES; ++i) {
        if (places[i] == number || !places[i]) {
            place = i;
            break;
        }
        age = beat - heard[i];
        if (age > most) {
            most = age;
            place = i;
        }
    }
    places[place] = number;
    closed[place] = is_closed;
    heard[place] = beat;
    fresh[place] = 1;
    fresh_places = 1;
}

/* ---- the DCC port ---- */

static unsigned char status;    /* as it was last */

/* The only place that sends. */
static unsigned char command(unsigned char kind, unsigned number, unsigned char value)
{
    if (!sends) {
        return 0;
    }
    DCCNUM = number;
    DCCVAL = kind == TURNOUT ? value | DCCON : value;
    DCCCMD = kind == STOP ? DCCSTOP : DCCTURN;
    return DCCCMD == 0;
}

static void set_power(unsigned char on)
{
    if (power != on) {
        power = on;
        fresh_top = 1;
        set_off(POWER, 0, on);
    }
}

/* Take what is new, but not for long. Either the line tells of the track power, or
 * there is power while packets come, as idle ones come all the time. */
static void listen(void)
{
    static unsigned char count, errors;
    static long since;
    unsigned char n, now_is, value;
    unsigned number;

    for (n = 0; n < 8; ++n) {
        now_is = DCCSTAT;
        if (!(now_is & DCCEVENT)) {
            break;
        }
        number = DCCNUM;
        value = DCCVAL;
        if (DCCKIND == DCCTURN) {
            report(HEARD, TURNOUT, number, value);
            moved(number, value);
            set_off(TURNOUT, number, value);
        } else if (DCCKIND == DCCPOWER) {
            report(HEARD, POWER, 0, value);
            set_power(value);
        } else {
            report(HEARD, STOP, 0, 0);
        }
        DCCSTAT = 0;
    }
    if ((now_is ^ status) & (DCCNONE | DCCAWAY)) {
        fresh_top = 1;
    }
    status = now_is;
    if (DCCERRS != errors) {
        errors = DCCERRS;
        fresh_top = 1;
    }
    if (status & DCCTELLS) {
        return;
    }
    if (DCCCOUNT != count) {
        count = DCCCOUNT;
        since = now;
        set_power(1);
    } else if (now - since >= SILENCE) {
        set_power(0);
    }
}

/* ---- text ---- */

static char text[160];
static char* end;               /* of what is in it so far */

static void begin(void)
{
    text[0] = 0;
    end = text;
}

static void add(char* s)
{
    strcpy(end, s);
    end += strlen(end);
}

static void add_number(char* form, unsigned n)
{
    sprintf(end, form, n);
    end += strlen(end);
}

/* Blanks up to a column, or cut what is behind it. */
static void column(unsigned char at)
{
    char* to = text + at;

    if (end < to) {
        memset(end, ' ', to - end);
    }
    end = to;
    *end = 0;
}

/* ---- the page ---- */

/* Put the text on the page. The memory manager does that, which is quick. */
static void put(unsigned char x, unsigned char y, unsigned char color)
{
    unsigned at = y * 80 + x;

    mm_stash(text, 1, TXGLYPH + at, end - text);
    mm_fill(1, TXCOLOR + at, end - text, color);
}

static void put_text(unsigned char x, unsigned char y, char* s)
{
    begin();
    add(s);
    put(x, y, C_TITLE);
}

static void open_page(void)
{
    k_text();
    k_setcol(C_TEXT);
    k_cls();
    put_text(1, 0, "TOWER");
    put_text(1, TOP - 1, "TURNOUTS");
    put_text(1, EVENTS, "EVENTS");
    put_text(1, 23, "SPACE stops everything    G lets the rules go on    Q leaves");
}

/* Each of these draws one row, if there is one to draw, and returns 1 then. */
static unsigned char draw_top(void)
{
    unsigned char i, off = 0;

    if (!fresh_top) {
        return 0;
    }
    fresh_top = 0;
    for (i = 0; i < rule_count; ++i) {
        off += rules[i].off;
    }
    begin();
    add(power == 2 ? "power ?" : power ? "power on" : "power off");
    column(14);
    if (!rules_on) {
        add("stopped");
    } else if (!rule_count) {
        add("no rules");
    } else {
        add_number(rule_count == 1 ? "%u rule" : "%u rules", rule_count);
        if (off) {
            add_number(", %u off", off);
        }
    }
    column(32);
    add(sends ? "sends" : "only watches");
    column(46);
    add_number("errors %u", DCCERRS);
    column(57);
    if (status & DCCAWAY) {
        add("nobody there");
    }
    column(70);
    put(9, 0, !rules_on || off ? C_ALARM : C_NEW);
    return 1;
}

static unsigned char draw_places(void)
{
    unsigned char i;

    if (!fresh_places) {
        return 0;
    }
    for (i = 0; i < PLACES; ++i) {
        if (fresh[i]) {
            fresh[i] = 0;
            begin();
            add_number("%u", places[i]);
            column(6);
            add(closed[i] ? "closed" : "thrown");
            put(1 + i / ROWS * WIDE, TOP + i % ROWS, C_TEXT);
            return 1;
        }
    }
    fresh_places = 0;
    return 0;
}

static void draw_entry(struct entry* e)
{
    unsigned char color = C_ALARM;

    begin();
    switch (e->what) {
    case HEARD:
        color = C_TEXT;
        break;
    case SENT:
        color = C_NEW;
        add("sent");
        break;
    case NOT_SENT:
        color = C_NEW;
        add("not sent");
        break;
    case REFUSED:
        add("refused");
        break;
    case NO_ROOM:
        add("too much waits for");
        column(20);
        break;
    case TRIPPED:
        add_number("the rule of line %u is off", e->number);
        break;
    }
    if (e->what != TRIPPED) {
        if (e->what != NO_ROOM) {
            column(10);
        }
        if (e->kind == TURNOUT || e->kind == OUTPUT) {
            add_number("turnout %u ", e->number);
            add(e->value ? "closed" : "thrown");
        } else {
            add(e->kind == SHOW ? "a text" : e->kind == STOP ? "stop of all engines" : e->value ? "power on" : "power off");
        }
    }
    column(77);
    put(1, EVENTS + LINES, color);
}

/* The rows of the list move up, and the new one comes below them. */
static unsigned char draw_entries(void)
{
    unsigned char i;

    if (!undrawn) {
        return 0;
    }
    mm_move(1, TXGLYPH + (EVENTS + 2) * 80, TXGLYPH + (EVENTS + 1) * 80, (LINES - 1) * 80);
    mm_move(1, TXCOLOR + (EVENTS + 2) * 80, TXCOLOR + (EVENTS + 1) * 80, (LINES - 1) * 80);
    i = newest + LINES - undrawn;
    draw_entry(&entries[i >= LINES ? i - LINES : i]);
    --undrawn;
    return 1;
}

static unsigned char draw_notice(void)
{
    if (!fresh_notice) {
        return 0;
    }
    fresh_notice = 0;
    begin();
    add(notice);
    column(77);
    put(1, NOTICE, C_NEW);
    return 1;
}

/* Draw one row, each kind in its turn, so that the track and what waits are looked
 * at in between. Returns 0 when the page shows everything. */
static unsigned char draw(void)
{
    static unsigned char turn;
    unsigned char n, drawn;

    for (n = 0; n < 4; ++n) {
        turn = (turn + 1) & 3;
        drawn = turn == 0 ? draw_top() : turn == 1 ? draw_places() : turn == 2 ? draw_entries() : draw_notice();
        if (drawn) {
            return 1;
        }
    }
    return 0;
}

/* ---- the program ---- */

static unsigned before;         /* the count of the timer */

static void look_at_clock(void)
{
    unsigned t = TMRCNT;

    t += TMRCNTH << 8;
    now += (unsigned)(t - before);
    before = t;
}

static unsigned char take_key(void)
{
    unsigned char key;

    k_frame();
    key = KEYLAT;
    KEYLAT = 0;
    return key & 0x80 ? key & 0x7F : 0;
}

static void sleep(void)
{
    TMRHALT = 0;                /* until the next tick */
    TMRSTAT = 0;
}

/* Wait until the port has sent all, but not for long, and let go of it. */
static void finish(void)
{
    long end;

    look_at_clock();
    end = now + 120;
    while (!(DCCSTAT & (DCCROOM | DCCAWAY)) && now < end) {
        DCCSTAT = 0;
        look_at_clock();
    }
    DCCCMD = DCCNEW;
}

/* Watch until a key leaves. */
static void watch(void)
{
    unsigned char key;

    for (;;) {
        look_at_clock();
        listen();
        look_at_waits();
        if (!draw()) {
            sleep();
        }
        key = take_key();
        if (key == ' ') {
            halt();
            fresh_top = 1;
        } else if (key == 'g' || key == 'G') {
            go_on();
            fresh_top = 1;
        } else if (key == 'q' || key == 'Q' || key == 0x1B) {
            return;
        }
    }
}

int main(int argc, char* argv[])
{
    char* path = NULL;
    char* wrong;
    int i;

    for (i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-s") == 0) {
            sends = 1;
        } else if (argv[i][0] == '-' || path) {
            puts("usage: tower [-s] [rules]");
            return 1;
        } else {
            path = argv[i];
        }
    }
    if (path) {
        wrong = read_rules(path);
        if (wrong) {
            if (rule_line) {
                printf("%s:%u: %s\n", path, rule_line, wrong);
            } else {
                printf("tower: %s: %s\n", path, wrong);
            }
            return 1;
        }
    }
    if (DCCSTAT & DCCNONE) {
        puts("tower: no railroad; start six with -dcc");
        return 1;
    }
    DCCCMD = DCCNEW;
    open_page();
    KEYLAT = 0;
    TMRPER = JIFFY;
    TMRCTL = TMRRUN;
    watch();
    drop_waits();
    finish();
    TMRCTL = 0;
    k_setcol(C_TEXT);
    k_cls();
    KEYLAT = 0;
    return 0;
}
