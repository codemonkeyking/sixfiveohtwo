/* acts.h: what tower does to the railroad, now or later, for tower.c (ADR 0202). The
 * clock is `now`, in jiffies. The program has command(), show(), report() and
 * moved(). */

#define POWER    'P'            /* 1 is on: the track has a DCC signal */
#define TURNOUT  'T'            /* 1 is closed */
#define STOP     'S'            /* all engines, at once */
#define SHOW     'W'
#define OUTPUT   'O'            /* the output of a turnout goes off */

#define WAITS    16
#define TENTH    6
#define ON_FOR   7              /* jiffies that the output of a turnout is on */

/* What is reported about an action, */
#define SENT     '>'
#define NOT_SENT 'N'            /* without -s */
#define REFUSED  'R'            /* nobody is connected */
#define NO_ROOM  'D'            /* too much waits */
/* and about a rule, with its line. */
#define TRIPPED  'C'

struct wait {
    unsigned char kind;         /* or 0 when it is free */
    unsigned number;
    unsigned char value;
    char* text;
    long due;
};

static struct wait waits[WAITS];
static unsigned char some_wait; /* there may be some that are not free */
static long now;
static unsigned char sends;     /* -s: nothing goes out without it */

/* Give the port a command. Returns 0 when it refuses it. */
static unsigned char command(unsigned char kind, unsigned number, unsigned char value);
static void show(char* s);
static void report(unsigned char what, unsigned char kind, unsigned number, unsigned char value);
/* The turnout has been moved by us. */
static void moved(unsigned number, unsigned char closed);

static void forget_waits(void)
{
    memset(waits, 0, sizeof(waits));
    some_wait = 0;
}

/* Returns 0 when there is no place. */
static unsigned char wait_for(unsigned char kind, unsigned number, unsigned char value, char* text, unsigned jiffies)
{
    struct wait* w;

    for (w = waits; w < waits + WAITS; ++w) {
        if (!w->kind) {
            w->kind = kind;
            w->number = number;
            w->value = value;
            w->text = text;
            w->due = now + jiffies;
            some_wait = 1;
            return 1;
        }
    }
    report(NO_ROOM, kind, number, value);
    return 0;
}

static void act(unsigned char kind, unsigned number, unsigned char value, char* text)
{
    if (kind == SHOW) {
        show(text);
        return;
    }
    if (!sends) {
        report(NOT_SENT, kind, number, value);
        return;
    }
    /* Its output goes off again, and has a place for that before it goes on. */
    if (kind == TURNOUT && !wait_for(OUTPUT, number, value, NULL, ON_FOR)) {
        return;
    }
    if (!command(kind, number, value)) {
        report(REFUSED, kind, number, value);
        return;
    }
    report(SENT, kind, number, value);
    if (kind == TURNOUT) {
        moved(number, value);
    }
}

/* Do what is due, the earliest first. */
static void look_at_waits(void)
{
    struct wait* w;
    struct wait* next;
    struct wait* end = waits + WAITS;
    unsigned char kind;

    while (some_wait) {
        next = NULL;
        some_wait = 0;
        for (w = waits; w < end; ++w) {
            if (w->kind) {
                some_wait = 1;
                if (w->due <= now && (!next || w->due < next->due)) {
                    next = w;
                }
            }
        }
        if (!next) {
            return;
        }
        kind = next->kind;
        next->kind = 0;
        if (kind == OUTPUT) {
            command(OUTPUT, next->number, next->value);
        } else {
            act(kind, next->number, next->value, next->text);
        }
    }
}

/* Drop all that waits, but switch the outputs of turnouts off. */
static void drop_waits(void)
{
    struct wait* w;

    for (w = waits; w < waits + WAITS; ++w) {
        if (w->kind == OUTPUT) {
            command(OUTPUT, w->number, w->value);
        }
    }
    forget_waits();
}
