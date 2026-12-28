/* rails.c: Lakes & Tidewater, a railroad game for one to four (ADR 0168).
 *
 * Run it from the OS shell as `rails`, or as `rails 1 3` for one person and three
 * computers; `rails 0 4` plays by itself. Every railroad starts in a city with an
 * old engine and some money. It draws track from milepost to milepost over the
 * northeastern United States, which costs more in the hills and most in the
 * mountains, and fetches goods where they are made to take them where a
 * contract pays for them. For each delivery the owner keeps the money, or shares
 * it out: then the shares gain, but part of the money goes to whoever holds them.
 * Better engines come, and make the old ones go at half speed. The first
 * railroad that joins four of the big cities and is worth 250 ends the game, and the
 * one that is worth most wins.
 *
 * The game mixes ideas of two families of board games, those in which rails are
 * drawn on a map with crayons and those about railroad shares. The map, the
 * numbers and the words are its own.
 *
 * Hires page 2 is never shown. It has the map with all track. Page 1 is a copy
 * with the engines and the cursor on it, and the panel below. The terrain of a
 * milepost is the color of the map there.
 *
 * One search finds everything: the cheapest way to lay track from what a
 * railroad has, for persons and computers alike, and the way of an engine
 * over it. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <six.h>
#include <text.h>
#include <pics.h>

#define BANKP1  2               /* BANKSEL: hires page 1, shown */
#define BANKP2  3               /* and page 2, the map */
#define WIDTH   320u
#define JIFFY   17050

/* Palette slots from 16 up, so the text colors stay as they are. */
#define WATER   16
#define PLAIN   17
#define HILL    18
#define PEAK    19
#define DOT     20              /* a milepost */
#define SHADOW  21              /* of a hill or a mountain */
#define RIVER   22
#define INK     23
#define PAPER   24
#define TOWN    25
#define CITY    26              /* a big one */
#define HINT    27
#define DIM     28
#define SNOW    29
#define ROAD    30              /* a color for each railroad */
#define KEYS    34              /* the keys that can be used, and where track starts */
#define ENGINES 0x30            /* a palette row for each engine */
static const unsigned char colors[19][4] = {
    { 74, 132, 178, 255 }, { 164, 190, 112, 255 }, { 142, 160, 92, 255 }, { 132, 122, 90, 255 },
    { 116, 138, 78, 255 }, { 96, 106, 66, 255 }, { 92, 150, 192, 255 }, { 24, 24, 32, 255 },
    { 244, 236, 214, 255 }, { 255, 255, 255, 255 }, { 226, 60, 44, 255 }, { 255, 224, 64, 255 },
    { 150, 142, 124, 255 }, { 232, 236, 240, 255 },
    { 196, 30, 44, 255 }, { 28, 60, 168, 255 }, { 232, 126, 20, 255 }, { 110, 36, 130, 255 },
    { 0, 128, 56, 255 }
};

#include "../lib/rails/map.h"

/* Mileposts. Those of every other row are half a place to the right, so each has
 * six neighbors. There is a row more at the top and at the bottom, and the last
 * column of each is under water, so no way leads over the edge. */
#define COLS    32
#define LINES   17
#define POSTS   (COLS * (LINES + 2))
#define TOP     12              /* row of the page of the first line */
#define EAST    0               /* directions: then to the south, and round */
#define WAYS    6
static unsigned char land[POSTS];               /* 0 water, 1 plain, 2 hills, 3 mountains, */
#define TOWNS   4                               /* or TOWNS + the number of a city */
static const int step[2 * WAYS] = {
    1, COLS + 1, COLS, -1, -COLS, 1 - COLS,     /* from a line that is moved over, */
    1, COLS, COLS - 1, -1, -COLS - 1, -COLS     /* and from the others */
};
/* Who has the track that leaves a milepost in each direction, as the bit of the
 * railroad, or 0. The directions 0 to 2 are in the low half of a byte and those
 * across from them in the high half. A piece is there twice, once for each end,
 * because the search looks here most. */
static unsigned char track[WAYS / 2 * POSTS];
static unsigned char toll[POSTS];               /* what track to a milepost costs, 0 in water */
#define CITYFEE 3                               /* the same for each city, and for nothing else, */
#define NOENTRY 0x80                            /* with what gates() finds: no new track in, */
#define NOSTART 0x40                            /* none out of a city that has been reached before, */
#define NOPASS  0x20                            /* and none out of one that new track came into */
static unsigned char net[POSTS];                /* a bit for each railroad that has it */

#define COAL    0
#define STEEL   1
#define GRAIN   2
#define CARS    3
#define TIMBER  4
#define TOOLS   5
#define CLOTH   6
#define FISH    7
#define BEER    8
#define TOBACCO 9
#define GOODS   10
#define NONE    255
static const char* const goods[GOODS] = {
    "coal", "steel", "grain", "cars", "timber", "tools", "cloth", "fish", "beer", "tobacco"
};

#define CITIES  26
struct city {
    unsigned char column, line;
    unsigned char makes[2];
    unsigned char big;
    char tag[4];
    const char* name;
};
/* The cities: where they are, by column and row of the mileposts, what they
 * make, their name on the map, and all of it. The big ones count for the end. */
static const struct city cities[CITIES] = {
    { 1, 7, { GRAIN, STEEL }, 1, "CHI", "Chicago" },
    { 1, 4, { BEER, NONE }, 0, "MIL", "Milwaukee" },
    { 4, 5, { TIMBER, NONE }, 0, "GRR", "Grand Rapids" },
    { 9, 6, { CARS, NONE }, 1, "DET", "Detroit" },
    { 8, 7, { GRAIN, NONE }, 0, "TOL", "Toledo" },
    { 6, 8, { GRAIN, NONE }, 0, "FTW", "Fort Wayne" },
    { 4, 11, { GRAIN, CARS }, 0, "IND", "Indianapolis" },
    { 5, 14, { TOBACCO, NONE }, 0, "LOU", "Louisville" },
    { 7, 12, { TOOLS, BEER }, 0, "CIN", "Cincinnati" },
    { 9, 10, { NONE, NONE }, 0, "COL", "Columbus" },
    { 12, 8, { STEEL, TOOLS }, 0, "CLE", "Cleveland" },
    { 14, 10, { COAL, STEEL }, 1, "PIT", "Pittsburgh" },
    { 12, 14, { COAL, NONE }, 0, "CHA", "Charleston" },
    { 16, 5, { GRAIN, NONE }, 0, "BUF", "Buffalo" },
    { 15, 3, { TIMBER, NONE }, 0, "TOR", "Toronto" },
    { 21, 4, { TOOLS, NONE }, 0, "SYR", "Syracuse" },
    { 22, 8, { COAL, NONE }, 0, "SCR", "Scranton" },
    { 25, 5, { CLOTH, NONE }, 0, "ALB", "Albany" },
    { 30, 6, { FISH, NONE }, 1, "BOS", "Boston" },
    { 29, 7, { CLOTH, NONE }, 0, "PRV", "Providence" },
    { 24, 9, { CLOTH, NONE }, 1, "NYC", "New York" },
    { 23, 10, { TOOLS, NONE }, 1, "PHL", "Philadelphia" },
    { 20, 12, { FISH, STEEL }, 0, "BAL", "Baltimore" },
    { 19, 13, { NONE, NONE }, 1, "WAS", "Washington" },
    { 18, 15, { TOBACCO, NONE }, 0, "RIC", "Richmond" },
    { 30, 3, { FISH, TIMBER }, 0, "POR", "Portland" }
};
static unsigned post[CITIES];                   /* the milepost of each */

/* Engines: how far they go in a turn, and what they cost. The first one of a kind
 * makes those two kinds before it old. */
#define KINDS   5
struct engine {
    const char* name;
    unsigned char speed, price;
};
static const struct engine engines[KINDS] = {
    { "American", 9, 0 }, { "Mogul", 11, 20 }, { "Consolidation", 13, 34 },
    { "Pacific", 16, 48 }, { "Hudson", 20, 64 }
};
static unsigned char newest;

/* What a share can cost. */
#define PRICES  18
static const unsigned char prices[PRICES] = {
    4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 18, 21, 24, 27, 30, 34, 38, 42
};
#define SHARES  10              /* of a railroad */

#define ROADS   4
#define HANDS   3               /* contracts */
#define HOLDS   2               /* loads of an engine */
struct road {
    int cash;
    unsigned at;                /* where its engine is */
    unsigned char engine;
    unsigned char load[HOLDS];  /* goods, or NONE */
    unsigned char good[HANDS], to[HANDS], pays[HANDS];
    unsigned char price;        /* place in prices */
    unsigned char holds[ROADS]; /* shares */
    unsigned char human;
    unsigned char plan;         /* the contract a computer works on, or NONE */
    unsigned char source;       /* and the city where it fetches the goods */
    unsigned char moves, funds; /* left of this turn */
    unsigned char traded;
};
static struct road roads[ROADS];
static unsigned char count;     /* of railroads */
static struct road* me;         /* the one whose turn it is, */
static unsigned char who;       /* its number, */
static unsigned char bit;       /* and its bit in net */
static const char* const names[ROADS] = {
    "Great Lakes", "Tidewater", "Keystone", "Bay State"
};
static const unsigned char homes[ROADS] = { 0, 23, 11, 18 };

#define START   60              /* money at the start */
#define SPEND   20              /* for track in a turn */
#define GOAL    250             /* worth that ends the game, with */
#define JOINED  4               /* so many big cities */
#define TURNS   60
static unsigned char turn;
static unsigned char quit;      /* somebody has had enough */
static unsigned char over;      /* the game ends after this round */
static unsigned char stored;    /* the file of a saved game is of this one */
static unsigned char resumed;   /* it goes on in the middle of a turn */
/* What has happened, for one round. */
#define STRIKE  1               /* no engine is loaded or unloaded at place */
#define FLOOD   2               /* none runs to it or to the mileposts around */
#define SNOWED  3               /* each milepost in the mountains counts as two */
static unsigned char event, place;
static unsigned cursor;
static unsigned origin;         /* where a person wants new track to start, or 0 */
static char text[64];
static unsigned char sought = NONE;     /* the goods that the map shows, if any */

/* ---- time, keys and sound ---- */

/* The program is in parts (ADR 0131). What all need stays in memory. What a person
 * sees, what computers do, and what is there once a game are read from the image
 * when they are called. */

#define KLEFT   0x08
#define KRIGHT  0x15
#define KUP     0x10
#define KDOWN   0x0E
#define KTAB    0x09
#define KENTER  0x0D
#define KESC    0x1B
#define CLICK   0x01            /* the mouse, at cursor */

#pragma resident
static void sleep_tick(void)
{
    TMRHALT = 0;
    TMRSTAT = 0;
}

/* Show the page for n ticks, or until a key. */
static void rest(unsigned char n)
{
    k_frame();
    for (; n && !(KEYLAT & 0x80); --n) {
        sleep_tick();
    }
}

/* A sound of its own on voice 1, 2 or 3 that fades. */
static void chuff(void)
{
    SNDCTL3 = SNDNOI;
    SNDPER3 = 300;
    SNDAD3 = 0x04;
    SNDCTL3 = SNDNOI | SNDGATE;
}

static void bell(unsigned period)
{
    SNDCTL = SNDTRI;
    SNDPER = period;
    SNDAD = 0x09;
    SNDCTL = SNDTRI | SNDGATE;
}

/* A steam whistle: a chord of three pipes. */
static void whistle(unsigned char ticks)
{
    SNDPER = 2325;
    SNDPER2 = 1845;
    SNDPER3 = 1552;
    SNDDUTY = SNDDUTY2 = SNDDUTY3 = 0x60;
    SNDAD = SNDAD2 = SNDAD3 = 0x50;
    SNDSR = SNDSR2 = SNDSR3 = 0x77;
    SNDCTL = SNDCTL2 = SNDCTL3 = SNDPUL | SNDGATE;
    for (; ticks; --ticks) {
        sleep_tick();
    }
    SNDCTL = SNDCTL2 = SNDCTL3 = SNDPUL;
    SNDSR = SNDSR3 = 0x05;
}

/* ---- the page ---- */

static unsigned column_of(unsigned n)
{
    return (n & (COLS - 1)) * 10 + (n & COLS ? 3 : 8);
}

static unsigned char row_of(unsigned n)
{
    return TOP - 9 + (unsigned char)(n >> 5) * 9;
}

/* The panel has five lines of 40 characters. What stands in braces is a key that
 * can be used. */
#define PANEL   160
/* What a railroad is worth: its money, its shares and half its engine. */
static int worth(struct road* r)
{
    int sum = r->cash + (engines[r->engine].price >> 1);
    unsigned char i;

    for (i = 0; i < count; ++i) {
        sum += r->holds[i] * prices[roads[i].price];
    }
    return sum;
}

/* How many of the big cities its track joins. */
static unsigned char joined(unsigned char mask)
{
    unsigned char i, n = 0;

    for (i = 0; i < CITIES; ++i) {
        if (cities[i].big && (net[post[i]] & mask)) {
            ++n;
        }
    }
    return n;
}

static void head(void)
{
    mm_fill(BANKP1, 0, 10 * WIDTH, ROAD + who);
    text_paper(ROAD + who);
    sprintf(text, "%s $%d", names[who], me->cash);
    text_put(2, 1, text, TOWN);
    sprintf(text, "Turn %d Worth %d Big %d", turn, worth(me), joined(bit));
    text_put(WIDTH - text_width(text), 1, text, TOWN);
}

#include "../lib/rails/engine.h"

/* Page 1 as it is now: the map, the engines, and the cursor if it is shown. */
static void refresh(unsigned char shown)
{
    unsigned char i;
    unsigned x;
    unsigned char y;

    mm_rect(BANKP2, 10 * WIDTH, WIDTH, BANKP1, 10 * WIDTH, WIDTH, WIDTH, PANEL - 10);
    for (i = 0; i < HANDS; ++i) {       /* where contracts want something */
        if (me->human && (sought == NONE || me->good[i] == sought)) {
            x = column_of(post[me->to[i]]);
            y = row_of(post[me->to[i]]);
            k_rect(x - 6, y - 6, x + 6, y + 6, HINT);
        }
    }
    for (i = 0; sought != NONE && i < CITIES; ++i) {
        if (cities[i].makes[0] == sought || cities[i].makes[1] == sought) {
            x = column_of(post[i]);
            y = row_of(post[i]);
            k_rect(x - 5, y - 5, x + 5, y + 5, KEYS);
            k_rect(x - 4, y - 4, x + 4, y + 4, KEYS);
        }
    }
    if (event == STRIKE || event == FLOOD) {
        x = column_of(post[place]);
        y = row_of(post[place]);
        if (event == STRIKE) {
            k_line(x - 5, y - 5, x + 5, y + 5, CITY);
            k_line(x - 5, y + 5, x + 5, y - 5, CITY);
        } else {
            for (i = 6; i < 13; i += 2) {
                k_rect(x - i, y - i, x + i, y + i, WATER);
            }
        }
    }
    for (i = 0; i < count; ++i) {
        pic_put(i, column_of(roads[i].at) - 7, row_of(roads[i].at) - 11);
    }
    if (shown) {
        if (origin) {
            x = column_of(origin);
            y = row_of(origin);
            k_frect(x - 3, y - 3, x + 3, y + 3, TOWN);
            k_frect(x - 2, y - 2, x + 2, y + 2, KEYS);
        }
        x = column_of(cursor);
        y = row_of(cursor);
        k_rect(x - 4, y - 4, x + 4, y + 4, TOWN);
        k_rect(x - 5, y - 5, x + 5, y + 5, INK);
    }
}

/* A short name in small letters on a slip of paper. */
static void tag(unsigned x, unsigned char y, const char* s)
{
    k_frect(x - 1, y - 1, x + 11, y + 5, PAPER);
    text_small(x, y, s, INK);
}

/* ---- the map ---- */

static const unsigned char fees[TOWNS + 1] = { 0, 1, 2, 4, CITYFEE };    /* by the land */

static void draw_city(unsigned char i)
{
    unsigned n = post[i], x = column_of(n);
    unsigned char y = row_of(n);

    k_disc(x, y, 3, INK);
    k_disc(x, y, 2, cities[i].big ? CITY : TOWN);
    tag(x > 300 ? x - 15 : x + 5, y - 6, cities[i].tag);
}

static void draw_cities(void)
{
    unsigned char i;

    for (i = 0; i < CITIES; ++i) {
        draw_city(i);
    }
}

/* ---- ways ---- */

#define FAR     255             /* no way leads there */
#define TO_LAY  0               /* over any land, at the price of new track */
#define TO_RUN  1               /* over track, where that of others counts twice */
#define TO_JOIN 2               /* over any land, but not over own track: all of it is new */
#define TO_REACH 3              /* as TO_LAY, but also over the track of others */
static unsigned char cost[POSTS];       /* from the start, or FAR */
static unsigned char from[POSTS];       /* the direction in which the way comes in */

static unsigned char open[POSTS];       /* for search */

static unsigned onward(unsigned n, unsigned char d)
{
    return n + step[n & COLS ? d + WAYS : d];
}

/* Who has the piece from n on, as in track[]. */
static unsigned char on(unsigned n, unsigned char d)
{
    return d < 3 ? track[d * POSTS + n] & 15 : track[(d - 3) * POSTS + n] >> 4;
}

/* A piece of track has one owner, so rivals could shut a city off. Therefore who
 * has track at a city may lay more there only while a piece stays free for each
 * railroad that has none, and nobody takes the last one of a railroad's home.
 * Pieces between two cities do not count, and everybody can lay those. Mark in
 * toll[] what this railroad must not do at each city. */
static void gates(void)
{
    unsigned char i, d, k, have, spare, kept, home, t;
    unsigned n, m;

    for (i = 0; i < CITIES; ++i) {
        n = post[i];
        have = spare = kept = home = 0;
        for (d = 0; d < WAYS; ++d) {
            m = onward(n, d);
            t = on(n, d);
            have |= t;
            if (t == 0 && land[m] && land[m] < TOWNS) {
                ++spare;
            }
        }
        for (d = 0, k = 1; d < count; ++d, k <<= 1) {
            if (d != who && !(have & k)) {
                ++kept;
                home |= homes[d] == i;
            }
        }
        d = CITYFEE;
        if (spare <= ((have & bit) ? kept : home)) {
            d |= NOENTRY | NOSTART;
        }
        if (spare <= kept + 1) {
            d |= NOPASS;
        }
        toll[n] = d;
    }
}

/* Find the ways from all that the railroad has, or from one milepost, until the one
 * to goal is known. Returns what it costs, or FAR. It is in assembly, because the
 * computers wait for nothing else (ADR 0177). */
#include "../lib/rails/search.asm"
unsigned char find(unsigned char kind, unsigned start, unsigned goal);

static unsigned char search(unsigned char kind, unsigned start, unsigned goal)
{
    if (kind != TO_RUN) {
        gates();
    }
    return find(kind, start, goal);
}

/* The way that search found, from its start to goal, as directions. */
#define LONGEST 90
static unsigned char way[LONGEST];
static unsigned char steps;
static unsigned begins;                 /* where it starts */

static void trace(unsigned goal)
{
    unsigned char i, j, d;
    unsigned n = goal;

    steps = 0;
    while (cost[n] && steps < LONGEST) {
        d = from[n];
        way[steps] = d;
        ++steps;
        d = d < 3 ? d + 3 : d - 3;
        n += step[n & COLS ? d + WAYS : d];
    }
    begins = n;
    for (i = 0, j = steps; i + 1 < j; ++i) {
        --j;
        d = way[i];
        way[i] = way[j];
        way[j] = d;
    }
}

static void rail(unsigned a, unsigned b, unsigned char color)
{
    unsigned x = column_of(a), z = column_of(b);
    unsigned char y = row_of(a), w = row_of(b);

    k_line(x, y, z, w, color);
    k_line(x, y + 1, z, w + 1, color);
    if (y != w) {
        k_line(x + 1, y, z + 1, w, color);
    }
}

/* ---- contracts and shares ---- */

/* Steps between two mileposts if there were no water. */
static unsigned char apart(unsigned a, unsigned b)
{
    unsigned char y = a >> 5, z = b >> 5;
    unsigned char x = ((a & (COLS - 1)) << 1) + (a & COLS ? 0 : 1);
    unsigned char w = ((b & (COLS - 1)) << 1) + (b & COLS ? 0 : 1);

    y = y > z ? y - z : z - y;
    x = x > w ? x - w : w - x;
    return x > y ? y + ((x - y + 1) >> 1) : y;
}

static unsigned char makes(unsigned char city, unsigned char good)
{
    return cities[city].makes[0] == good || cities[city].makes[1] == good;
}

static unsigned char unsold(unsigned char road)
{
    unsigned char i, n = SHARES;

    for (i = 0; i < count; ++i) {
        n -= roads[i].holds[road];
    }
    return n;
}

static unsigned char old(struct road* r)
{
    return r->engine + 2 <= newest;
}

/* ---- what a person sees ---- */

/* Wait for a key. The arrows move the cursor and a click sets it. */
static unsigned char key(void)
{
    unsigned char k, m, l, c;
    unsigned x;

    k_frame();
    for (;;) {
        sleep_tick();
        k = KEYLAT;
        if (k & 0x80) {
            KEYLAT = 0;
            k &= 0x7F;
            return k >= 'A' && k <= 'Z' ? k + 32 : k;
        }
        if (MOUHIT) {
            x = MOUX;
            m = MOUY;
            MOUHIT = 0;
            if (m < PANEL - 2 && m >= TOP - 4) {
                l = (m - TOP + 4) / 9 + 1;
                if (l > LINES) {
                    l = LINES;
                }
                x = l & 1 ? x + 2 : x < 3 ? 0 : x - 3;
                c = x / 10;
                if (c > COLS - 2) {
                    c = COLS - 2;
                }
                cursor = l * COLS + c;
                return CLICK;
            }
        }
        k_frame();
    }
}

static unsigned char yes(void)
{
    unsigned char k;

    do {
        k = key();
    } while (k != 'y' && k != 'n' && k != KENTER && k != KESC);
    return k == 'y' || k == KENTER;
}

/* A message for everybody. A person reads it until a key, or for a while. */
static void tell(const char* s)
{
    text_line(4, s, CITY);
    rest(roads[0].human ? 90 : 25);
}

static unsigned char shut(unsigned n)
{
    return event == FLOOD && apart(post[place], n) < 2;
}

/* Who has the next piece of the way from n on, or who when it is its own. */
static unsigned char owner(unsigned n, unsigned char d)
{
    unsigned char t = on(n, d), i = 0;

    if (t & bit) {
        return who;
    }
    while (t >>= 1) {
        ++i;
    }
    return i;
}

#pragma paged
/* ---- track, contracts and the engine at work ---- */

static unsigned ends;                   /* where the track of the last lay() ends */

/* Lay track along the way, as far as the money of the turn goes. Returns 1 when
 * all of it is there. */
static unsigned char lay(void)
{
    unsigned n = begins, m;
    unsigned char i, c, d;

    BANKSEL = BANKP2;
    for (i = 0; i < steps; ++i) {
        d = way[i];
        m = onward(n, d);
        if (on(n, d) == 0) {
            c = toll[m] & 7;            /* without the marks of gates() */
            if (c > me->funds || (int)c > me->cash) {
                break;
            }
            me->funds -= c;
            me->cash -= c;
            if (d < 3) {
                track[d * POSTS + n] |= bit;
                track[d * POSTS + m] |= bit << 4;
            } else {
                track[(d - 3) * POSTS + n] |= bit << 4;
                track[(d - 3) * POSTS + m] |= bit;
            }
            net[n] |= bit;
            net[m] |= bit;
            rail(n, m, ROAD + who);
            bell(1200);
        }
        n = m;
    }
    ends = n;
    draw_cities();                      /* no track covers a name */
    BANKSEL = BANKP1;
    return i == steps;
}

/* Give the railroad a new contract. It pays by the way from the nearest city that
 * makes the goods, and none is for a city close to one. */
static void deal(struct road* r, unsigned char hand)
{
    unsigned char good, to, i, d, least;

    do {
        good = k_rnd() % GOODS;
        to = k_rnd() % CITIES;
        least = 255;
        for (i = 0; i < CITIES; ++i) {
            if (makes(i, good)) {
                d = apart(post[i], post[to]);
                if (d < least) {
                    least = d;
                }
            }
        }
    } while (least < 5);
    r->good[hand] = good;
    r->to[hand] = to;
    r->pays[hand] = 8 + least + (least >> 1) + (k_rnd() & 7);
}

static void gain(struct road* r, unsigned char up)
{
    if (up && r->price < PRICES - 1) {
        ++r->price;
    } else if (!up && r->price) {
        --r->price;
    }
}

/* Pay for a delivery: all to the railroad, or a tenth to each share. The part of
 * the shares that nobody has is lost. */
static void settle(unsigned char pays, unsigned char share)
{
    unsigned char i;

    if (!share) {
        me->cash += pays;
        gain(me, 0);
        return;
    }
    for (i = 0; i < count; ++i) {
        roads[i].cash += (pays * roads[i].holds[who] + 5) / SHARES;
    }
    gain(me, 1);
}

/* Buy a share of a railroad, one a turn. Returns 0 when that cannot be. */
static unsigned char buy(unsigned char road)
{
    unsigned char price = prices[roads[road].price];

    if (me->traded || unsold(road) == 0 || me->cash < (int)price) {
        return 0;
    }
    me->cash -= price;
    ++me->holds[road];
    me->traded = 1;
    return 1;
}

/* Sell one, which makes the others cheaper. */
static unsigned char sell(unsigned char road)
{
    if (me->holds[road] == 0) {
        return 0;
    }
    me->cash += prices[roads[road].price];
    --me->holds[road];
    gain(&roads[road], 0);
    return 1;
}

static unsigned char order(void)
{
    unsigned char next = me->engine + 1;

    if (next == KINDS || me->cash < (int)engines[next].price) {
        return 0;
    }
    me->cash -= engines[next].price;
    me->engine = next;
    if (next > newest) {
        newest = next;
    }
    return 1;
}


static void deliver(unsigned char hand, unsigned char hold)
{
    unsigned char pays = me->pays[hand];
    unsigned char share;

    me->load[hold] = NONE;
    whistle(24);
    text_panel(PANEL, 5, PAPER);
    sprintf(text, "%s brings %s", names[who], goods[me->good[hand]]);
    text_line(0, text, INK);
    sprintf(text, "to %s for $%d.", cities[me->to[hand]].name, pays);
    text_line(1, text, INK);
    if (me->human) {
        text_line(2, "{K}eep it all, and the shares lose?", INK);
        text_line(3, "Or {P}ay a tenth a share, and they gain?", INK);
        do {
            share = key();
        } while (share != 'k' && share != 'p');
        share = share == 'p';
    } else {
        /* A computer keeps what it needs for track. */
        share = me->cash > 45 && me->holds[who] > 4;
        text_line(2, share ? "The shares are paid, and gain." : "It keeps the money.", INK);
        rest(roads[0].human ? 100 : 25);
    }
    settle(pays, share);
    deal(me, hand);
    if (me->plan == hand) {
        me->plan = NONE;
    }
    head();
}

/* Does a contract ask for the goods, more often than they are loaded? */
static unsigned char wanted(unsigned char good)
{
    unsigned char i, n = 0;

    for (i = 0; i < HANDS; ++i) {
        n += me->good[i] == good;
    }
    for (i = 0; i < HOLDS; ++i) {
        n -= me->load[i] == good && n;
    }
    return n;
}

static void load_text(unsigned char good, unsigned char city)
{
    sprintf(text, "%s loads %s in %s", names[who], goods[good], cities[city].name);
}

/* Say in text what has happened. */
static void event_text(void)
{
    if (event == STRIKE) {
        sprintf(text, "Strike: nobody loads in %s.", cities[place].name);
    } else if (event == FLOOD) {
        sprintf(text, "Flood: no trains to %s.", cities[place].name);
    } else {
        strcpy(text, "Snow: engines are slow in the mountains.");
    }
}

/* The engine is in a city: unload what a contract asks for, and load what one
 * needs. */
static void call(unsigned char city)
{
    unsigned char i, k, good;

    if (event == STRIKE && city == place) {
        event_text();
        tell(text);
        return;
    }
    for (i = 0; i < HOLDS; ++i) {
        for (k = 0; k < HANDS; ++k) {
            if (me->load[i] != NONE && me->load[i] == me->good[k] && me->to[k] == city) {
                deliver(k, i);
            }
        }
    }
    for (k = 0; k < 2; ++k) {
        good = cities[city].makes[k];
        if (good == NONE) {
            continue;
        }
        for (i = 0; i < HOLDS; ++i) {
            if (me->load[i] == NONE && wanted(good)) {
                me->load[i] = good;
                bell(900);
                load_text(good, city);
                tell(text);
            }
        }
    }
}

/* Run along the way, as far as the engine goes this turn. Returns 1 when it is
 * there. */
static unsigned char run(void)
{
    unsigned char i, c;
    unsigned n;

    /* The track of another railroad is open to all, for a dollar a piece. */
    if (steps == 0 && land[me->at] >= TOWNS) {
        call(land[me->at] - TOWNS);     /* the goods are where it is */
    }
    for (i = 0; i < steps && me->moves; ++i) {
        n = onward(me->at, way[i]);
        if (shut(n)) {
            event_text();
            tell(text);
            return 0;
        }
        --me->cash;
        ++roads[owner(me->at, way[i])].cash;
        me->at = n;
        --me->moves;
        if (event == SNOWED && land[n] == 3 && me->moves) {
            --me->moves;
        }
        refresh(0);
        chuff();
        rest(roads[0].human ? 6 : 2);
        c = land[me->at];
        if (c >= TOWNS) {
            call(c - TOWNS);
        }
    }
    return i == steps;
}

/* The prices at the start of each turn, for the chart. */
static unsigned char history[ROADS][TURNS + 1];

#pragma paged
/* ---- computers ---- */

static unsigned char known;             /* the ways of the last think() still hold */

static unsigned char carries(unsigned char good)
{
    return me->load[0] == good || me->load[1] == good;
}

/* What a contract is worth with goods of a city, or of the engine for NONE, when
 * the engine is at a milepost: the money, less track and time. The track to a
 * place is known from one search, the rest is a guess: a step costs one and a
 * half. The factors won most games against others. Returns -1 when the railroad cannot pay for it. */
static int earns(unsigned char hand, unsigned char source, unsigned n)
{
    unsigned to = post[me->to[hand]];
    unsigned char d;
    int track;

    if (source != NONE) {
        d = apart(post[source], to);
        track = d + (d >> 1);
        d += apart(n, post[source]);
    } else {
        d = apart(n, to);
        track = FAR;
    }
    if (cost[to] != FAR && track > (int)cost[to]) {
        track = cost[to];
    }
    if (source != NONE) {
        track += cost[post[source]];
    }
    if (track > me->cash + 10) {
        return -1;
    }
    return me->pays[hand] * 4 - track * 3 - d * 7 + 500;
}

/* What the best contract but one is worth with the engine at a milepost, or -1. */
static int best(unsigned char but, unsigned n)
{
    unsigned char i, c;
    int value, most = -1;

    for (i = 0; i < HANDS; ++i) {
        if (i == but) {
            continue;
        }
        if (carries(me->good[i])) {
            value = earns(i, NONE, n);
            if (value > most) {
                most = value;
            }
            continue;
        }
        for (c = 0; c < CITIES; ++c) {
            if (makes(c, me->good[i]) && cost[post[c]] != FAR) {
                value = earns(i, c, n);
                if (value > most) {
                    most = value;
                }
            }
        }
    }
    return most;
}

/* Choose the contract to work on: the one that is worth most together with half of
 * the one that could come after it, from where the first one ends. */
static void think(void)
{
    unsigned char i, c, source;
    int value, more, most = -1;

    search(TO_REACH, 0, 0);
    me->plan = NONE;
    for (i = 0; i < HANDS; ++i) {
        more = best(i, post[me->to[i]]);
        more = more > 0 ? more >> 1 : 0;
        for (c = 0; c <= CITIES; ++c) {
            source = c;
            if (carries(me->good[i])) {
                source = NONE;
                c = CITIES;             /* once */
            } else if (c == CITIES || !makes(c, me->good[i]) || cost[post[c]] == FAR) {
                continue;
            }
            value = earns(i, source, me->at);
            if (value < 0) {
                continue;
            }
            value += more;
            if (value > most) {
                most = value;
                me->plan = i;
                me->source = source;
            }
        }
    }
    known = 1;
}

/* Lay track to the big city that costs least of those it does not have. */
static void expand(void)
{
    unsigned char i, best = NONE;

    search(TO_LAY, 0, 0);
    for (i = 0; i < CITIES; ++i) {
        if (cities[i].big && cost[post[i]] && (best == NONE || cost[post[i]] < cost[post[best]])) {
            best = i;
        }
    }
    if (best != NONE && cost[post[best]] != FAR) {
        trace(post[best]);
        lay();
        refresh(0);
    }
}

/* Lay track to a city and run there. Returns 1 when the engine has arrived. */
static unsigned char go(unsigned char city)
{
    unsigned goal = post[city];

    if (!(net[goal] & bit)) {
        if (!known) {
            search(TO_REACH, 0, goal);
        }
        known = 0;
        if (cost[goal] == FAR) {
            me->plan = NONE;            /* others have shut it off */
            return 0;
        }
        trace(goal);
        if (!lay()) {
            refresh(0);
            return 0;
        }
        head();
    }
    known = 0;
    if (search(TO_RUN, me->at, goal) == FAR) {
        return 0;
    }
    trace(goal);
    return run();
}

static void computer(void)
{
    unsigned char i, k, best;

    known = 0;
    text_panel(PANEL, 5, PAPER);
    sprintf(text, "%s is thinking.", names[who]);
    text_line(4, text, DIM);
    k_frame();
    if (me->engine + 1 < KINDS && me->cash > engines[me->engine + 1].price + (old(me) ? 5 : 40)) {
        if (order()) {
            sprintf(text, "%s buys a %s.", names[who], engines[me->engine].name);
            whistle(20);
            tell(text);
        }
    }
    for (i = 0; i < 4 && me->moves; ++i) {
        if (me->plan == NONE) {
            think();
        }
        k = me->plan;
        if (k == NONE) {
            for (k = 0; k < HANDS; ++k) {       /* nothing it can pay for: new ones */
                deal(me, k);
            }
            me->load[0] = me->load[1] = NONE;
            break;
        }
        if (!go(carries(me->good[k]) ? me->to[k] : me->source)) {
            break;
        }
    }
    if (me->cash > 60 && me->funds > 5 && worth(me) > GOAL / 2 && joined(bit) < JOINED) {
        expand();
        head();
    }
    if (me->cash > 70) {
        best = who;
        for (i = 0; i < count; ++i) {
            if (unsold(i) && roads[i].price > roads[best].price) {
                best = i;
            }
        }
        if (buy(best)) {
            sprintf(text, "%s buys a share of %s.", names[who], names[best]);
            tell(text);
        }
    }
}

#pragma paged
/* ---- persons ---- */

static unsigned char store(unsigned char write);        /* with the files */

static void show_hands(void)
{
    unsigned char i, n;

    for (i = 0; i < HANDS; ++i) {
        sprintf(text, "{%d} %s to %s $%d", i + 1, goods[me->good[i]], cities[me->to[i]].name, me->pays[i]);
        text_line(i, text, INK);
    }
    /* What is loaded, one below the other: a contract can take 29 characters. */
    n = 0;
    for (i = 0; i < HOLDS; ++i) {
        if (me->load[i] != NONE) {
            if (n == 0) {
                text_right(0, "Loaded:", CITY);
            }
            ++n;
            text_right(n, goods[me->load[i]], CITY);
        }
    }
}

/* Show on the map where goods are made, and which contracts want them. */
static char lines[2][64];

static void show_goods(unsigned char good)
{
    unsigned char i, n = 0;

    sought = good;
    refresh(0);
    text_panel(PANEL, 5, PAPER);
    sprintf(text, "%s: cities that have it", goods[good]);
    text_line(0, text, CITY);
    lines[0][0] = lines[1][0] = 0;
    for (i = 0; i < CITIES; ++i) {
        if (makes(i, good)) {
            if (lines[n][0]) {
                strcat(lines[n], ", ");
            }
            if (strlen(lines[n]) + strlen(cities[i].name) > 39) {
                n = 1;
            }
            strcat(lines[n], cities[i].name);
        }
    }
    text_line(1, lines[0], INK);
    text_line(2, lines[1], INK);
    strcpy(text, "No contract asks for it.");
    for (i = 0, n = 0; i < HANDS; ++i) {
        if (me->good[i] == good) {
            if (n == 0) {
                strcpy(text, "Wanted: ");
            }
            sprintf(text + strlen(text), n ? ", %s $%d" : "%s $%d", cities[me->to[i]].tag, me->pays[i]);
            n = 1;
        }
    }
    text_line(3, text, INK);
}

/* The line of the keys: those that do something at the cursor stand out. */
#define CAN_MOVE  1
#define CAN_BUILD 2
#define CAN_START 4
static unsigned char keys_shown;        /* what the line shows, or NONE */

static void show_keys(void)
{
    unsigned char can = 0;

    if (net[cursor] & bit) {
        can = me->moves ? CAN_START | CAN_MOVE : CAN_START;
    }
    if (me->funds && me->cash > 0 && land[cursor] && cursor != origin && (origin || !can)) {
        can |= CAN_BUILD;
    }
    if (can == keys_shown) {
        return;
    }
    keys_shown = can;
    sprintf(text, "%s %s %s {C}ards {S}hares {L}oco {E}nd {?}", can & CAN_MOVE ? "{M}ove" : "Move",
            can & CAN_BUILD ? "{B}uild" : "Build", can & CAN_START ? "{F}rom" : "From");
    text_line(4, text, DIM);
}

/* Say what is at the cursor: the city and its goods, or the land. */
static void show_place(void)
{
    static const char* const lands[4] = { "water", "plain, $1", "hills, $2", "mountains, $4" };
    unsigned char c = land[cursor];
    const struct city* p;

    if (c < TOWNS) {
        strcpy(text, c == 3 && event == SNOWED ? "snow, $4" : lands[c]);
    } else {
        p = &cities[c - TOWNS];
        strcpy(text, p->name);
        if (p->makes[0] != NONE) {
            strcat(text, ": ");
            strcat(text, goods[p->makes[0]]);
            if (p->makes[1] != NONE) {
                strcat(text, ", ");
                strcat(text, goods[p->makes[1]]);
            }
        }
    }
    text_line(3, text, ROAD + 1);
    sprintf(text, "%d miles $%d", me->moves * 25, me->funds);
    text_right(3, text, INK);
}


/* Look at the goods of contracts and at others, until any other key. */
static void look(unsigned char k)
{
    unsigned char good = GOODS - 1;

    for (;;) {
        if (k >= '1' && k < '1' + HANDS) {
            good = me->good[k - '1'];
        } else if (k == 'g') {
            good = good + 1 == GOODS ? 0 : good + 1;
        } else {
            break;
        }
        show_goods(good);
        text_line(4, "{1} {2} {3} contracts  {G} next goods  {Esc}", DIM);
        k = key();
    }
    sought = NONE;
    text_panel(PANEL, 5, PAPER);
}

/* The way to the cursor, on page 1 only. */
static void preview(unsigned char color)
{
    unsigned n = begins, m;
    unsigned char i;

    for (i = 0; i < steps; ++i) {
        m = onward(n, way[i]);
        k_line(column_of(n), row_of(n), column_of(m), row_of(m), color);
        n = m;
    }
}

static void build(void)
{
    unsigned char price;

    if (cursor == origin) {
        tell("Track starts here. Point at its end.");
        return;
    }
    price = search(origin ? TO_JOIN : TO_LAY, origin, cursor);
    if (price == FAR) {
        tell("No way that is free leads there.");
        return;
    }
    if (price == 0) {
        tell("It is yours. For a loop, use {F}rom.");
        return;
    }
    trace(cursor);
    preview(HINT);
    sprintf(text, "Lay track for $%d? $%d this turn ({y}/{n})", price, me->funds);
    text_line(4, text, CITY);
    if (yes()) {
        lay();
        if (origin) {
            origin = ends;              /* the next piece goes on from here */
        }
    }
}

/* Track is to start at the cursor, or again where it is cheapest. */
static void choose_start(void)
{
    if (origin == cursor) {
        origin = 0;
    } else if (net[cursor] & bit) {
        origin = cursor;
        bell(1500);
    } else {
        tell("Track starts where you have some.");
    }
}

static void travel(void)
{
    unsigned n;
    unsigned char i, fee = 0;

    if (me->moves == 0) {
        tell("The engine rests until the next turn.");
        return;
    }
    if (search(TO_RUN, me->at, cursor) == FAR) {
        tell("No track leads there.");
        return;
    }
    trace(cursor);
    for (i = 0, n = me->at; i < steps && i < me->moves; ++i) {
        fee += owner(n, way[i]) != who;
        n = onward(n, way[i]);
    }
    if (fee) {
        sprintf(text, "Pay $%d for the track of others? ({y}/{n})", fee);
        text_line(4, text, CITY);
        if (!yes()) {
            return;
        }
    }
    run();
    cursor = me->at;
}

/* The chart of the share prices, where the map is. Its steps are those of
 * prices[], so each delivery moves a line by one. */
static unsigned chart_x(unsigned char t)
{
    return 44 + t * 4;
}

/* Lines of the same price lie side by side. */
static unsigned char chart_y(unsigned char road, unsigned char price)
{
    return 143 - price * 7 + road;
}

static void chart(void)
{
    unsigned char i, t, y, z;
    unsigned x;

    k_frect(6, 13, 313, 156, INK);
    k_frect(7, 14, 312, 155, PAPER);
    text_paper(PAPER);
    for (i = 0; i < PRICES; i += 2) {
        y = chart_y(0, i) + 1;
        k_line(chart_x(1), y, chart_x(TURNS + 1), y, i ? HINT : DIM);
        sprintf(text, "$%d", prices[i]);
        text_put(12, y - 3, text, INK);
    }
    for (i = 0; i < count; ++i) {
        z = chart_y(i, history[i][1]);
        for (t = 1; t <= turn; ++t) {
            y = z;
            z = chart_y(i, t < turn ? history[i][t + 1] : roads[i].price);
            x = chart_x(t);
            k_line(x, y, x + 4, z, ROAD + i);
        }
    }
    for (i = 0; i < count; ++i) {               /* the prices of now */
        x = chart_x(turn + 1);
        y = chart_y(i, roads[i].price);
        k_frect(x + i * 5, y - 2, x + i * 5 + 3, y + 1, ROAD + i);
    }
}

static void shares(void)
{
    unsigned char i, k, price;

    for (;;) {
        head();
        chart();
        for (i = 0; i < ROADS; ++i) {
            if (i < count) {
                price = prices[roads[i].price];
                k = unsold(i);
                sprintf(text, !me->traded && k && me->cash >= (int)price ? "{%d} %s $%d" : "%d %s $%d",
                        i + 1, names[i], price);
                sprintf(text + strlen(text), me->holds[i] ? "  {%c} you %d  free %d" : "  %c you %d  free %d",
                        'a' + i, me->holds[i], k);
                text_line(i, text, ROAD + i);
            } else {
                text_line(i, "", INK);
            }
        }
        text_line(4, "A number buys, a letter sells, {Esc}", DIM);
        k = key();
        if (k >= '1' && k < '1' + count) {
            if (!buy(k - '1')) {
                tell(me->traded ? "One a turn." : "You cannot buy that.");
            } else {
                bell(1500);
            }
        } else if (k >= 'a' && k < 'a' + count) {
            if (sell(k - 'a')) {
                bell(2600);
            }
        } else if (k == KESC || k == KENTER || k == 's') {
            return;
        }
    }
}

static void engine_text(void)
{
    const struct engine* e = &engines[me->engine];

    sprintf(text, "Your %s goes %d miles%s.", e->name, (old(me) ? e->speed >> 1 : e->speed) * 25,
            old(me) ? ", old" : "");
}

static void shop(void)
{
    const struct engine* e = &engines[me->engine];

    text_panel(PANEL, 5, PAPER);
    engine_text();
    text_line(0, text, INK);
    if (me->engine + 1 == KINDS) {
        tell("There is no better one.");
        return;
    }
    ++e;
    sprintf(text, "A %s goes %d and costs $%d.", e->name, e->speed * 25, e->price);
    text_line(1, text, INK);
    text_line(2, "The first of a new kind makes engines", INK);
    text_line(3, "two kinds before it old and slow.", INK);
    text_line(4, "Buy it? ({y}/{n})", CITY);
    if (yes()) {
        if (order()) {
            whistle(20);
        } else {
            tell("You do not have the money.");
        }
    }
}

#define PAGES 3
static const char* const pages[PAGES][5] = {
    {
        "{Arrows} or the mouse point. {Tab} goes to",
        "cities of contracts, {1} {2} {3} {G} show who",
        "makes goods. {B}uild lays track there,",
        "{M}ove runs there, for $1 a milepost over",
        "track of others. Cities load. {Any key}"
    }, {
        "{F}rom: track starts here, until {F} again.",
        "So you choose its way, and close loops.",
        "Plain costs $1, hills 2, mountains 4 and",
        "a city 3. $20 a turn go into track.",
        "Cities keep a way in for each. {Any key}"
    }, {
        "{C}ards: new contracts, ends the turn.",
        "{S}hares: buy and sell. {L}oco: new engine.",
        "{E}nd: the next railroad. {Q}uit, or save.",
        "Join 4 red cities and be worth $250 to",
        "end the game.                  {Any key}"
    }
};

static void help(void)
{
    unsigned char i, k;

    for (k = 0; k < PAGES; ++k) {
        for (i = 0; i < 5; ++i) {
            text_line(i, pages[k][i], INK);
        }
        key();
    }
}

/* Tab: the next city that a contract is for, or that makes its goods. */
static void next_place(void)
{
    static unsigned char last;
    unsigned char i, k;

    for (i = 0; i < CITIES; ++i) {
        last = last + 1 == CITIES ? 0 : last + 1;
        for (k = 0; k < HANDS; ++k) {
            if (me->to[k] == last || makes(last, me->good[k])) {
                cursor = post[last];
                return;
            }
        }
    }
}

/* Move the cursor by so many mileposts, if there are any. */
static void point(int by)
{
    unsigned n = cursor + by;

    if (n >= COLS && n < POSTS - COLS && (n & (COLS - 1)) != COLS - 1) {
        cursor = n;
    }
}

static void person(void)
{
    unsigned char k, i, all = 1;        /* all: not only the cursor has changed */

    cursor = me->at;
    origin = 0;
    if (event) {
        text_panel(PANEL, 5, PAPER);
        refresh(0);
        event_text();
        tell(text);
        text_line(4, "", INK);
    }
    for (;;) {
        if (all) {
            head();
            show_hands();
            keys_shown = NONE;
        }
        refresh(1);
        show_place();
        show_keys();
        all = 0;
        k = key();
        switch (k) {
        case CLICK:
            continue;
        case KLEFT:
            point(-1);
            continue;
        case KRIGHT:
            point(1);
            continue;
        case KUP:
            point(-COLS);
            continue;
        case KDOWN:
            point(COLS);
            continue;
        case KTAB:
            next_place();
            continue;
        case 'b':
        case KENTER:
            build();
            break;
        case 'f':
            choose_start();
            break;
        case 'm':
        case ' ':
            travel();
            break;
        case '1':
        case '2':
        case '3':
        case 'g':
            look(k);
            break;
        case 's':
            shares();
            break;
        case 'l':
            shop();
            break;
        case 'h':
        case '?':
            help();
            break;
        case 'c':
            text_line(4, "Three new contracts, and end? ({y}/{n})", CITY);
            if (yes()) {
                for (i = 0; i < HANDS; ++i) {
                    deal(me, i);
                }
                me->load[0] = me->load[1] = NONE;
                return;
            }
            break;
        case 'e':
            return;
        case 'q':
            text_line(4, "{S}ave and leave, {L}eave, or {Esc}?", CITY);
            do {
                k = key();
            } while (k != 's' && k != 'l' && k != KESC);
            if (k == 'l' || (k == 's' && store(1))) {
                quit = 1;
                return;
            }
            if (k == 's') {
                tell("The game cannot be saved.");
            }
            break;
        }
        all = 1;
    }
}

#pragma paged
/* ---- files ---- */

/* What is where depends on the program, so the mark changes with struct road and
 * with what is kept. */
#define MARK    "LT1"
static const char saved[] = "/lib/rails/game";
static const char records[] = "/lib/rails/best";
static FILE* disk;
static unsigned char writes;            /* else it reads */
static unsigned char broken;            /* a part was not all there */

static void part(void* at, unsigned size)
{
    if ((writes ? fwrite(at, 1, size, disk) : fread(at, 1, size, disk)) != size) {
        broken = 1;
    }
}

/* Write the game to its file, or read it. Returns 0 when that cannot be. */
static unsigned char store(unsigned char write)
{
    char mark[4];
    unsigned seed = RNDSEED;

    writes = write;
    disk = fopen(saved, write ? "w" : "r");
    if (!disk) {
        return 0;
    }
    broken = 0;
    strcpy(mark, MARK);
    part(mark, 4);
    if (!broken && memcmp(mark, MARK, 4) == 0) {
        part(&count, 1);
        part(&who, 1);
        part(&turn, 1);
        part(&over, 1);
        part(&newest, 1);
        part(&event, 1);
        part(&place, 1);
        part(&seed, 2);
        part(roads, sizeof(roads));
        part(history, sizeof(history));
        part(net, sizeof(net));
        part(track, sizeof(track));
    } else {
        broken = 1;
    }
    if (fclose(disk)) {
        broken = 1;
    }
    if (broken || count == 0 || count > ROADS || who >= count || turn == 0 || turn > TURNS || place >= CITIES) {
        return 0;
    }
    RNDSEED = seed;
    stored = 1;
    return 1;
}

/* The best results of persons, best first. */
#define BESTS   4
struct result {
    int worth;
    unsigned char turn, road;
    unsigned year;
    unsigned char month, day;
};
static struct result bests[BESTS + 1];

/* Put the railroads of persons among them, and show them. */
static void rank(void)
{
    unsigned char i, k, n = 0;
    struct result* r;

    memset(bests, 0, sizeof(bests));
    disk = fopen(records, "r");
    if (disk) {
        n = fread(bests, sizeof(struct result), BESTS, disk);
        fclose(disk);
    }
    RTCSNAP = 0;
    text_line(0, "Best results of persons        {Any key}", CITY);
    for (i = 0; i < count; ++i) {
        if (!roads[i].human) {
            continue;
        }
        for (k = n; k && bests[k - 1].worth < worth(&roads[i]); --k) {
            memcpy(&bests[k], &bests[k - 1], sizeof(struct result));
        }
        r = &bests[k];
        r->worth = worth(&roads[i]);
        r->turn = turn;
        r->road = i;
        r->year = RTCYEARL | RTCYEARH << 8;
        r->month = RTCMONTH;
        r->day = RTCDAY;
        if (n < BESTS) {
            ++n;
        }
    }
    for (i = 0; i < BESTS; ++i) {
        r = &bests[i];
        text[0] = 0;
        if (i < n) {
            sprintf(text, "$%d %s, turn %d, %d-%d-%d", r->worth, names[r->road & 3], r->turn, r->year,
                    r->month, r->day);
        }
        text_line(i + 1, text, INK);
    }
    disk = fopen(records, "w");
    if (disk) {
        fwrite(bests, sizeof(struct result), n, disk);
        fclose(disk);
    }
}

/* ---- the game ---- */

/* Draw the map on page 2, and learn the terrain from it. */
static void draw_map(void)
{
    const struct area* a;
    const int* p;
    unsigned n, x;
    unsigned char i, y, c;

    BANKSEL = BANKP2;
    mm_fill(BANKP2, 0, 0xFA00u, PLAIN);
    for (i = 0; i < AREAS; ++i) {
        a = &areas[i];
        k_fpoly(a->points, a->count, a->color);
    }
    for (n = COLS; n < POSTS - COLS; ++n) {
        if ((n & (COLS - 1)) == COLS - 1) {
            continue;                   /* the last column */
        }
        x = column_of(n);
        y = row_of(n);
        mm_fetch(&c, BANKP2, y * WIDTH + x, 1);
        if (c != WATER) {
            land[n] = c - PLAIN + 1;
        }
    }
    for (p = rivers; *p; ++p) {
        for (; p[2]; p += 2) {
            k_line(p[0], p[1], p[2], p[3], RIVER);
        }
        p += 2;
    }
    for (n = COLS; n < POSTS - COLS; ++n) {
        x = column_of(n);
        y = row_of(n);
        c = land[n];
        if (c == 1) {
            k_hplot(x, y, DOT);
        } else if (c == 2) {
            k_line(x - 2, y + 1, x, y - 1, SHADOW);
            k_line(x, y - 1, x + 2, y + 1, SHADOW);
        } else if (c == 3) {
            k_line(x - 3, y + 2, x, y - 2, SHADOW);
            k_line(x + 1, y - 1, x + 3, y + 2, SHADOW);
            k_hplot(x, y - 2, SNOW);
            k_hplot(x, y - 1, SNOW);
        }
    }
    for (i = 0; i < CITIES; ++i) {
        n = (cities[i].line + 1) * COLS + cities[i].column;
        post[i] = n;
        land[n] = TOWNS + i;
    }
    for (n = 0; n < POSTS; ++n) {
        c = land[n];
        toll[n] = fees[c < TOWNS ? c : TOWNS];
    }
}

/* Draw all the track of a game that was read. */
static void draw_track(void)
{
    unsigned n, m;
    unsigned char d, t, i;

    BANKSEL = BANKP2;
    for (n = COLS; n < POSTS - COLS; ++n) {
        for (d = 0; d < 3; ++d) {               /* the others are the same pieces */
            t = on(n, d);
            if (t) {
                m = onward(n, d);
                for (i = 0; t >>= 1; ++i) {
                }
                rail(n, m, ROAD + i);
            }
        }
    }
    draw_cities();
    BANKSEL = BANKP1;
}

static void pack_engine(void)
{
    unsigned char* packed = open;       /* nothing searches yet */
    const char* s = engine_art;
    unsigned char i, c, d, rgba[4];

    for (i = 0; i < 128; ++i) {
        c = *s++;
        d = *s++;
        packed[i] = (c == '.' ? 0 : c - '0') << 4 | (d == '.' ? 0 : d - '0');
    }
    for (i = 0; i < ROADS; ++i) {
        pic_load(i, packed, ENGINES + (i << 4));
        k_setpal(ENGINES + (i << 4) + 1, colors[INK - WATER]);
        k_setpal(ENGINES + (i << 4) + 2, colors[ROAD - WATER + i]);
        for (c = 0; c < 3; ++c) {
            rgba[c] = colors[ROAD - WATER + i][c] / 2 + 127;
        }
        rgba[3] = 255;
        k_setpal(ENGINES + (i << 4) + 3, rgba);
        k_setpal(ENGINES + (i << 4) + 4, colors[TOWN - WATER]);
        k_setpal(ENGINES + (i << 4) + 5, colors[HINT - WATER]);
    }
}

static void set_up(unsigned char persons)
{
    unsigned char i, k;
    struct road* r;

    /* A file that was cut off may have left something. */
    memset(roads, 0, sizeof(roads));
    memset(net, 0, sizeof(net));
    memset(track, 0, sizeof(track));
    newest = over = event = 0;
    turn = 1;
    who = 0;
    for (i = 0; i < count; ++i) {
        r = &roads[i];
        r->cash = START;
        r->at = post[homes[i]];
        r->engine = 0;
        r->load[0] = r->load[1] = NONE;
        r->price = 6;
        r->holds[i] = 5;
        r->human = i < persons;
        r->plan = NONE;
        net[r->at] = 1 << i;
        for (k = 0; k < HANDS; ++k) {
            deal(r, k);
        }
    }
}

/* Ask for a number from least to most. */
static unsigned char ask(const char* s, unsigned char least, unsigned char most)
{
    unsigned char k;

    sprintf(text, "%s, {%d} to {%d}?", s, least, most);
    text_line(3, text, INK);
    do {
        k = key();
        if (k == 'q' || k == KESC) {
            quit = 1;
            return least;
        }
    } while (k < '0' + least || k > '0' + most);
    return k - '0';
}

/* The one that is worth most. */
static unsigned char leader(void)
{
    unsigned char i, best = 0;

    for (i = 1; i < count; ++i) {
        if (worth(&roads[i]) > worth(&roads[best])) {
            best = i;
        }
    }
    return best;
}

static void finish(void)
{
    unsigned char i;

    who = leader();
    me = &roads[who];
    bit = 1 << who;
    head();
    refresh(0);
    text_panel(PANEL, 5, PAPER);
    for (i = 0; i < count; ++i) {
        sprintf(text, "%s: worth $%d, %d big cities", names[i], worth(&roads[i]), joined(1 << i));
        text_line(i, text, ROAD + i);
    }
    sprintf(text, "%s wins after %d turns. {Any key}", names[who], turn);
    text_line(4, text, CITY);
    whistle(60);
    if (stored) {
        remove(saved);
    }
    if (roads[0].human) {
        KEYLAT = 0;
        key();
        rank();
        key();
    } else {
        rest(200);
    }
}

#pragma resident
static void note_prices(void)
{
    unsigned char i;

    for (i = 0; i < count; ++i) {
        history[i][turn] = roads[i].price;
    }
}

static void choose_event(void)
{
    event = 0;
    if (turn > 2 && k_rnd() % 8 == 0) {
        event = 1 + k_rnd() % 3;
        place = k_rnd() % CITIES;
    }
}

static void play(void)
{
    for (; turn <= TURNS && !over; ++turn, who = 0) {
        if (!resumed) {
            note_prices();
            choose_event();
        }
        for (; who < count; ++who) {
            me = &roads[who];
            bit = 1 << who;
            if (!resumed) {
                me->funds = SPEND;
                me->traded = 0;
                me->moves = engines[me->engine].speed;
                if (old(me)) {
                    me->moves >>= 1;
                }
            }
            resumed = 0;
            head();
            refresh(0);
            if (me->human) {
                person();
            } else {
                computer();
                if ((KEYLAT & 0x7F) == 'q' && !roads[0].human) {
                    quit = 1;
                }
                KEYLAT = 0;
            }
            if (quit) {
                return;
            }
            if (worth(me) >= GOAL && joined(bit) >= JOINED) {
                over = 1;               /* after this round */
            }
        }
    }
    --turn;
    finish();
}

int main(int argc, char* argv[])
{
    unsigned char i, persons = 1, others = 2;

    if (argc > 1) {
        persons = atoi(argv[1]);
        others = argc > 2 ? atoi(argv[2]) : 0;
        if (argc > 3 || persons > ROADS || others > ROADS - persons || persons + others == 0) {
            puts("usage: rails [persons computers], 1 to 4 in all");
            return 1;
        }
    }
    RTCSNAP = 0;
    RNDSEED = RTCHOUR * 3607u + RTCMIN * 60u + RTCSEC + 1;
    for (i = 0; i < 8; ++i) {
        k_rnd();                /* close seeds start alike */
    }
    SNDVOL = 10;
    SNDROOM = 0x22;
    TMRPER = JIFFY;
    TMRCTL = TMRRUN;
    for (i = 0; i < 19; ++i) {
        k_setpal(WATER + i, colors[i]);
    }
    text_load();
    text_keys(KEYS);
    pack_engine();
    draw_map();
    draw_cities();
    BANKSEL = BANKP1;
    k_bcls();
    mm_rect(BANKP2, 0, WIDTH, BANKP1, 0, WIDTH, WIDTH, PANEL);
    text_panel(PANEL, 5, PAPER);
    k_graph();
    if (argc == 1) {
        text_line(0, "LAKES & TIDEWATER", CITY);
        text_line(1, "a railroad game", INK);
        whistle(40);
        disk = fopen(saved, "r");
        if (disk) {
            fclose(disk);
            text_line(3, "Go on with the saved game? ({y}/{n})", INK);
            if (yes()) {
                if (store(0)) {
                    draw_track();
                    resumed = 1;
                    play();
                    quit = 1;
                } else {
                    tell("The saved game cannot be read.");
                }
            }
        }
    }
    if (argc == 1 && !quit) {
        text_line(4, "", INK);
        persons = ask("How many people play", 0, ROADS);
        if (!quit && persons < ROADS) {
            others = ask("How many computers play", persons ? 0 : 1, ROADS - persons);
        } else {
            others = 0;
        }
    }
    count = persons + others;
    if (!quit) {
        set_up(persons);
        play();
    }
    SNDCTL = SNDCTL2 = SNDCTL3 = 0;
    TMRCTL = 0;
    KEYLAT = 0;
    k_text();
    return 0;
}
