/* land.h: the land of ages: its sectors, chance, how a map is made, and what the
 * person sees of it.
 *
 * A sector is a byte in main memory. What the person knows of the map is a second
 * plane of the same bytes in bank 3, as they were when they were last seen. That
 * bank is hires page 2, which stays hidden behind page 1. */

#define WIDE    64
#define DEEP    40
#define SPOTS   2560
#define NOWHERE 0xFFFFu
#define NONE    255
#define PERSON  0
#define RIVAL   1               /* the first of three */
#define PEOPLES 4
#define BARBARIANS 4

/* The byte of a sector. */
#define UNSEEN  0
#define WATER   1
#define GRASS   2
#define PLAIN   3
#define DESERT  4
#define FOREST  5
#define HILLS   6
#define PEAKS   7
#define TERRAIN(c) ((c) & 7)
#define RICH    0x08
#define WORKED  0x10            /* by a city */
#define CITY    0x20
#define UNIT    0x40
#define MARK    0x80            /* only while a map is made, and on a copy of it to look for a way */
#define FIXED   0x80            /* settlers have worked on it */

#define STORE   3
#define KNOWN   0x0000u
#define KCITIES 0x1000u         /* the cities in it: their size, and their people in bits 5 to 7 */
#define WORTH   0x2000u         /* of each sector as a place for a city */
#define ASIDE   0x4000u         /* ground, while a way is looked for on a copy */

#pragma resident

static unsigned char ground[SPOTS];
static unsigned char roads[SPOTS / 8];  /* a bit for each sector, from bit 0 on */
static unsigned homes[PEOPLES];       /* where the peoples begin */

/* Units: 32 places for each people, those of the person first, of which it uses 24. So
 * the people of a unit is a shift. The barbarians come last, with 8. */
#define UNITS   32
#define MOST_UNITS 24
#define RAIDERS 128
#define ALL_UNITS 136
struct unit {
    unsigned spot;
    unsigned char kind;         /* 0 is a free place */
    unsigned char state;
    unsigned char moves, health;        /* moves in thirds */
    unsigned goal;              /* of one that the machine leads, or that is sent */
};
static struct unit units[ALL_UNITS];

#define CITIES  48              /* in the world, and the most of a people */
#define MOST_CITIES 12
struct city {
    unsigned spot;
    unsigned char owner;        /* its people + 1, and 0 is a free place */
    unsigned char size;
    unsigned char name;
    unsigned char aim;
    unsigned char making;       /* what it builds */
    unsigned char stale;        /* it has to choose its land again */
    unsigned food, work;        /* in store */
    unsigned built;             /* a bit for each building */
    unsigned char mask[3];      /* the sectors that it works */
    unsigned char gain_food, gain_work, gain_know;
    unsigned char spare[12];
};
static struct city cities[CITIES];

/* ---- chance, which is a part of the game ---- */

static unsigned seed;           /* never 0 */
static unsigned char far_sight; /* 1 when the person sees three sectors far */

#include "fast.asm"
unsigned roll(void);

/* A number below n. */
static unsigned char chance(unsigned char n)
{
    return (roll() & 0xFF) * (unsigned)n >> 8;
}

/* ---- sectors ---- */

/* The neighbors, clockwise. */
#define NORTH   0
#define EAST    2
#define SOUTH   4
#define WEST    6

/* The neighbor of a sector, or NOWHERE. */
unsigned beside(unsigned spot, unsigned char way);

/* How far two sectors are apart: the larger one of columns and rows. */
unsigned char apart(unsigned a, unsigned b);
unsigned char near_city(unsigned spot, unsigned char far, unsigned char from);
unsigned char foe_in_sight(unsigned spot);      /* of a unit of the person */

/* The first unit in a sector, of those from one number up to another, or NONE. */
unsigned char find_unit(unsigned spot, unsigned char from, unsigned char to);
unsigned char find_city(unsigned spot);

/* ---- roads ---- */

static const unsigned char road_bit[8] = { 1, 2, 4, 8, 16, 32, 64, 128 };
#define road_at(spot) (roads[(spot) >> 3] & road_bit[(spot) & 7])
#define make_road(spot) (roads[(spot) >> 3] |= road_bit[(spot) & 7])
unsigned char on_road(unsigned spot);   /* or in a city */

/* ---- sight ---- */

static unsigned char peek(unsigned at)
{
    unsigned char c;

    mm_fetch(&c, STORE, at, 1);
    return c;
}

#define known(spot) peek(KNOWN + (spot))
#define known_city(spot) peek(KCITIES + (spot))
#define worth(spot) peek(WORTH + (spot))

/* A square of sectors around one, as far as there is land. */
static unsigned char left, wide, top, bottom;

void square(unsigned spot, unsigned char far);

/* The first sector of a row. */
unsigned row_of(unsigned char y);

/* All within two sectors, or three, is seen as it is now. */
void look_from(unsigned spot);

/* Around everything that the person has. */
static void look_around(void)
{
    unsigned char i;

    for (i = 0; i < UNITS; ++i) {
        if (units[i].kind) {
            look_from(units[i].spot);
        }
    }
    for (i = 0; i < CITIES; ++i) {
        if (cities[i].owner == PERSON + 1) {
            look_from(cities[i].spot);
        }
    }
}

/* Whether the person sees what stands in a sector now. */
unsigned char in_sight(unsigned spot);
void sight_row(unsigned char y, unsigned char* line);        /* the same of a whole row */

/* ---- the map by chance, as realms had it (ADR 0204) ----
 *
 * Heights are drawn for the points of a grid, four sectors apart, and the land
 * between them slopes evenly. The sea rises until it leaves as much land as we
 * want, so every map has room. */

#pragma paged

/* A city begins: the places near it are none any more, and others are worth less. */
static void claim_land(unsigned spot)
{
    static unsigned char line[WIDE];
    unsigned char y, i;
    unsigned at;

    square(spot, 4);
    for (y = top; y <= bottom; ++y) {
        at = row_of(y) + left;
        mm_fetch(line, STORE, WORTH + at, wide);
        for (i = 0; i < wide; ++i) {
            line[i] = apart(at + i, spot) < 3 ? 0 : line[i] - (line[i] >> 2);
        }
        mm_stash(line, STORE, WORTH + at, wide);
    }
}

#define NODESX  17
#define NODESY  11
#define LAND    1350            /* sectors above the sea, about */
#define MAINLAND 1000           /* that have to hang together */
#define FAR     16              /* between two peoples */

static unsigned char nodes[NODESY * NODESX];
static unsigned tally[256];     /* sectors by height, then the queue of fill() and of way_to() */

/* The grid: rough shapes twice as wide, with something finer on them. */
static void draw_nodes(void)
{
    register unsigned char* n;
    register unsigned char x, y;

    for (y = 0; y < NODESY; y += 2) {
        n = nodes + y * NODESX;
        for (x = 0; x < NODESX; x += 2) {
            n[x] = roll();
        }
        for (x = 1; x < NODESX; x += 2) {
            n[x] = (n[x - 1] >> 1) + (n[x + 1] >> 1);
        }
    }
    for (y = 1; y < NODESY; y += 2) {
        n = nodes + y * NODESX;
        for (x = 0; x < NODESX; ++x, ++n) {
            *n = (*(n - NODESX) >> 1) + (n[NODESX] >> 1);
        }
    }
    n = nodes;
    for (x = 0; x < NODESX * NODESY; ++x, ++n) {
        *n = (*n >> 1) + (*n >> 2) + ((roll() & 0xFF) >> 2);
    }
}

/* The heights of a row, 64 bytes. */
static void slope(unsigned char y, unsigned char* to)
{
    register unsigned char* p = to;
    register unsigned char* n = nodes + (y >> 2) * NODESX;
    register unsigned h, next, step;
    unsigned char x, low = y & 3, high = 4 - low;

    next = n[0] * high + n[NODESX] * low;
    for (x = 0; x < WIDE / 4; ++x) {
        ++n;
        h = next << 2;
        step = next;
        next = n[0] * high + n[NODESX] * low;
        step = next - step;
        *p++ = h >> 4;
        h += step;
        *p++ = h >> 4;
        h += step;
        *p++ = h >> 4;
        h += step;
        *p++ = h >> 4;
    }
}

/* Mark all land that can be reached from here on foot. Returns how much it is,
 * and 0 when the queue was too short. The water at the edges keeps it inside. */
static unsigned fill(unsigned from)
{
    register unsigned char head = 0, tail = 1, c;
    register unsigned char* g;
    unsigned count = 0;

    tally[0] = from;
    ground[from] |= MARK;
    do {
        g = ground + tally[head];
        ++head;
        ++count;
#define FLOW(to) \
        c = g[to]; \
        if (TERRAIN(c) > WATER && !(c & MARK)) { \
            g[to] = c | MARK; \
            tally[tail] = g + (to) - ground; \
            if (++tail == head) { \
                return 0; \
            } \
        }
        FLOW(1)
        FLOW(WIDE)
        g -= WIDE;
        FLOW(0)
        FLOW(WIDE - 1)
#undef FLOW
    } while (head != tail);
    return count;
}

#define reached(spot) ((ground[spot] & MARK) != 0)

/* The height above which so many sectors lie. */
static unsigned char above(unsigned want)
{
    register unsigned char h = 255;
    unsigned sum = 0;

    while (h && (sum += tally[h]) < want) {
        --h;
    }
    return h;
}

/* Water, low land, hills and mountains by height, and what grows on low land by a
 * second grid. */
static void raise_land(void)
{
    static unsigned char line[WIDE];
    register unsigned char* g;
    register unsigned char* f;
    register unsigned char x, h;
    unsigned char y, sea, hill, peak;

    draw_nodes();
    for (x = 0; x < NODESX * NODESY; ++x) {
        h = x % NODESX;
        y = x / NODESX;
        if (h == 0 || h == NODESX - 1 || y == 0 || y == NODESY - 1) {
            nodes[x] = 0;
        } else {
            nodes[x] = 48 + (nodes[x] >> 1) + (nodes[x] >> 2);
        }
    }
    memset(tally, 0, 512);
    g = ground;
    for (y = 0; y < DEEP; ++y) {
        slope(y, g);
        for (x = 0; x < WIDE; ++x, ++g) {
            ++tally[*g];
        }
    }
    sea = above(LAND);
    hill = above(LAND / 4);
    peak = above(LAND / 14);
    draw_nodes();
    g = ground;
    for (y = 0; y < DEEP; ++y) {
        slope(y, line);
        f = line;
        for (x = 0; x < WIDE; ++x, ++g, ++f) {
            h = *g;
            if (h < sea || x == 0 || x == WIDE - 1 || y == 0 || y == DEEP - 1) {
                *g = WATER;
            } else if (h >= peak) {
                *g = PEAKS;
            } else if (h >= hill) {
                *g = HILLS;
            } else {
                h = *f;
                *g = h > 155 ? FOREST : h > 112 ? GRASS : h > 84 ? PLAIN : DESERT;
            }
            if ((roll() & 0xF0) == 0) {
                *g |= RICH;
            }
        }
    }
}

/* What the 25 sectors around each one could give, and 0 where no city can be. */
static void judge_land(void)
{
    static const unsigned char gives[16] = { 0, 1, 4, 3, 1, 3, 3, 1, 0, 4, 7, 6, 4, 6, 6, 4 };
    static unsigned char sums[WIDE + 5];        /* of five rows, with two columns before and three behind */
    static unsigned char line[WIDE];
    register unsigned char* g;
    register unsigned char* s;
    register unsigned char x, sum;
    unsigned char y;

    memset(sums, 0, sizeof(sums));
    for (y = 0; y < DEEP + 2; ++y) {
        if (y < DEEP) {
            g = ground + row_of(y);
            s = sums + 2;
            for (x = 0; x < WIDE; ++x) {
                *s++ += gives[*g++ & 15];
            }
        }
        if (y >= 5) {
            g = ground + ((unsigned)(y - 5) << 6);
            s = sums + 2;
            for (x = 0; x < WIDE; ++x) {
                *s++ -= gives[*g++ & 15];
            }
        }
        if (y < 2) {
            continue;
        }
        g = ground + ((unsigned)(y - 2) << 6);
        s = sums;
        sum = s[0] + s[1] + s[2] + s[3];
        for (x = 0; x < WIDE; ++x, ++s) {
            sum += s[4];
            line[x] = TERRAIN(*g) == WATER || TERRAIN(*g) == PEAKS ? 0 : sum;
            ++g;
            sum -= s[0];
        }
        line[0] = 0;
        line[WIDE - 1] = 0;
        mm_stash(line, STORE, WORTH + ((unsigned)(y - 2) << 6), WIDE);
    }
}

/* A city needs a way to it. */
static void forget_islands(void)
{
    static const unsigned char none = 0;
    register unsigned spot;

    for (spot = 0; spot < SPOTS; ++spot) {
        if (!(ground[spot] & MARK)) {
            mm_stash(&none, STORE, WORTH + spot, 1);
        }
    }
}

/* Grass of the mainland with more of it around, for four peoples far apart.
 * Returns 0 when chance does not find it. */
static unsigned char find_homes(void)
{
    unsigned char n = 0, i, grass;
    unsigned tries = 2000, at;

    while (n < PEOPLES) {
        if (--tries == 0) {
            return 0;
        }
        at = roll() % SPOTS;
        if (TERRAIN(ground[at]) != GRASS || !reached(at) || worth(at) < 60) {
            continue;
        }
        for (i = 0; i < n && apart(at, homes[i]) >= FAR; ++i) {
        }
        if (i < n) {
            continue;
        }
        grass = 0;
        for (i = 0; i < 8; ++i) {
            grass += TERRAIN(ground[beside(at, i)]) == GRASS;
        }
        if (grass >= 4) {
            homes[n++] = at;
        }
    }
    return 1;
}

/* A new map, with a place for each people. */
static void make_land(void)
{
    register unsigned char* g;
    unsigned at;

    do {
        raise_land();
        judge_land();
        /* Try from the middle on until the mainland is found. An island sinks. */
        for (at = SPOTS / 2 + WIDE / 4; at < SPOTS / 2 + WIDE; ++at) {
            if (TERRAIN(ground[at]) != WATER) {
                if (fill(at) >= MAINLAND) {
                    break;
                }
                g = ground;
                do {
                    if (*g & MARK) {
                        *g = WATER;
                    }
                } while (++g != ground + SPOTS);
            }
        }
    } while (at == SPOTS / 2 + WIDE || !find_homes());
    forget_islands();
    g = ground;
    do {
        *g &= ~MARK;
    } while (++g != ground + SPOTS);
}

#pragma resident
