/* rules.h: the rules of ages: cities, what they give and build, units, battles,
 * discoveries, and what a turn brings. The person and the machine give the same
 * orders through the same functions. land.h comes first. */

#include "tables.h"

struct people {
    unsigned char cities, units;
    unsigned char known;        /* how many discoveries it has */
    unsigned char learning;     /* the one it works on, or 0 */
    unsigned knowledge;
    unsigned char named;        /* cities so far */
    unsigned char gone;         /* it has lost its last city */
    unsigned gold;
};
static struct people peoples[PEOPLES + 1];      /* with the barbarians */
static unsigned char has[PEOPLES][DISCOVERIES + 1];
static unsigned char turn;
static unsigned char winner;

/* What a sector gives a people, by its kind: terrain, whether it is rich, and 16 more
 * when it was worked on. Behind food, work and knowledge is what it is worth for each
 * aim of a city. Only the table of one people is in main memory. The others wait in
 * bank 3, and use_people() changes it. */
#define KINDS   32
#define KIND(c) ((c) & 15 | ((c) & FIXED) >> 3)
#define G_FOOD  0
#define G_WORK  1
#define G_KNOW  2
#define G_AIMS  3
#define AIM_BALANCE 0
#define AIM_FOOD    1
#define AIM_WORK    2
#define AIM_KNOW    3
#define TABLES  0x0A00u         /* in bank 3 */
#define TABLE   224
static unsigned char gives[7][KINDS];
static unsigned char gives_of;  /* the people + 1 */

/* Why an order is refused. */
#define E_SETTLERS 1            /* only they found cities */
#define E_CLOSE    2
#define E_GROUND   3
#define E_CITIES   4
#define E_EDGE     5
#define E_WATER    6
#define E_MOVES    7
#define E_PEACE    8            /* settlers cannot attack */
#define E_FOE      9            /* a battle: ask first, then order_attack() */
#define E_WORKERS  10           /* only settlers work */
#define E_WHEEL    11
#define E_FARMING  12
#define E_MASONRY  13
#define E_NOTHING  14
#define E_DONE     15
#define E_HEALTHY  16
#define E_THERE    17           /* why one that was sent stops */
#define E_NOWAY    18
#define E_SIGHT    19

#include "names.h"

/* What is told to the person when a turn is over. */
#define N_BUILT    1            /* what, and in which city */
#define N_HUNGER   2
#define N_DISBANDED 3
#define N_FOUND    4            /* a discovery */
#define N_LOST     5            /* a unit in a battle, */
#define N_HELD     6            /* and one that won when it was attacked */
#define N_TAKEN    7            /* a city, by whom */
#define N_RAZED    8
#define N_PLUNDER  9
#define N_GONE     10           /* a people */
#define N_REWARD   11           /* gold for a barbarian */
#define N_HALT     12           /* a unit that was sent has stopped: why is in name */
#define NOTES      40
struct note {
    unsigned char kind, what, name;
    unsigned char spare;
};
static struct note notes[NOTES];
static unsigned char noted;

static void note(unsigned char who, unsigned char kind, unsigned char what, unsigned char name)
{
    if (who == PERSON && noted < NOTES) {
        notes[noted].kind = kind;
        notes[noted].what = what;
        notes[noted].name = name;
        ++noted;
    }
}

#define FIRST(who)   ((who) << 5)
#define PEOPLE_OF(i) ((i) >> 5)
#define unit_at(spot, who) find_unit((spot), FIRST(who), FIRST(who) + UNITS)

static char* city_name(unsigned char k)
{
    return town_name(cities[k].name);
}

/* ---- units ---- */

#define MOVED   1               /* states of a unit */
#define SKIP    2
#define GUARD   4
#define VETERAN 16              /* it has won a battle */
#define AROUND  8               /* one of the machine that is on a way around water */

/* What a unit is busy with, in the upper three bits of its state. It ends with a move. */
#define JOB     0xE0
#define JOB_STEP 0x20
#define J_FIELDS 4              /* fields or a mine, and the turns that are left */
#define J_ROAD  6               /* two turns, so 6 and 5 */
#define J_REST  7               /* until it is healthy */
#define job_of(i) (units[i].state >> 5)

/* A unit that the person sends somewhere has this bit in its goal. */
#define SENT    0x8000u
#define is_sent(u) ((unsigned)((u)->goal + 1) > SENT)

/* The people that has units in a sector, or NONE. They are never of two. */
unsigned char holder(unsigned spot);

/* Whether others than this people are in a sector. */
static unsigned char foreign(unsigned spot, unsigned char who)
{
    unsigned char is = holder(spot);

    return is != NONE && is != who;
}

/* The cities of other peoples near a sector have to look at their land again. */
void stir(unsigned spot, unsigned char who);

static void enter(unsigned char i, unsigned spot)
{
    units[i].spot = spot;
    ground[spot] |= UNIT;
    if (ground[spot] & WORKED) {
        stir(spot, PEOPLE_OF(i));
    }
}

static void leave(unsigned spot, unsigned char who)
{
    if (holder(spot) == NONE) {
        ground[spot] &= ~UNIT;
        stir(spot, who);
    }
}

static void drop_unit(unsigned char i)
{
    units[i].kind = 0;
    --peoples[PEOPLE_OF(i)].units;
    leave(units[i].spot, PEOPLE_OF(i));
}

/* ---- cities ---- */

/* The sectors of a city: its own, then those within two of it but for the corners. */
#define FIELDS  21
static unsigned char field_score[FIELDS];

#define has_building(k, item) (cities[k].built & 1 << (item) - FIRST_BUILDING)

/* The table of a people. */
static void use_people(unsigned char who)
{
    if (gives_of != who + 1) {
        mm_fetch(gives, STORE, TABLES + who * TABLE, TABLE);
        gives_of = who + 1;
    }
}

#include "fields.asm"
/* What the city works is free again. */
void release(unsigned char k);

/* The best sectors for an aim, one for each citizen, and the sums of what they give.
 * The table is that of the city's people. */
static unsigned char sum_food, sum_work, sum_know;
void pick_fields(unsigned char k, unsigned char aim);

static void choose_for(unsigned char k, unsigned char aim)
{
    register struct city* c = &cities[k];
    register unsigned char* g;
    unsigned char kind, n;

    use_people(c->owner - 1);
    pick_fields(k, aim);
    kind = ground[c->spot];
    kind = KIND(kind);
    n = gives[G_FOOD][kind];
    sum_food += n < CENTER_FOOD ? CENTER_FOOD : n;
    n = gives[G_WORK][kind];
    sum_work += n < CENTER_WORK ? CENTER_WORK : n;
    sum_know += CENTER_KNOW;
    g = has[c->owner - 1];
    if (g[PAPER]) {
        sum_know += 2;
    }
    if (g[PRINTING]) {
        sum_know += 3;
    }
    n = c->built;
    if (n & 1 << MILL - FIRST_BUILDING) {
        sum_work += sum_work >> 1;
    }
    if (n & 1 << LIBRARY - FIRST_BUILDING) {
        sum_know += sum_know >> 1;
    }
    c->gain_food = sum_food;
    c->gain_work = sum_work;
    c->gain_know = sum_know;
}

/* A city whose aim is balance does not starve when it can help it. */
static void choose_land(unsigned char k)
{
    register struct city* c = &cities[k];

    choose_for(k, c->aim);
    if (c->aim == AIM_BALANCE && c->gain_food < c->size * EATS) {
        choose_for(k, AIM_FOOD);
    }
    c->stale = 0;
}

static unsigned char can_make(unsigned char k, unsigned char item)
{
    if (item_needs[item] && !has[cities[k].owner - 1][item_needs[item]]) {
        return 0;
    }
    return item < FIRST_BUILDING || !has_building(k, item);
}

static unsigned char possible(unsigned char who, unsigned char d)
{
    unsigned char n, need;

    if (has[who][d]) {
        return 0;
    }
    for (n = 0; n < 3; ++n) {
        need = needs[d][n];
        if (need && !has[who][need]) {
            return 0;
        }
    }
    return 1;
}

/* Rare orders are in segments of their own. */
#pragma paged

/* The next one that can still do something, after unit i of the person. */
static unsigned char next_unit(unsigned char i)
{
    unsigned char n;

    for (n = 0; n < UNITS; ++n) {
        i = (i + 1) & UNITS - 1;
        if (units[i].kind && units[i].moves && !(units[i].state & (SKIP | GUARD | JOB)) && !is_sent(&units[i])) {
            return i;
        }
    }
    return NONE;
}

/* A unit has orders no more, except for work that it has begun. */
static void recall(unsigned char i)
{
    register struct unit* u = &units[i];

    u->state &= ~(GUARD | SKIP);
    if (u->state >= J_REST << 5) {
        u->state &= ~JOB;
    }
    if (is_sent(u)) {
        u->goal = NOWHERE;
    }
}

/* Rest until it is healthy or somebody comes. */
static unsigned char order_rest(unsigned char i)
{
    if (units[i].health >= HEALTH) {
        return E_HEALTHY;
    }
    recall(i);
    units[i].state |= J_REST << 5;
    return 0;
}

/* Settlers begin to work where they are. begin_turn() counts the turns. */
static unsigned char begin_job(unsigned char i, unsigned char job)
{
    register struct unit* u = &units[i];

    if (!u->moves) {
        return E_MOVES;
    }
    recall(i);
    u->state = u->state & VETERAN | job << 5 | MOVED;
    u->moves = 0;
    return 0;
}

static unsigned char order_road(unsigned char i)
{
    unsigned spot = units[i].spot;

    if (units[i].kind != SETTLERS) {
        return E_WORKERS;
    }
    if (on_road(spot)) {
        return E_DONE;
    }
    if (TERRAIN(ground[spot]) == WATER) {
        return E_NOTHING;
    }
    return has[PEOPLE_OF(i)][WHEEL] ? begin_job(i, J_ROAD) : E_WHEEL;
}

/* Fields on low land, and mines in the hills. */
static unsigned char order_improve(unsigned char i)
{
    unsigned char c = ground[units[i].spot], need = TERRAIN(c) >= HILLS ? MASONRY : FARMING;

    if (units[i].kind != SETTLERS) {
        return E_WORKERS;
    }
    if (c & CITY || TERRAIN(c) == WATER || TERRAIN(c) == FOREST) {
        return E_NOTHING;
    }
    if (c & FIXED) {
        return E_DONE;
    }
    if (!has[PEOPLE_OF(i)][need]) {
        return need == MASONRY ? E_MASONRY : E_FARMING;
    }
    return begin_job(i, J_FIELDS);
}

/* Settlers become a city. */
static unsigned char order_found(unsigned char i)
{
    unsigned char k, who = PEOPLE_OF(i), name;
    unsigned spot = units[i].spot;

    if (units[i].kind != SETTLERS) {
        return E_SETTLERS;
    }
    if (TERRAIN(ground[spot]) == PEAKS || TERRAIN(ground[spot]) == WATER) {
        return E_GROUND;
    }
    for (k = 0; k < CITIES; ++k) {
        if (cities[k].owner && apart(cities[k].spot, spot) < 3) {
            return E_CLOSE;
        }
    }
    if (peoples[who].cities >= MOST_CITIES) {
        return E_CITIES;
    }
    for (k = 0; k < CITIES && cities[k].owner; ++k) {
    }
    if (k == CITIES) {
        return E_CITIES;
    }
    memset(&cities[k], 0, sizeof(struct city));
    do {                        /* the 16 names of the people first, then the others */
        name = (who << 4) + peoples[who].named++ & TOWNS - 1;
        for (i = 0; i < CITIES && !(cities[i].owner && cities[i].name == name); ++i) {
        }
    } while (i < CITIES);
    cities[k].name = name;
    cities[k].spot = spot;
    cities[k].owner = who + 1;
    cities[k].size = 1;
    cities[k].stale = 1;
    ++peoples[who].cities;
    ground[spot] |= CITY;
    claim_land(spot);
    i = find_unit(spot, FIRST(who), FIRST(who) + UNITS);
    while (units[i].kind != SETTLERS) {
        i = find_unit(spot, i + 1, FIRST(who) + UNITS);
    }
    drop_unit(i);
    return 0;
}

/* The city loses a citizen, its walls and its plans, or is destroyed. Barbarians take
 * gold instead of the city. */
static void take_city(unsigned char k, unsigned char who)
{
    register struct city* c = &cities[k];
    unsigned char was = c->owner - 1;

    if (c->size == 1) {
        note(was, N_RAZED, who, c->name);
        release(k);
        --peoples[was].cities;
        c->owner = 0;
        ground[c->spot] &= ~CITY;
        return;
    }
    --c->size;
    c->stale = 1;
    if (who == BARBARIANS) {
        note(was, N_PLUNDER, 0, c->name);
        peoples[was].gold >>= 1;
        return;
    }
    note(was, N_TAKEN, who, c->name);
    release(k);
    --peoples[was].cities;
    ++peoples[who].cities;
    c->owner = who + 1;
    c->built &= ~(1 << WALLS - FIRST_BUILDING);
    c->making = 0;
    c->work = 0;
    c->food = 0;
    c->aim = AIM_BALANCE;
}

/* Whether a people has just lost its last city and has no settlers for another one. Its
 * units leave. */
static unsigned char has_fallen(unsigned char who)
{
    unsigned char i, end = FIRST(who) + UNITS;

    if (peoples[who].gone || peoples[who].cities) {
        return 0;
    }
    for (i = FIRST(who); i < end; ++i) {
        if (units[i].kind == SETTLERS) {
            return 0;
        }
    }
    for (i = FIRST(who); i < end; ++i) {
        if (units[i].kind) {
            drop_unit(i);
        }
    }
    peoples[who].gone = 1;
    return 1;
}

/* ---- moves and battles ---- */

#pragma resident
#pragma paged

/* What helped a unit when its strength was asked for. */
#define H_VETERAN 1
#define H_GROUND  2
#define H_WALLS   4
#define H_SPEARS  8
static unsigned char helps, helpers;    /* and how many support it */

/* How many more soldiers of a people are beside a sector, up to two. */
static unsigned char support(unsigned char i, unsigned spot)
{
    register struct unit* u;
    unsigned char k = FIRST(PEOPLE_OF(i)), end = k + UNITS, n = 0;

    u = &units[k];
    for (; k < end && n < 2; ++k, ++u) {
        if (attacks[u->kind] && k != i && apart(u->spot, spot) == 1) {
            ++n;
        }
    }
    return n;
}

/* The strength of a unit against another one, when it attacks it or is attacked by it.
 * The battle, the word for the chances and the machine all ask here. At most 3,360. */
static unsigned strength(unsigned char i, unsigned char other, unsigned char attacking)
{
    register struct unit* u = &units[i];
    unsigned char c, kind = units[other].kind;
    unsigned s;

    helps = 0;
    helpers = 0;
    if (attacking) {
        helpers = support(i, units[other].spot);
        s = attacks[u->kind] * 8 * (4 + helpers);
    } else {
        c = ground[u->spot];
        if (shelter[TERRAIN(c)] > 8) {
            helps |= H_GROUND;
        }
        s = defends[u->kind] * shelter[TERRAIN(c)] * 4;
        if (c & CITY && has_building(find_city(u->spot), WALLS)) {
            s <<= 1;
            helps |= H_WALLS;
        }
        if (u->kind == SPEARMEN && (kind == CHARIOTS || kind == KNIGHTS)) {
            s <<= 1;
            helps |= H_SPEARS;
        }
    }
    if (u->state & VETERAN) {
        helps |= H_VETERAN;
        return s * 5;
    }
    return s << 2;
}

/* The unit that defends a sector best, or NONE. */
static unsigned char defender(unsigned spot)
{
    unsigned char i, best = NONE, power, most = 0, who = holder(spot);

    if (who == NONE) {
        return NONE;
    }
    for (i = unit_at(spot, who); i != NONE; i = find_unit(spot, i + 1, FIRST(who) + UNITS)) {
        power = defends[units[i].kind] * units[i].health;
        if (power > most) {
            most = power;
            best = i;
        }
    }
    return best;
}

#define LIKELY   0
#define OPEN     1
#define UNLIKELY 2

/* How a battle with the best defender of a sector will probably end. What helps that one
 * is in foe_helps, and what helps the attacker in helps and helpers. */
static unsigned char foe_helps;

static unsigned char odds(unsigned char i, unsigned spot)
{
    unsigned char d = defender(spot);
    unsigned mine, theirs;

    if (d == NONE) {
        return LIKELY;
    }
    theirs = strength(d, i, 0) * units[d].health;
    foe_helps = helps;
    mine = strength(i, d, 1) * units[i].health;
    if (mine >= theirs + (theirs >> 1)) {
        return LIKELY;
    }
    return theirs >= mine + (mine >> 1) ? UNLIKELY : OPEN;
}

/* A unit that has lost a battle is gone, and the other one is a veteran. Who beats a
 * barbarian gets gold. */
static void beaten(unsigned char loser, unsigned char victor)
{
    unsigned char who = PEOPLE_OF(victor);

    units[victor].state |= VETERAN;
    if (PEOPLE_OF(loser) == BARBARIANS && who != BARBARIANS) {
        peoples[who].gold += REWARD;
        note(who, N_REWARD, units[victor].kind, 0);
    }
    drop_unit(loser);
}

/* The battle that is fought now. */
static unsigned char fighter, foe;
static unsigned force, both_forces;

/* A unit begins a battle with the best defender beside it, in foe. */
static unsigned char begin_attack(unsigned char i, unsigned char way)
{
    if (!attacks[units[i].kind]) {
        return E_PEACE;
    }
    if (!units[i].moves) {
        return E_MOVES;
    }
    fighter = i;
    foe = defender(beside(units[i].spot, way));
    if (foe != NONE) {
        units[i].state = units[i].state & (GUARD | VETERAN) | MOVED;    /* barbarians stay on guard */
        units[i].moves = units[i].moves > MOVE ? units[i].moves - MOVE : 0;
        force = strength(i, foe, 1);
        both_forces = force + strength(foe, i, 0);
    }
    return 0;
}

/* One of the two loses 2 of its health. Returns whether that was its end. */
static unsigned char fight_round(void)
{
    unsigned char loser = roll() % both_forces < force ? foe : fighter;

    if (units[loser].health > 2) {
        units[loser].health -= 2;
        return 0;
    }
    note(PEOPLE_OF(foe), loser == foe ? N_LOST : N_HELD, units[foe].kind, 0);
    beaten(loser, loser == foe ? fighter : foe);
    return 1;
}

static unsigned char order_attack(unsigned char i, unsigned char way)
{
    unsigned char error = begin_attack(i, way);

    if (!error && foe != NONE) {
        while (!fight_round()) {
        }
    }
    return error;
}

#pragma resident

static unsigned char order_move(unsigned char i, unsigned char way)
{
    register struct unit* u = &units[i];
    unsigned from = u->spot, spot = beside(from, way);
    unsigned char who = PEOPLE_OF(i), c, cost;

    if (spot == NOWHERE) {
        return E_EDGE;
    }
    c = ground[spot];
    if (TERRAIN(c) == WATER) {
        return E_WATER;
    }
    if (c & UNIT && foreign(spot, who)) {
        return !attacks[u->kind] ? E_PEACE : u->moves ? E_FOE : E_MOVES;
    }
    cost = u->kind == SCOUTS ? MOVE : paths[TERRAIN(c)];
    if (on_road(from) && on_road(spot)) {
        cost = 1;
    }
    if (!u->moves || (u->moves < cost && u->state & MOVED)) {
        return E_MOVES;
    }
    if (c & CITY) {
        c = find_city(spot);
        if (cities[c].owner != who + 1) {
            if (!attacks[u->kind]) {
                return E_PEACE;
            }
            take_city(c, who);
            if (who == BARBARIANS) {
                drop_unit(i);
                return 0;
            }
        }
    }
    u->moves = u->moves > cost ? u->moves - cost : 0;
    u->state = u->state & (AROUND | VETERAN) | MOVED;
    enter(i, spot);
    leave(from, who);
    return 0;
}

#pragma paged

/* A new unit, or NONE when the people has 24, or the barbarians 8. */
static unsigned char add_unit(unsigned char who, unsigned char kind, unsigned spot)
{
    register struct unit* u = units + FIRST(who);
    unsigned char i;

    if (peoples[who].units >= (who == BARBARIANS ? ALL_UNITS - RAIDERS : MOST_UNITS)) {
        return NONE;
    }
    for (i = 0; i < UNITS; ++i, ++u) {
        if (!u->kind) {
            u->kind = kind;
            u->state = 0;
            u->moves = paces[kind] * MOVE;
            u->health = HEALTH;
            u->goal = NOWHERE;
            ++peoples[who].units;
            i += FIRST(who);
            enter(i, spot);
            return i;
        }
    }
    return NONE;
}

/* What settlers have worked on is ready. */
static void end_job(unsigned char i, unsigned char job)
{
    unsigned spot = units[i].spot;

    units[i].state &= ~JOB;
    if (job == 1) {
        ground[spot] |= FIXED;
        stir(spot, BARBARIANS);         /* all cities near it */
    } else {
        make_road(spot);
    }
}

/* The units of a people can move again. Those that did not have rested. */
static void begin_turn(unsigned char who)
{
    register struct unit* u = units + FIRST(who);
    unsigned char i, job, heals, n = who == BARBARIANS ? ALL_UNITS - RAIDERS : UNITS;

    for (i = 0; i < n; ++i, ++u) {
        if (!u->kind) {
            continue;
        }
        if (!(u->state & MOVED) && u->health < HEALTH) {
            heals = ground[u->spot] & CITY ? 2 * HEALS : HEALS;
            u->health = u->health + heals > HEALTH ? HEALTH : u->health + heals;
        }
        u->state &= GUARD | AROUND | VETERAN | JOB;
        u->moves = paces[u->kind] * MOVE;
        job = u->state >> 5;
        if (job == J_REST) {
            if (u->health >= HEALTH) {
                u->state &= ~JOB;
            }
        } else if (job == 1 || job == J_ROAD - 1) {
            end_job(FIRST(who) + i, job);
        } else if (job) {
            u->state -= JOB_STEP;
        }
        if ((u->state & GUARD || job == J_REST) && who == PERSON && foe_in_sight(u->spot)) {
            recall(i);
        }
    }
}

/* ---- discoveries ---- */

/* What the sectors give a people, after what it has discovered. */
static void count_yields(unsigned char who)
{
    register unsigned char* h = has[who];
    register unsigned char i, t, food, work, know, all;

    for (i = 0; i < KINDS; ++i) {
        t = i & 15;
        food = base_food[t];
        work = base_work[t];
        know = base_know[t];
        t = TERRAIN(i);
        if (t == GRASS && h[FARMING] || t == PLAIN && h[HERDING] || t == WATER && h[SAILS]) {
            ++food;
        }
        if (t == WATER && h[COMPASS]) {
            ++know;
        }
        if (i >= KINDS / 2) {           /* fields, or a mine */
            if (t >= HILLS) {
                work += 2;
            } else {
                ++food;
            }
        }
        gives[G_FOOD][i] = food;
        gives[G_WORK][i] = work;
        gives[G_KNOW][i] = know;
        all = 1 + food + work + know;
        gives[G_AIMS + AIM_BALANCE][i] = all + all + food - 1;  /* 3, 2 and 2 times */
        gives[G_AIMS + AIM_FOOD][i] = all + food * 3;           /* or 4 times one and the others once */
        gives[G_AIMS + AIM_WORK][i] = all + work * 3;
        gives[G_AIMS + AIM_KNOW][i] = all + know * 3;
    }
    gives_of = who + 1;
    mm_stash(gives, STORE, TABLES + who * TABLE, TABLE);
}

static void learn(unsigned char who, unsigned char d)
{
    unsigned char k;

    has[who][d] = 1;
    ++peoples[who].known;
    if (extra_of[d]) {
        count_yields(who);
        for (k = 0; k < CITIES; ++k) {
            if (cities[k].owner == who + 1) {
                cities[k].stale = 1;
            }
        }
    }
    if (d == LENSES && who == PERSON) {
        far_sight = 1;
    }
}

/* ---- the turn ---- */

/* What the city was building, when there is enough work for it. */
static void make_item(unsigned char k)
{
    register struct city* c = &cities[k];
    unsigned char item = c->making, who = c->owner - 1;

    if (!item || c->work < item_cost[item]) {
        return;
    }
    if (item >= FIRST_BUILDING) {
        c->built |= 1 << item - FIRST_BUILDING;
        c->making = 0;
        c->stale = 1;
    } else {
        if ((item == SETTLERS && c->size == 1) || add_unit(who, item, c->spot) == NONE) {
            return;
        }
        if (item == SETTLERS) {
            --c->size;
            c->stale = 1;
        }
    }
    c->work -= item_cost[item];
    note(who, N_BUILT, item, c->name);
}

/* The unit that a people can spare most: outside of cities, then one of several in
 * a city, then any. */
static unsigned char spare_unit(unsigned char who)
{
    unsigned char i, last = NONE, second = NONE, first, end = FIRST(who) + UNITS;
    unsigned spot;

    for (i = FIRST(who); i < end; ++i) {
        if (!units[i].kind) {
            continue;
        }
        spot = units[i].spot;
        if (!(ground[spot] & CITY)) {
            return i;
        }
        last = i;
        first = unit_at(spot, who);
        if (first != i) {
            second = i;
        }
    }
    return second != NONE ? second : last;
}

/* The work of the units beyond the free ones, which the cities pay. */
static unsigned upkeep(unsigned char who)
{
    unsigned char n = peoples[who].units, free = peoples[who].cities * FREE_UNITS;

    return free && n > free ? n - free : 0;
}

/* What the cities of a people give in a turn, and what becomes of it. */
static void settle(unsigned char who)
{
    register struct city* c;
    register unsigned eaten;
    unsigned work = 0, due, full;
    unsigned char k, i, paid;

    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner == who + 1) {
            if (c->stale) {
                choose_land(k);
            }
            work += c->gain_work;
            peoples[who].knowledge += c->gain_know;
        }
    }
    while ((due = upkeep(who)) > work) {
        i = spare_unit(who);
        note(who, N_DISBANDED, units[i].kind, 0);
        drop_unit(i);
    }
    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner != who + 1) {
            continue;
        }
        paid = due < c->gain_work ? due : c->gain_work;
        due -= paid;
        if (c->work < 1000) {
            c->work += c->gain_work - paid;
        }
        eaten = c->size * EATS;
        c->food += c->gain_food;
        if (c->food < eaten) {
            c->food = 0;
            note(who, N_HUNGER, 0, c->name);
            if (c->size > 1) {
                --c->size;
                c->stale = 1;
            }
        } else {
            c->food -= eaten;
            full = full_store(c->size);
            if (c->food >= full) {
                c->food = full;
                if (c->size < 8 || (c->size < 16 && has_building(k, AQUEDUCT))) {
                    ++c->size;
                    c->stale = 1;
                    c->food = has_building(k, GRANARY) ? full >> 1 : 0;
                }
            }
        }
        make_item(k);
    }
    i = peoples[who].learning;
    if (i && peoples[who].knowledge >= know_cost(i)) {
        peoples[who].knowledge -= know_cost(i);
        peoples[who].learning = 0;
        learn(who, i);
        note(who, N_FOUND, i, 0);
    }
}

/* ---- going far ---- */

#pragma resident
#pragma paged

/* What count_units() finds for the people that thinks. */
static unsigned char foe_count;
static unsigned char foe_x[ALL_UNITS + 1], foe_y[ALL_UNITS + 1];        /* soldiers of all others, from 1 on,
                                           without barbarians on guard, who stay there */
static unsigned char my_settlers, my_soldiers;

#include "way.asm"
unsigned find_way(unsigned spot, unsigned goal);
void keep_roads(void);
/* Whether a soldier of another people is so near, or NONE. */
unsigned char foe_near(unsigned spot, unsigned char far);
void count_units(unsigned char who);
/* The neighbor of a sector that is nearer to another one and where a people can go: straight
 * ahead, or the first one, and rather not one that is high. Or NONE. */
unsigned char nearest_way(unsigned spot, unsigned goal, unsigned char who);
/* The same, but NONE when such steps do not lead to the goal. */
unsigned char straight_way(unsigned spot, unsigned goal, unsigned char who);

#define BY_LAND  0              /* on all land that there is, */
#define BY_KNOWN 1              /* on what the person knows, without cities of others, */
#define BY_ROAD  2              /* and there only on roads and through cities */

/* The neighbor of a sector that is the first step to another one, or NOWHERE. The map
 * waits in bank 3 meanwhile, as the search marks what it has seen. */
static unsigned way_by(unsigned spot, unsigned goal, unsigned char how)
{
    register struct city* c;
    unsigned char k;
    unsigned at = NOWHERE;

    mm_stash(ground, STORE, ASIDE, SPOTS);
    if (how != BY_LAND) {
        mm_fetch(ground, STORE, KNOWN, SPOTS);
        c = cities;
        for (k = 0; k < CITIES; ++k, ++c) {
            if (c->owner > PERSON + 1 && ground[c->spot] & CITY) {
                ground[c->spot] = WATER;
            }
        }
        if (how == BY_ROAD) {
            keep_roads();
        }
    }
    if (TERRAIN(ground[goal]) > WATER) {
        /* One that is always nearer is as short as any, and found sooner. */
        k = how == BY_KNOWN ? straight_way(spot, goal, PERSON) : NONE;
        at = k == NONE ? find_way(spot, goal) : beside(spot, k);
    }
    mm_fetch(ground, STORE, ASIDE, SPOTS);
    return at;
}

static unsigned way_to(unsigned spot, unsigned goal)
{
    return way_by(spot, goal, BY_LAND);
}

/* One that was sent goes on while it has moves. Returns why it stops for good, or 0. */
static unsigned char travel(unsigned char i)
{
    register struct unit* u = &units[i];
    unsigned char way, error, seen;
    unsigned at, goal = u->goal & ~SENT;

    look_from(u->spot);
    seen = foe_in_sight(u->spot);
    while (u->spot != goal) {
        if (!u->moves) {
            return 0;
        }
        at = on_road(u->spot) && on_road(goal) ? way_by(u->spot, goal, BY_ROAD) : NOWHERE;
        if (at == NOWHERE) {
            at = way_by(u->spot, goal, BY_KNOWN);
        }
        if (at == NOWHERE) {
            return E_NOWAY;
        }
        for (way = 0; beside(u->spot, way) != at; ++way) {
        }
        error = order_move(i, way);
        if (error) {
            return error == E_MOVES ? 0 : E_SIGHT;
        }
        look_from(u->spot);
        if (!seen && foe_in_sight(u->spot) && u->spot != goal) {
            return E_SIGHT;
        }
    }
    return E_THERE;
}

/* Send a unit of the person to a sector. It starts at once. */
static unsigned char order_go(unsigned char i, unsigned goal)
{
    unsigned char why = E_THERE;

    recall(i);
    if (units[i].spot != goal) {
        units[i].state &= ~JOB;
        units[i].goal = goal | SENT;
        why = travel(i);
    }
    if (why) {
        units[i].goal = NOWHERE;
    }
    return why;
}

/* All that were sent go on, when a turn begins. */
static void travel_all(void)
{
    register struct unit* u = units;
    unsigned char i, why;

    for (i = 0; i < UNITS; ++i, ++u) {
        if (u->kind && is_sent(u)) {
            why = foe_in_sight(u->spot) ? E_SIGHT : travel(i);
            if (why) {
                u->goal = NOWHERE;
                note(PERSON, N_HALT, u->kind, why);
            }
        }
    }
}

/* After the orders of all. */
static void finish_turn(void)
{
    unsigned char who;

    for (who = 0; who < PEOPLES; ++who) {
        settle(who);
    }
    for (who = RIVAL; who < PEOPLES; ++who) {
        if (has_fallen(who)) {
            note(PERSON, N_GONE, who, 0);
        }
    }
    ++turn;
    for (who = 0; who <= BARBARIANS; ++who) {
        begin_turn(who);
    }
    travel_all();
}

#define O_GONE  1               /* only one is left, or the person is gone */
#define O_STEAM 2
#define O_TIME  3

static unsigned points(unsigned char who)
{
    unsigned char k;
    unsigned sum = peoples[who].known * 5;

    for (k = 0; k < CITIES; ++k) {
        if (cities[k].owner == who + 1) {
            sum += cities[k].size << 1;
        }
    }
    return sum;
}

/* How the game has ended, or 0, and who has won it. */
static unsigned char over(void)
{
    unsigned char who, left = 0;
    unsigned most = 0, n;

    for (who = 0; who < PEOPLES; ++who) {
        if (has[who][STEAM]) {
            winner = who;
            return O_STEAM;
        }
        has_fallen(who);
        if (!peoples[who].gone) {
            ++left;
            n = points(who) + 1;
            if (n > most) {
                most = n;
                winner = who;
            }
        }
    }
    if (peoples[PERSON].gone || left == 1) {
        return O_GONE;
    }
    return turn > TURNS ? O_TIME : 0;
}

static void begin_rules(void)
{
    unsigned char i;

    memset(peoples, 0, sizeof(peoples));
    memset(has, 0, sizeof(has));
    memset(roads, 0, sizeof(roads));
    far_sight = 0;
    noted = 0;
    turn = 1;
    for (i = 0; i < PEOPLES; ++i) {
        count_yields(i);
    }
}

/* Four barbarians stand inland from the start, one not far from each people. */
static void post_guards(void)
{
    unsigned char n, i, near, tries;
    unsigned at;

    for (n = 0; n < PEOPLES; ++n) {
        for (tries = 0; tries < 250; ++tries) {
            at = roll() % SPOTS;
            near = apart(at, homes[n]);
            if (near < 6 || near > 9 || !worth(at) || ground[at] & UNIT) {
                continue;
            }
            for (i = 0; i < PEOPLES && apart(at, homes[i]) >= 6; ++i) {
            }
            if (i == PEOPLES) {
                i = add_unit(BARBARIANS, WARRIORS, at);
                units[i].state = GUARD;
                break;
            }
        }
    }
}

/* A new land, with settlers, warriors and scouts for each people. The seed is set. */
static void begin_game(void)
{
    unsigned char who;

    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    make_land();
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    begin_rules();
    for (who = 0; who < PEOPLES; ++who) {
        add_unit(who, SETTLERS, homes[who]);
        add_unit(who, WARRIORS, homes[who]);
        add_unit(who, SCOUTS, homes[who]);
    }
    post_guards();
    look_around();
}

#pragma resident
