/* land.h: the land of realms: its sectors, chance, how a map is made, and what a
 * person sees of it.
 *
 * A sector has a byte in main memory for what the loops ask, and a record in bank
 * 2 for the rest. What the person knows of the map is a second plane of the same
 * bytes, as they were when they were last seen. */

#define WIDE    64
#define DEEP    40
#define SPOTS   2560
#define NOWHERE 0xFFFFu
#define REALMS  4

/* The byte of a sector: its terrain, who has it (0 is nobody), and its use. */
#define UNSEEN  0
#define WATER   1
#define PLAIN   2
#define FOREST  3
#define HILLS   4
#define PEAKS   5
#define TERRAINS 6
#define WILD    0x00
#define FARM    0x40
#define MINE    0x80
#define TOWN    0xC0
#define TERRAIN(c)  ((c) & 7)
#define OWNER(c)    ((c) >> 3 & 7)
#define USE(c)      ((c) & 0xC0)

struct sector {
    unsigned people;
    unsigned char soil, ore;
    unsigned char fort;         /* for walls, which are still to come */
    unsigned char spare[3];
};

/* Bank 2 is free, because the page of the game is text. */
#define STORE   2
#define KNOWN   0x5000u         /* after the records */

#pragma resident

static unsigned char ground[SPOTS];
static struct sector row[WIDE];
/* Three rows, for what needs them only for a while: it does not outlive a call. */
static struct sector belt[3][WIDE];
static unsigned homes[REALMS];  /* the first town of each */

/* An army. One without men is a free place. */
#define ARMIES  16
struct army {
    unsigned spot, men, goal;
    unsigned char moves;
    unsigned char came;         /* 0 when it has not moved this season, else the how manieth */
};
static struct army armies[REALMS * ARMIES];     /* those of the person first */

/* ---- chance, which is a part of the game ---- */

static unsigned seed;           /* never 0 */

#include "fast.asm"
unsigned roll(void);

/* A number below n. */
static unsigned char chance(unsigned char n)
{
    return (roll() & 0xFF) * (unsigned)n >> 8;
}

/* ---- sectors ---- */

static void get_sector(unsigned spot, struct sector* s)
{
    mm_fetch(s, STORE, spot << 3, sizeof(struct sector));
}

static void put_sector(unsigned spot, struct sector* s)
{
    mm_stash(s, STORE, spot << 3, sizeof(struct sector));
}

static void get_row(unsigned char y, struct sector* to)
{
    mm_fetch(to, STORE, (unsigned)y << 9, WIDE * sizeof(struct sector));
}

static void put_row(unsigned char y, struct sector* from)
{
    mm_stash(from, STORE, (unsigned)y << 9, WIDE * sizeof(struct sector));
}

#define NORTH   0
#define EAST    1
#define SOUTH   2
#define WEST    3

/* The neighbor of a sector, or NOWHERE. */
static unsigned beside(unsigned spot, unsigned char way)
{
    unsigned char x = spot & WIDE - 1;

    switch (way) {
    case NORTH:
        return spot >= WIDE ? spot - WIDE : NOWHERE;
    case EAST:
        return x < WIDE - 1 ? spot + 1 : NOWHERE;
    case SOUTH:
        return spot < SPOTS - WIDE ? spot + WIDE : NOWHERE;
    }
    return x ? spot - 1 : NOWHERE;
}

/* How far two sectors are apart: the larger one of columns and rows. */
unsigned char apart(unsigned a, unsigned b);

#define NONE    255

/* The first army in a sector, of those from one number up to another, or NONE. */
unsigned char find(unsigned spot, unsigned char from, unsigned char to);

/* ---- sight ---- */

static unsigned char known(unsigned spot)
{
    unsigned char c;

    mm_fetch(&c, STORE, KNOWN + spot, 1);
    return c;
}

/* All within two sectors is seen as it is now. */
static void look_from(unsigned spot)
{
    unsigned char x = spot & WIDE - 1, y = spot >> 6;
    unsigned char from = x > 2 ? x - 2 : 0, to = x < WIDE - 3 ? x + 2 : WIDE - 1;
    unsigned char last = y < DEEP - 3 ? y + 2 : DEEP - 1;
    unsigned at;

    for (y = y > 2 ? y - 2 : 0; y <= last; ++y) {
        at = ((unsigned)y << 6) + from;
        mm_stash(ground + at, STORE, KNOWN + at, to - from + 1);
    }
}

/* Around everything that the person has. A run of sectors is seen at once. */
static void look_around(void)
{
    register unsigned char* g = ground;
    register unsigned char x, y, from, to;
    unsigned char i, up, down;
    unsigned at;

    for (y = 0; y < DEEP; ++y) {
        up = y > 2 ? y - 2 : 0;
        down = y < DEEP - 3 ? y + 2 : DEEP - 1;
        for (x = 0; x < WIDE; ++x, ++g) {
            if ((*g & 0x38) != 1 << 3) {
                continue;
            }
            from = x > 2 ? x - 2 : 0;
            while (x < WIDE - 1 && (g[1] & 0x38) == 1 << 3) {
                ++x;
                ++g;
            }
            to = x < WIDE - 3 ? x + 3 : WIDE;
            for (i = up; i <= down; ++i) {
                at = ((unsigned)i << 6) + from;
                mm_stash(ground + at, STORE, KNOWN + at, to - from);
            }
        }
    }
    for (i = 0; i < ARMIES; ++i) {
        if (armies[i].men) {
            look_from(armies[i].spot);
        }
    }
}

/* Whether the person sees what stands in a sector now. */
unsigned char in_sight(unsigned spot);

/* ---- the map by chance ----
 *
 * Heights are drawn for the points of a grid, four sectors apart, and the land
 * between them slopes evenly. The sea rises until it leaves as much land as we
 * want, so every map has room. */

#pragma paged

#define NODESX  17
#define NODESY  11
#define LAND    1350            /* sectors above the sea, about */
#define MAINLAND 1000           /* that have to hang together */
#define FAR     14              /* between the first towns */
#define MARK    0x38            /* the owner of what fill() has reached */

static unsigned char nodes[NODESY * NODESX];
#define tally ((unsigned*)belt) /* 256 sectors by height, then the queue of fill() */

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
        if (c > WATER && (c & MARK) != MARK) { \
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

#define reached(spot) ((ground[spot] & MARK) == MARK)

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

/* Water, plains, hills and mountains by height, and forest by a second grid. */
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
    hill = above(LAND / 3);
    peak = above(LAND / 11);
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
                *g = *f > 140 ? FOREST : PLAIN;
            }
        }
    }
}

/* Soil, ore and a few people everywhere. */
static void settle_land(void)
{
    static const unsigned char soils[TERRAINS] = { 0, 0, 4, 1, 1, 0 };
    static const unsigned char ores[TERRAINS] = { 0, 0, 0, 0, 2, 4 };
    register unsigned char* g = ground;
    register struct sector* s;
    register unsigned char x, t;
    register unsigned r;
    unsigned char y;

    memset(row, 0, sizeof(row));
    for (y = 0; y < DEEP; ++y) {
        s = row;
        for (x = 0; x < WIDE; ++x, ++s, ++g) {
            t = TERRAIN(*g);
            r = roll();
            s->people = t == WATER ? 0 : 10 + (r >> 11);
            s->soil = soils[t] ? soils[t] + (r & 3) : 0;
            s->ore = ores[t] ? ores[t] + (r >> 2 & 3) : 0;
        }
        put_row(y, row);
    }
}

/* Places for the first towns: plains of the mainland, far apart, with land all
 * around. Returns 0 when chance does not find them. */
static unsigned char find_homes(void)
{
    unsigned char n = 0, i;
    unsigned tries = 600, at;

    while (n < REALMS) {
        if (--tries == 0) {
            return 0;
        }
        at = roll() % SPOTS;
        if (ground[at] != (PLAIN | MARK)) {
            continue;
        }
        for (i = 0; i < n && apart(at, homes[i]) >= FAR; ++i) {
        }
        if (i < n) {
            continue;
        }
        for (i = 0; i < 4 && reached(beside(at, i)); ++i) {
        }
        if (i == 4) {
            homes[n++] = at;
        }
    }
    return 1;
}

/* A town with three farms, and a hill with ore beside it. */
static void found_home(unsigned char n)
{
    static struct sector s;
    unsigned at = homes[n], there;
    unsigned char i, own = (n + 1) << 3;

    memset(&s, 0, sizeof(s));
    ground[at] = PLAIN | TOWN | own;
    s.people = 400;
    s.soil = 6;
    put_sector(at, &s);
    for (i = 0; i < 4; ++i) {
        there = beside(at, i);
        s.people = 200;
        s.soil = 7;
        ground[there] = PLAIN | FARM | own;
        if (i == NORTH) {
            ground[there] = HILLS | own;
            s.people = 100;
            s.soil = 1;
        }
        s.ore = i == NORTH ? 5 : 0;
        put_sector(there, &s);
    }
}

/* A new map, with a town for each realm. */
static void make_land(void)
{
    register unsigned char* g;
    unsigned at;
    unsigned char i;

    do {
        raise_land();
        /* Try from the middle on until the mainland is found. An island sinks. */
        for (at = SPOTS / 2 + WIDE / 4; at < SPOTS / 2 + WIDE; ++at) {
            if (TERRAIN(ground[at]) != WATER) {
                if (fill(at) >= MAINLAND) {
                    break;
                }
                g = ground;
                do {
                    if ((*g & MARK) == MARK) {
                        *g = WATER;
                    }
                } while (++g != ground + SPOTS);
            }
        }
    } while (at == SPOTS / 2 + WIDE || !find_homes());
    g = ground;
    do {
        *g &= ~MARK;
    } while (++g != ground + SPOTS);
    settle_land();
    for (i = 0; i < REALMS; ++i) {
        found_home(i);
    }
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
}
#pragma resident
