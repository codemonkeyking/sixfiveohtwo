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
    unsigned char spare;
};
static struct people peoples[2];
static unsigned char has[2][DISCOVERIES + 1];
static unsigned char turn;
static unsigned char winner;

/* What a sector gives each people, by terrain and whether it is rich, and what it
 * is worth for each aim of a city. */
static unsigned char foods[2][16], works[2][16], knows[2][16];
#define AIM_BALANCE 0
#define AIM_FOOD    1
#define AIM_WORK    2
#define AIM_KNOW    3
static unsigned char scores[2][4][16];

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

/* What is told to the person when a turn is over. */
#define N_BUILT    1            /* what, and in which city */
#define N_HUNGER   2
#define N_DISBANDED 3
#define N_FOUND    4            /* a discovery */
#define N_LOST     5            /* a unit in a battle, */
#define N_HELD     6            /* and one that won when it was attacked */
#define N_TAKEN    7            /* a city by the rival */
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
#define city_name(k) town_names[cities[k].name]

/* ---- units ---- */

#define MOVED   1               /* states of a unit */
#define SKIP    2
#define GUARD   4
#define AROUND  8               /* one of the machine that is on a way around water */

/* The cities of the other people near a sector have to look at their land again. */
void stir(unsigned spot, unsigned char who);

static void enter(unsigned char i, unsigned spot)
{
    units[i].spot = spot;
    ground[spot] |= UNIT;
    stir(spot, PEOPLE_OF(i));
}

static void leave(unsigned spot, unsigned char who)
{
    if (find_unit(spot, 0, 2 * UNITS) == NONE) {
        ground[spot] &= ~UNIT;
        stir(spot, who);
    }
}

/* A new unit, or NONE when the people has 32. */
static unsigned char add_unit(unsigned char who, unsigned char kind, unsigned spot)
{
    register struct unit* u = units + FIRST(who);
    unsigned char i;

    for (i = 0; i < UNITS; ++i, ++u) {
        if (!u->kind) {
            u->kind = kind;
            u->state = 0;
            u->moves = paces[kind];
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

static void drop_unit(unsigned char i)
{
    units[i].kind = 0;
    --peoples[PEOPLE_OF(i)].units;
    leave(units[i].spot, PEOPLE_OF(i));
}

/* The next one that can still do something, after unit i of the person. */
static unsigned char next_unit(unsigned char i)
{
    unsigned char n;

    for (n = 0; n < UNITS; ++n) {
        i = (i + 1) & UNITS - 1;
        if (units[i].kind && units[i].moves && !(units[i].state & (SKIP | GUARD))) {
            return i;
        }
    }
    return NONE;
}

/* ---- cities ---- */

/* The sectors of a city: its own, then those within two of it but for the corners. */
#define FIELDS  21
static const signed char field_x[FIELDS] = { 0, 0, 1, 1, 1, 0, -1, -1, -1, -1, 0, 1, -2, -2, -2, 2, 2, 2, -1, 0, 1 };
static const signed char field_y[FIELDS] = { 0, -1, -1, 0, 1, 1, 1, 0, -1, -2, -2, -2, -1, 0, 1, -1, 0, 1, 2, 2, 2 };
static const int field_at[FIELDS] = {
    0, -64, -63, 1, 65, 64, 63, -1, -65, -129, -128, -127, -66, -2, 62, -62, 2, 66, 127, 128, 129
};
static const unsigned char bits[8] = { 1, 2, 4, 8, 16, 32, 64, 128 };

#define has_building(k, item) (cities[k].built & 1 << (item) - FIRST_BUILDING)

/* What the city works is free again. */
static void release(unsigned char k)
{
    register unsigned char i;
    register unsigned char* g = ground + cities[k].spot;

    for (i = 1; i < FIELDS; ++i) {
        if (cities[k].mask[i >> 3] & bits[i & 7]) {
            g[field_at[i]] &= ~WORKED;
        }
    }
    memset(cities[k].mask, 0, 3);
}

static unsigned char field_score[FIELDS];

/* The best sectors for an aim, one for each citizen, and what they give. */
static void choose_for(unsigned char k, unsigned char aim)
{
    register unsigned char* g = ground + cities[k].spot;
    register unsigned char i, c, best, at;
    unsigned char who = cities[k].owner - 1, n, food, work, know;
    unsigned char x = cities[k].spot & WIDE - 1, y = cities[k].spot >> 6, edge;
    unsigned char* score = scores[who][aim];

    release(k);
    edge = x < 2 || x > WIDE - 3 || y < 2 || y > DEEP - 3;
    for (i = 1; i < FIELDS; ++i) {
        field_score[i] = 0;
        if (edge && ((unsigned char)(x + field_x[i]) >= WIDE || (unsigned char)(y + field_y[i]) >= DEEP)) {
            continue;
        }
        c = g[field_at[i]];
        if (c & (WORKED | CITY) || (c & UNIT && unit_at(cities[k].spot + field_at[i], 1 - who) != NONE)) {
            continue;
        }
        field_score[i] = score[c & 15];
    }
    c = *g & 15;
    food = foods[who][c];
    if (food < CENTER_FOOD) {
        food = CENTER_FOOD;
    }
    work = works[who][c];
    if (work < CENTER_WORK) {
        work = CENTER_WORK;
    }
    know = CENTER_KNOW;
    if (has[who][PAPER]) {
        know += 2;
    }
    if (has[who][PRINTING]) {
        know += 3;
    }
    for (n = cities[k].size; n; --n) {
        best = 0;
        for (i = 1; i < FIELDS; ++i) {
            if (field_score[i] > best) {
                best = field_score[i];
                at = i;
            }
        }
        if (!best) {
            break;
        }
        field_score[at] = 0;
        cities[k].mask[at >> 3] |= bits[at & 7];
        c = g[field_at[at]];
        g[field_at[at]] = c | WORKED;
        c &= 15;
        food += foods[who][c];
        work += works[who][c];
        know += knows[who][c];
    }
    if (has_building(k, MILL)) {
        work += work >> 1;
    }
    if (has_building(k, LIBRARY)) {
        know += know >> 1;
    }
    cities[k].gain_food = food;
    cities[k].gain_work = work;
    cities[k].gain_know = know;
}

/* A city whose aim is balance does not starve when it can help it. */
static void choose_land(unsigned char k)
{
    choose_for(k, cities[k].aim);
    if (cities[k].aim == AIM_BALANCE && cities[k].gain_food < cities[k].size * EATS) {
        choose_for(k, AIM_FOOD);
    }
    cities[k].stale = 0;
}

static unsigned char can_make(unsigned char k, unsigned char item)
{
    if (item_needs[item] && !has[cities[k].owner - 1][item_needs[item]]) {
        return 0;
    }
    return item < FIRST_BUILDING || !has_building(k, item);
}

/* Rare orders are in segments of their own. */
#pragma paged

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
    if (peoples[who].cities >= 16) {
        return E_CITIES;
    }
    for (k = 0; k < CITIES && cities[k].owner; ++k) {
    }
    if (k == CITIES) {
        return E_CITIES;
    }
    memset(&cities[k], 0, sizeof(struct city));
    do {                        /* the 16 names of the people first, then the others */
        name = (who << 4) + peoples[who].named++ & 31;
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

/* The city loses a citizen, its walls and its plans, or is destroyed. */
static void take_city(unsigned char k, unsigned char who)
{
    note(1 - who, N_TAKEN, 0, cities[k].name);
    release(k);
    --peoples[cities[k].owner - 1].cities;
    if (cities[k].size == 1) {
        cities[k].owner = 0;
        ground[cities[k].spot] &= ~CITY;
        return;
    }
    ++peoples[who].cities;
    cities[k].owner = who + 1;
    --cities[k].size;
    cities[k].built &= ~(1 << WALLS - FIRST_BUILDING);
    cities[k].making = 0;
    cities[k].work = 0;
    cities[k].food = 0;
    cities[k].aim = AIM_BALANCE;
    cities[k].stale = 1;
}

#pragma resident

/* ---- moves and battles ---- */

/* What stands against an attack on a unit: at most 5 * 14 * 2. */
static unsigned char defense(unsigned char i)
{
    unsigned spot = units[i].spot;
    unsigned char d = defends[units[i].kind] * shelter[TERRAIN(ground[spot])], k;

    if (ground[spot] & CITY) {
        k = find_city(spot);
        if (has_building(k, WALLS)) {
            d <<= 1;
        }
    }
    return d;
}

/* The unit of a people that defends a sector best, or NONE. */
static unsigned char defender(unsigned spot, unsigned char who)
{
    unsigned char i, best = NONE, power, most = 0;

    if (!(ground[spot] & UNIT)) {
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

/* How a battle with the best defender of a sector will probably end. */
static unsigned char odds(unsigned char i, unsigned spot)
{
    unsigned char d = defender(spot, 1 - PEOPLE_OF(i));
    unsigned mine = attacks[units[i].kind] * 8 * units[i].health, theirs;

    if (d == NONE) {
        return LIKELY;
    }
    theirs = defense(d) * units[d].health;
    if (mine >= theirs + (theirs >> 1)) {
        return LIKELY;
    }
    return theirs >= mine + (mine >> 1) ? UNLIKELY : OPEN;
}

#pragma paged

/* One of the two loses 2 of its health in each round, until one has none. */
static unsigned char order_attack(unsigned char i, unsigned char way)
{
    unsigned spot = beside(units[i].spot, way);
    unsigned char who = PEOPLE_OF(i), d, a, all;

    if (!attacks[units[i].kind]) {
        return E_PEACE;
    }
    if (!units[i].moves) {
        return E_MOVES;
    }
    d = defender(spot, 1 - who);
    if (d == NONE) {
        return 0;
    }
    units[i].state = MOVED;
    --units[i].moves;
    a = attacks[units[i].kind] << 3;
    all = a + defense(d);
    for (;;) {
        if (chance(all) < a) {
            if (units[d].health <= 2) {
                note(1 - who, N_LOST, units[d].kind, 0);
                drop_unit(d);
                return 0;
            }
            units[d].health -= 2;
        } else {
            if (units[i].health <= 2) {
                note(1 - who, N_HELD, units[d].kind, 0);
                drop_unit(i);
                return 0;
            }
            units[i].health -= 2;
        }
    }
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
    if (c & UNIT && unit_at(spot, 1 - who) != NONE) {
        return !attacks[u->kind] ? E_PEACE : u->moves ? E_FOE : E_MOVES;
    }
    cost = paths[TERRAIN(c)];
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
        }
    }
    u->moves = u->moves > cost ? u->moves - cost : 0;
    u->state = u->state & AROUND | MOVED;
    enter(i, spot);
    leave(from, who);
    return 0;
}

/* The units of a people can move again. Those that did not have rested. */
static void begin_turn(unsigned char who)
{
    register struct unit* u = units + FIRST(who);
    unsigned char i, k;

    for (i = 0; i < UNITS; ++i, ++u) {
        if (!u->kind) {
            continue;
        }
        if (!(u->state & MOVED) && u->health < HEALTH) {
            u->health += u->health + 2 > HEALTH ? HEALTH - u->health : 2;
        }
        u->state &= GUARD | AROUND;
        u->moves = paces[u->kind];
        if (u->state & GUARD && who == PERSON) {
            for (k = FIRST(RIVAL); k < 2 * UNITS; ++k) {
                if (units[k].kind && apart(units[k].spot, u->spot) <= 2 + far_sight) {
                    u->state = 0;
                    break;
                }
            }
        }
    }
}

/* ---- discoveries ---- */

/* What the sectors give a people, after what it has discovered. */
static void count_yields(unsigned char who)
{
    static const unsigned char weights[4][3] = { { 3, 2, 2 }, { 4, 1, 1 }, { 1, 4, 1 }, { 1, 1, 4 } };
    unsigned char i, t, aim, food, work, know;

    for (i = 0; i < 16; ++i) {
        t = TERRAIN(i);
        food = base_food[i];
        work = base_work[i];
        know = base_know[i];
        if (t == GRASS && has[who][FARMING] || t == PLAIN && has[who][HERDING] || t == WATER && has[who][SAILS]) {
            ++food;
        }
        if (t == WATER && has[who][COMPASS]) {
            ++know;
        }
        foods[who][i] = food;
        works[who][i] = work;
        knows[who][i] = know;
        for (aim = 0; aim < 4; ++aim) {
            scores[who][aim][i] = 1 + food * weights[aim][0] + work * weights[aim][1] + know * weights[aim][2];
        }
    }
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

#pragma paged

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

/* After the orders of both. */
static void finish_turn(void)
{
    settle(PERSON);
    settle(RIVAL);
    ++turn;
    begin_turn(PERSON);
    begin_turn(RIVAL);
}

#define O_GONE  1               /* a people without cities and settlers */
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
    unsigned char who, i, end;

    for (who = 0; who < 2; ++who) {
        winner = 1 - who;
        if (peoples[who].cities) {
            continue;
        }
        end = FIRST(who) + UNITS;
        for (i = FIRST(who); i < end && units[i].kind != SETTLERS; ++i) {
        }
        if (i == end) {
            return O_GONE;
        }
    }
    for (winner = 0; winner < 2; ++winner) {
        if (has[winner][STEAM]) {
            return O_STEAM;
        }
    }
    winner = points(RIVAL) > points(PERSON);
    return turn > TURNS ? O_TIME : 0;
}

static void begin_rules(void)
{
    memset(peoples, 0, sizeof(peoples));
    memset(has, 0, sizeof(has));
    far_sight = 0;
    noted = 0;
    turn = 1;
    count_yields(PERSON);
    count_yields(RIVAL);
}

/* A new land, with settlers and warriors for each people. The seed is set. */
static void begin_game(void)
{
    unsigned char who;

    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    make_land();
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    begin_rules();
    for (who = 0; who < 2; ++who) {
        add_unit(who, SETTLERS, homes[who]);
        add_unit(who, WARRIORS, homes[who]);
    }
    look_around();
}

#pragma resident
