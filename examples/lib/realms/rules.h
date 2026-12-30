/* rules.h: the rules of realms: what a realm may order, how armies fight, and what
 * a season brings. Persons and the machine give their orders through the same
 * functions, which answer 0 or the reason why not, and then change nothing. */

#define HUMANS  0
#define ELVES   1
#define DWARVES 2
#define ORCS    3

#define SEASONS 100
#define MOVES   6
#define MOST    9999            /* soldiers in an army */
#define LEAST   20              /* that take land */
#define FARMCOST 50
#define MINECOST 100
#define TOWNCOST 500            /* for each town that the realm has */
#define MANCOST 2               /* half for orcs */
#define TOWNFULL 2000           /* people in a town */

/* Why an order cannot be. */
#define E_NOTMINE  1
#define E_TERRAIN  2
#define E_SAME     3
#define E_TOWN     4            /* a town stays one */
#define E_GOLD     5
#define E_NOTOWN   6
#define E_PEOPLE   7
#define E_ARMIES   8
#define E_WATER    9
#define E_MOVES    10
#define E_FIGHT    11
#define E_MANY     12
#define E_MEN      13

/* By terrain: moves, the defense in eighths, and how many people live there. */
static const unsigned char steps[TERRAINS] = { 0, 0, 1, 2, 2, 3 };
static const unsigned char guards[TERRAINS] = { 0, 0, 8, 10, 11, 12 };
static const unsigned limits[TERRAINS] = { 0, 0, 500, 200, 200, 50 };

struct realm {
    long food, gold;
    long people;                /* the sums of its sectors, always up to date */
    long made_food, made_gold;
    unsigned sectors;
    unsigned char towns;
    unsigned char kind, alive;
    unsigned char hunger, debt; /* what was missing last season, in 64ths */
};
static struct realm realms[REALMS];     /* the person is the first */
static unsigned char season;

/* What the person is told about a season. */
#define N_WON   1               /* against who, */
#define N_LOST  2
#define N_TOOK  3               /* a town from who, */
#define N_FELL  4               /* a town to who, */
#define N_GONE  5               /* and who is gone */
struct note {
    unsigned char kind, who;
    unsigned spot, lost, killed;
};
#define NOTES   56
static struct note notes[NOTES];
static unsigned char noted;
static unsigned gained, given, revolts; /* sectors of the person */

static void note(unsigned char kind, unsigned char who, unsigned spot, unsigned lost, unsigned killed)
{
    struct note* n = &notes[noted];

    if (noted < NOTES) {
        n->kind = kind;
        n->who = who;
        n->spot = spot;
        n->lost = lost;
        n->killed = killed;
        ++noted;
    }
}

/* ---- the sums of a realm ---- */

/* people * by / 16, for a by of 4 bits. */
unsigned yield(unsigned people, unsigned char by);

/* Count a sector for its owner, or no longer. */
static void book(unsigned char c, struct sector* s, unsigned char leaves)
{
    struct realm* r;
    unsigned food = 0, gold = 0;

    if (OWNER(c) == 0) {
        return;
    }
    r = &realms[OWNER(c) - 1];
    switch (USE(c)) {
    case FARM:
        food = yield(s->people, s->soil);
        break;
    case MINE:
        gold = yield(s->people, s->ore);
        break;
    case TOWN:
        gold = s->people >> 3;
        break;
    }
    if (leaves) {
        --r->sectors;
        r->people -= s->people;
        r->made_food -= food;
        r->made_gold -= gold;
        if (USE(c) == TOWN) {
            --r->towns;
        }
    } else {
        ++r->sectors;
        r->people += s->people;
        if (food) {
            r->made_food += food;
        }
        if (gold) {
            r->made_gold += gold;
        }
        if (USE(c) == TOWN) {
            ++r->towns;
        }
    }
}

static void no_sums(void)
{
    register struct realm* r;

    for (r = realms; r < realms + REALMS; ++r) {
        r->people = 0;
        r->made_food = 0;
        r->made_gold = 0;
        r->sectors = 0;
        r->towns = 0;
    }
}

/* What a run of sectors of one realm in a row adds up to. */
static unsigned run_people, run_food, run_gold;
static unsigned char run_sectors;

static void book_run(unsigned char own)
{
    struct realm* r;

    if (own) {
        r = &realms[(own >> 3) - 1];
        r->people += run_people;
        r->made_food += run_food;
        r->made_gold += run_gold;
        r->sectors += run_sectors;
    }
    run_people = 0;
    run_food = 0;
    run_gold = 0;
    run_sectors = 0;
}

/* Count the sectors of a row, a run at a time. */
static void book_row(unsigned char y, struct sector* s)
{
    register unsigned char* g = ground + ((unsigned)y << 6);
    register struct sector* p = s;
    register unsigned char x, c, own = 0;
    register unsigned n;

    for (x = 0; x < WIDE; ++x, ++g, ++p) {
        c = *g & 0x38;
        if (c != own || run_people > 60000u) {
            book_run(own);
            own = c;
        }
        if (c == 0) {
            continue;
        }
        n = p->people;
        run_people += n;
        ++run_sectors;
        c = USE(*g);
        if (c == FARM) {
            run_food += yield(n, p->soil);
        } else if (c == MINE) {
            run_gold += yield(n, p->ore);
        } else if (c == TOWN) {
            run_gold += n >> 3;
            ++realms[(own >> 3) - 1].towns;
        }
    }
    book_run(own);
}

/* All sums anew. */
static void take_stock(void)
{
    unsigned char y;

    no_sums();
    for (y = 0; y < DEEP; ++y) {
        get_row(y, row);
        book_row(y, row);
    }
}

/* What the next season changes, if nothing happens to the realm. */
static long food_change, gold_change;
static unsigned long eaten, wages;

static void forecast(unsigned char n)
{
    struct realm* r = &realms[n];
    register struct army* a;
    register unsigned char i;
    unsigned long men = 0;

    a = armies + (n << 4);
    for (i = 0; i < ARMIES; ++i, ++a) {
        men += a->men;
    }
    wages = men >> 2;
    eaten = (r->people >> 3) + wages;
    food_change = r->made_food - eaten;
    gold_change = r->made_gold - wages;
    if (r->kind == ELVES) {
        food_change += r->made_food >> 2;
    } else if (r->kind == DWARVES) {
        gold_change += r->made_gold >> 3;
    }
}

/* ---- armies ---- */

#define army_at(spot, realm) find((spot), (realm) << 4, ((realm) << 4) + ARMIES)

/* The first army of another realm there. */
static unsigned char foe_at(unsigned spot, unsigned char realm)
{
    unsigned char i = find(spot, 0, realm << 4);

    return i != NONE ? i : find(spot, (realm << 4) + ARMIES, REALMS * ARMIES);
}

static unsigned char free_army(unsigned char realm)
{
    register unsigned char i;

    for (i = realm << 4; i < (realm << 4) + ARMIES; ++i) {
        if (armies[i].men == 0) {
            return i;
        }
    }
    return NONE;
}

/* ---- orders ---- */

#define town_cost(realm) (TOWNCOST * realms[realm].towns)

/* Make a sector a farm, a mine or a town. */
static unsigned char order_use(unsigned char realm, unsigned spot, unsigned char use)
{
    static struct sector s;
    struct realm* r = &realms[realm];
    unsigned char c = ground[spot], t = TERRAIN(c);
    unsigned cost = use == FARM ? FARMCOST : use == MINE ? MINECOST : town_cost(realm);

    if (OWNER(c) != realm + 1) {
        return E_NOTMINE;
    }
    if (USE(c) == use) {
        return E_SAME;
    }
    if (USE(c) == TOWN) {
        return E_TOWN;
    }
    if (t < PLAIN || (use == MINE ? t < HILLS : t == PEAKS)) {
        return E_TERRAIN;
    }
    if (r->gold < cost) {
        return E_GOLD;
    }
    r->gold -= cost;
    get_sector(spot, &s);
    book(c, &s, 1);
    c = c & 0x3F | use;
    ground[spot] = c;
    book(c, &s, 0);
    if (realm == 0) {
        look_from(spot);
    }
    return 0;
}

/* Raise soldiers in a town. They cannot move in this season. */
static unsigned char order_raise(unsigned char realm, unsigned spot, unsigned men)
{
    static struct sector s;
    struct realm* r = &realms[realm];
    unsigned char c = ground[spot], i;
    long cost = (long)men * MANCOST;

    if (r->kind == ORCS) {
        cost >>= 1;
    }
    if (OWNER(c) != realm + 1) {
        return E_NOTMINE;
    }
    if (USE(c) != TOWN) {
        return E_NOTOWN;
    }
    get_sector(spot, &s);
    if (men == 0 || men >= s.people) {
        return E_PEOPLE;
    }
    if (r->gold < cost) {
        return E_GOLD;
    }
    i = army_at(spot, realm);
    if (i == NONE) {
        i = free_army(realm);
        if (i == NONE) {
            return E_ARMIES;
        }
    } else if (armies[i].men > MOST - men) {
        return E_MANY;
    }
    r->gold -= cost;
    book(c, &s, 1);
    s.people -= men;
    book(c, &s, 0);
    put_sector(spot, &s);
    armies[i].spot = spot;
    armies[i].men += men;
    armies[i].moves = 0;
    armies[i].came = 0;
    return 0;
}

static unsigned char moved;     /* the army that came of the last move */
static unsigned char arrivals;

/* Move so many soldiers of an army to a neighbor. The rest stays. */
static unsigned char order_move(unsigned char i, unsigned char way, unsigned men)
{
    struct army* a = &armies[i];
    struct army* b;
    unsigned char realm = i >> 4, t, cost, to, left;
    unsigned there;

    if (men == 0 || men > a->men) {
        return E_MEN;
    }
    there = beside(a->spot, way);
    if (there == NOWHERE || (t = TERRAIN(ground[there])) == WATER) {
        return E_WATER;
    }
    if (foe_at(a->spot, realm) != NONE) {
        return E_FIGHT;
    }
    cost = realms[realm].kind == ELVES && t == FOREST ? 1 : steps[t];
    if (a->moves < cost) {
        return E_MOVES;
    }
    left = a->moves - cost;
    to = army_at(there, realm);
    if (to != NONE) {
        b = &armies[to];
        if (b->men > MOST - men) {
            return E_MANY;
        }
        b->men += men;
        if (left < b->moves) {
            b->moves = left;
        }
    } else {
        to = i;
        if (men < a->men) {
            to = free_army(realm);
            if (to == NONE) {
                return E_ARMIES;
            }
        }
        b = &armies[to];
        b->spot = there;
        b->men = men;
        b->moves = left;
        b->goal = a->goal;
        if (arrivals < 255) {
            ++arrivals;
        }
        b->came = arrivals;
    }
    if (to != i) {
        a->men -= men;
    }
    if (foe_at(there, realm) != NONE) {
        b->moves = 0;
    }
    moved = to;
    if (realm == 0) {
        look_from(there);
    }
    return 0;
}

/* ---- battles ---- */

/* Soldiers times their people and ground. */
static unsigned power(struct army* a, unsigned char defends)
{
    unsigned char kind = realms[(a - armies) >> 4].kind, c, f = 8;

    if (defends) {
        c = ground[a->spot];
        f = USE(c) == TOWN ? 12 : guards[TERRAIN(c)];
        if (kind == DWARVES && TERRAIN(c) >= HILLS) {
            f += 2;
        }
    } else if (kind == ORCS) {
        f = 9;
    }
    return (a->men >> 3) * f + ((a->men & 7) * f >> 3);
}

#pragma paged
/* What an enemy with such power kills in a round: an eighth, give or take half. */
static void hit(struct army* a, unsigned by)
{
    unsigned n = by >> 3;

    n = (n >> 1) + (unsigned)(k_umul(n, roll() & 0xFF) >> 8) + 1;
    a->men = a->men > n ? a->men - n : 0;
}

/* Go home to a neighbor. Returns 0 when there is none. */
static unsigned char retreat(unsigned char i)
{
    struct army* a = &armies[i];
    unsigned char realm = i >> 4, way, j;
    unsigned there;

    a->moves = 0;
    for (way = 0; way < 4; ++way) {
        there = beside(a->spot, way);
        if (there == NOWHERE || OWNER(ground[there]) != realm + 1 || foe_at(there, realm) != NONE) {
            continue;
        }
        j = army_at(there, realm);
        if (j == NONE) {
            a->spot = there;
            return 1;
        }
        if (armies[j].men <= MOST - a->men) {
            armies[j].men += a->men;
            a->men = 0;
            return 1;
        }
    }
    a->men = 0;
    return 0;
}

/* Rounds until one has lost half of its soldiers, or is outnumbered three to one. */
static void fight(unsigned char defender, unsigned char attacker)
{
    struct army* d = &armies[defender];
    struct army* a = &armies[attacker];
    unsigned dmen = d->men, amen = a->men, dleft, aleft, pd, pa, spot = d->spot;
    unsigned char dhalf, ahalf, won;

    do {
        pa = power(a, 0);
        pd = power(d, 1);
        hit(d, pa);
        hit(a, pd);
        pa = power(a, 0);
        pd = power(d, 1);
        dhalf = d->men <= dmen >> 1 || pd * 3 <= pa;
        ahalf = a->men <= amen >> 1 || pa * 3 <= pd;
    } while (!dhalf && !ahalf);
    won = dhalf && (!ahalf || pa > pd);         /* by the attacker */
    dleft = d->men;
    aleft = a->men;
    if (won) {
        if (a->men == 0) {
            a->men = 1;
            aleft = 1;
        }
        if (dleft == 0 || !retreat(defender)) {
            dleft = 0;
        }
    } else {
        if (d->men == 0) {
            d->men = 1;
            dleft = 1;
        }
        if (aleft == 0 || !retreat(attacker)) {
            aleft = 0;
        }
    }
    if (defender < ARMIES) {
        note(won ? N_LOST : N_WON, attacker >> 4, spot, dmen - dleft, amen - aleft);
    } else if (attacker < ARMIES) {
        note(won ? N_WON : N_LOST, defender >> 4, spot, amen - aleft, dmen - dleft);
    }
}

/* Whoever has the sector defends it, or else who was there first, against the
 * others in turn, until one realm is left. */
static void battle(unsigned spot)
{
    unsigned char i, d, a, owner;

    for (;;) {
        owner = OWNER(ground[spot]);
        d = owner ? army_at(spot, owner - 1) : NONE;
        if (d == NONE) {
            for (i = 0; i < REALMS * ARMIES; ++i) {
                if (armies[i].men && armies[i].spot == spot && (d == NONE || armies[i].came < armies[d].came)) {
                    d = i;
                }
            }
        }
        a = NONE;
        for (i = 0; i < REALMS * ARMIES; ++i) {
            if (armies[i].men && armies[i].spot == spot && i != d && (a == NONE || armies[i].came < armies[a].came)) {
                a = i;
            }
        }
        if (a == NONE) {
            return;
        }
        fight(d, a);
    }
}

static void fight_all(void)
{
    unsigned char i;

    for (i = 0; i < REALMS * ARMIES; ++i) {
        if (armies[i].men && foe_at(armies[i].spot, i >> 4) != NONE) {
            battle(armies[i].spot);
        }
    }
}

/* ---- the end of a season ---- */

/* Armies take the sectors where they stand. */
static void take_land(void)
{
    static struct sector s;
    unsigned char i, c, own;
    unsigned spot;

    for (i = 0; i < REALMS * ARMIES; ++i) {
        spot = armies[i].spot;
        own = (i >> 4) + 1;
        if (armies[i].men < LEAST || OWNER(ground[spot]) == own) {
            continue;
        }
        c = ground[spot];
        get_sector(spot, &s);
        if (USE(c) == TOWN && armies[i].men < (s.people + 9) / 10) {
            continue;
        }
        if (OWNER(c)) {
            book(c, &s, 1);
            s.people -= s.people >> 2;
            put_sector(spot, &s);
        }
        if (own == 1) {
            ++gained;
        } else if (OWNER(c) == 1) {
            ++given;
        }
        if (USE(c) == TOWN) {
            if (own == 1) {
                note(N_TOOK, OWNER(c), spot, 0, 0);
            } else if (OWNER(c) == 1) {
                note(N_FELL, own - 1, spot, 0, 0);
            }
        }
        c = c & 0xC7 | own << 3;
        ground[spot] = c;
        book(c, &s, 0);
    }
}

/* What part is missing, in 64ths, up to a limit. */
static unsigned char missing(long left, unsigned long need, unsigned char most)
{
    unsigned long share;

    if (left >= 0) {
        return 0;
    }
    share = ((unsigned long)-left * 64 + need - 1) / need;
    return share > most ? most : share;
}

static unsigned less(unsigned n, unsigned char share)
{
    return n - (unsigned)((unsigned long)n * share >> 6);
}

/* Food and gold come and go. Soldiers who get none of it leave. */
static void settle(void)
{
    struct realm* r;
    unsigned char n, i;

    for (n = 0; n < REALMS; ++n) {
        r = &realms[n];
        r->hunger = 0;
        r->debt = 0;
        if (!r->alive) {
            continue;
        }
        forecast(n);
        r->food += food_change;
        r->gold += gold_change;
        r->hunger = missing(r->food, eaten, 16);
        r->debt = missing(r->gold, wages, 32);
        if (r->food < 0) {
            r->food = 0;
        }
        if (r->gold < 0) {
            r->gold = 0;
        }
        for (i = n << 4; i < (n << 4) + ARMIES; ++i) {
            if (r->hunger) {
                armies[i].men = less(armies[i].men, r->hunger);
            }
            if (r->debt) {
                armies[i].men = less(armies[i].men, r->debt);
            }
        }
    }
}

static unsigned limit(unsigned char c)
{
    return USE(c) == TOWN ? TOWNFULL : limits[TERRAIN(c)];
}

static unsigned over_full;      /* people who look for a place */

/* Some of them go to a neighbor of the same realm. */
static void go_to(unsigned char c, struct sector* s)
{
    unsigned room;

    if (over_full && s->people < (room = limit(c))) {
        room -= s->people;
        if (room > over_full) {
            room = over_full;
        }
        s->people += room;
        over_full -= room;
    }
}

/* People multiply, or starve and revolt. The rows above and below are at hand for
 * those who find no place, and a row is counted when nobody can come any more. */
static void grow(void)
{
    register struct sector* s;
    register struct sector* above;
    register struct sector* below;
    register unsigned char* g = ground;
    register unsigned char x, c;
    register unsigned p, full;
    unsigned char y, last = 0, hunger = 0, human = 0;
    struct sector* up = belt[2];
    struct sector* here = belt[0];
    struct sector* down = belt[1];
    struct sector* next;

    no_sums();
    get_row(0, here);
    for (y = 0; y < DEEP; ++y) {
        if (y < DEEP - 1) {
            get_row(y + 1, down);
        }
        s = here;
        above = up;
        below = down;
        for (x = 0; x < WIDE; ++x, ++s, ++above, ++below, ++g) {
            c = *g & 0x38;
            if (c == 0) {
                continue;
            }
            if (c != last) {
                last = c;
                hunger = realms[(c >> 3) - 1].hunger;
                human = realms[(c >> 3) - 1].kind == HUMANS;
            }
            p = s->people;
            if (hunger) {
                s->people = p - (p * hunger >> 6);
                if (chance(255) < hunger << 1 && g - ground != homes[(c >> 3) - 1]
                    && army_at(g - ground, (c >> 3) - 1) == NONE) {
                    *g &= 0xC7;
                    if (c == 1 << 3) {
                        ++revolts;
                    }
                }
                continue;
            }
            full = *g >= TOWN ? TOWNFULL : limits[TERRAIN(*g)];
            p += (p >> 4) + 1;
            if (human) {
                p += s->people >> 5;
            }
            if (p <= full) {
                s->people = p;
                continue;
            }
            over_full = p - full;
            s->people = full;
            /* Water at the edges keeps the neighbors inside. One of the same kind
             * that is full too is passed over. */
            p = full;
            c = g[1];
            if (c == *g ? s[1].people < p : ((c ^ *g) & 0x38) == 0) {
                go_to(c, s + 1);
            }
            c = g[WIDE];
            if (c == *g ? below->people < p : ((c ^ *g) & 0x38) == 0) {
                go_to(c, below);
            }
            --g;
            c = *g;
            if (c == g[1] ? (s - 1)->people < p : ((c ^ g[1]) & 0x38) == 0) {
                go_to(c, s - 1);
            }
            g -= WIDE - 1;
            c = *g;
            if (c == g[WIDE] ? above->people < p : ((c ^ g[WIDE]) & 0x38) == 0) {
                go_to(c, above);
            }
            g += WIDE;
        }
        if (y) {
            put_row(y - 1, up);
            book_row(y - 1, up);
        }
        next = up;
        up = here;
        here = down;
        down = next;
    }
    put_row(DEEP - 1, up);
    book_row(DEEP - 1, up);
}

/* A realm without a town is no more. */
static void fall(void)
{
    register unsigned char* g;
    register unsigned char own;
    unsigned char n, i;

    for (n = 0; n < REALMS; ++n) {
        if (!realms[n].alive || realms[n].towns) {
            continue;
        }
        realms[n].alive = 0;
        own = (n + 1) << 3;
        g = ground;
        do {
            if ((*g & 0x38) == own) {
                *g &= 0xC7;
            }
        } while (++g != ground + SPOTS);
        for (i = n << 4; i < (n << 4) + ARMIES; ++i) {
            armies[i].men = 0;
        }
        realms[n].sectors = 0;
        realms[n].people = 0;
        realms[n].made_food = 0;
        realms[n].made_gold = 0;
        note(N_GONE, n, 0, 0, 0);
    }
}

/* Forget what was told, before the realms of the machine move. */
static void begin_end(void)
{
    noted = 0;
    gained = 0;
    given = 0;
    revolts = 0;
}

/* All have given their orders. */
static void end_season(void)
{
    unsigned char i;

    fight_all();
    take_land();
    settle();
    grow();
    fall();
    ++season;
    arrivals = 0;
    for (i = 0; i < REALMS * ARMIES; ++i) {
        armies[i].moves = MOVES;
        armies[i].came = 0;
    }
    look_around();
}

/* Whether and why the game is over. */
#define O_GONE  1               /* the person's realm */
#define O_ALONE 2
#define O_TIME  3

static unsigned char over(void)
{
    if (!realms[0].alive) {
        return O_GONE;
    }
    if (!realms[1].alive && !realms[2].alive && !realms[3].alive) {
        return O_ALONE;
    }
    return season > SEASONS ? O_TIME : 0;
}

static unsigned points(unsigned char n)
{
    struct realm* r = &realms[n];

    if (!r->alive) {
        return 0;
    }
    return (unsigned)(r->people / 100) + (unsigned)(r->gold / 100) + r->sectors + 25 * r->towns;
}

/* A new map, and a realm of this people for the person. */
static void new_game(unsigned char kind)
{
    unsigned char i;

    make_land();
    memset(armies, 0, sizeof(armies));
    memset(realms, 0, sizeof(realms));
    for (i = 0; i < REALMS; ++i) {
        realms[i].kind = kind + i & 3;
        realms[i].alive = 1;
        realms[i].food = 300;
        realms[i].gold = 400;
        armies[i << 4].spot = homes[i];
        armies[i << 4].men = 100;
        armies[i << 4].moves = MOVES;
    }
    season = 1;
    arrivals = 0;
    begin_end();
    take_stock();
    look_around();
}
#pragma resident
