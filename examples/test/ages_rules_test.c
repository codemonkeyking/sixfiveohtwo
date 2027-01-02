/* ages_rules_test.c: the rules of ages, ../lib/ages/rules.h: cities, what they give
 * and build, units, battles and discoveries. The numbers are in tables.h, and most
 * tests use their names. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/ages/land.h"
#include "../lib/ages/rules.h"
#define TEST_BRIEF
#include "../lib/test/test.h"

#pragma paged           /* or the tests do not fit */

#define AT(x, y) ((y) * WIDE + (x))
#define HERE    AT(20, 10)
#define THERE   AT(40, 30)

/* A meadow with nothing on it, and two peoples who know nothing. */
static void meadow(void)
{
    memset(ground, GRASS, SPOTS);
    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    seed = 4711;
    begin_rules();
}

static unsigned char unit(unsigned char who, unsigned char kind, unsigned spot)
{
    return add_unit(who, kind, spot);
}

static unsigned char city(unsigned char who, unsigned spot, unsigned char size)
{
    unsigned char i = unit(who, SETTLERS, spot);

    EQ(order_found(i), 0);
    i = find_city(spot);
    cities[i].size = size;
    cities[i].stale = 1;
    return i;
}

/* ---- names ---- */

static void names_come_from_their_file(void)
{
    char* one;
    char* two;
    char* three;

    OK(load_names());
    one = item_name(WARRIORS);
    two = discovery_name(STEAM);
    three = town_name(TOWNS - 1);
    OK(strcmp(one, "warriors") == 0);
    OK(strcmp(two, "steam engine") == 0);
    OK(strcmp(three, "Zenobri") == 0);
    OK(strcmp(item_name(LAST_ITEM), "aqueduct") == 0);
    OK(strcmp(terrain_name(PEAKS), "mountains") == 0);
    OK(strcmp(reason(E_PEACE), "They do not fight") == 0);
    OK(strcmp(reason(E_SIGHT), "Somebody is in sight") == 0);
    OK(strcmp(extra_name(X_MINES), "Settlers can dig mines") == 0);
    OK(strcmp(people_name(BARBARIANS), "barbarians") == 0);
    OK(strcmp(extra_name(X_END), "Who makes it first has won") == 0);
}

/* ---- cities ---- */

static void settlers_found_a_city(void)
{
    unsigned char i, k;

    meadow();
    i = unit(PERSON, SETTLERS, HERE);
    OK(ground[HERE] & UNIT);
    EQ(order_found(i), 0);
    EQ(units[i].kind, 0);
    OK(!(ground[HERE] & UNIT));
    OK(ground[HERE] & CITY);
    k = find_city(HERE);
    EQ(cities[k].size, 1);
    EQ(cities[k].owner, PERSON + 1);
    EQ(peoples[PERSON].cities, 1);
    i = unit(PERSON, SETTLERS, HERE + 5);
    EQ(order_found(i), 0);
    i = find_city(HERE + 5);
    OK(strcmp(city_name(i), city_name(k)) != 0);
}

static void a_city_needs_its_place(void)
{
    unsigned char i, k;

    meadow();
    city(RIVAL, HERE, 1);
    i = unit(PERSON, SETTLERS, HERE + 2 * WIDE - 1);
    EQ(order_found(i), E_CLOSE);
    EQ(units[i].kind, SETTLERS);
    units[i].spot = THERE;
    ground[THERE] = PEAKS | UNIT;
    EQ(order_found(i), E_GROUND);
    ground[THERE] = GRASS | UNIT;
    k = unit(PERSON, WARRIORS, THERE);
    EQ(order_found(k), E_SETTLERS);
    EQ(order_found(i), 0);
    meadow();
    for (k = 0; k < MOST_CITIES; ++k) {
        city(PERSON, AT(5 + 4 * (k & 7), 5 + 4 * (k >> 3)), 1);
    }
    i = unit(PERSON, SETTLERS, THERE);
    EQ(order_found(i), E_CITIES);
    OK(units[i].kind);
    EQ(peoples[PERSON].cities, MOST_CITIES);
}

/* A city keeps its name when it is taken, so a people can need more than its 16. */
static void every_city_has_its_name(void)
{
    unsigned char i, k;

    meadow();
    for (k = 0; k < MOST_CITIES; ++k) {
        city(PERSON, AT(5 + 4 * (k & 7), 5 + 4 * (k >> 3)), 2);
    }
    peoples[PERSON].named = 16;
    take_city(3, RIVAL);
    k = city(PERSON, THERE, 1);
    for (i = 0; i < CITIES; ++i) {
        OK(i == k || !cities[i].owner || cities[i].name != cities[k].name);
    }
}

static const signed char field_x[FIELDS] = { 0, 0, 1, 1, 1, 0, -1, -1, -1, -1, 0, 1, -2, -2, -2, 2, 2, 2, -1, 0, 1 };
static const signed char field_y[FIELDS] = { 0, -1, -1, 0, 1, 1, 1, 0, -1, -2, -2, -2, -1, 0, 1, -1, 0, 1, 2, 2, 2 };

static unsigned char gift(unsigned char who, unsigned char what, unsigned char kind)
{
    use_people(who);
    return gives[what][kind];
}

/* What the mask of a city works, and what that gives by the tables. */
static unsigned char worked;
static unsigned got_food, got_work, got_know;

static void count_land(unsigned char k)
{
    unsigned char i;
    unsigned at;

    worked = 0;
    got_food = got_work = got_know = 0;
    for (i = 1; i < FIELDS; ++i) {
        if (cities[k].mask[i >> 3] & 1 << (i & 7)) {
            at = cities[k].spot + field_y[i] * WIDE + field_x[i];
            ++worked;
            OK(ground[at] & WORKED);
            got_food += gift(cities[k].owner - 1, G_FOOD, ground[at] & 15);
            got_work += gift(cities[k].owner - 1, G_WORK, ground[at] & 15);
            got_know += gift(cities[k].owner - 1, G_KNOW, ground[at] & 15);
        }
    }
}

static void a_city_works_what_it_wants(void)
{
    unsigned char k, food, work;

    meadow();
    k = city(PERSON, HERE, 4);
    ground[HERE + 1] = HILLS;
    ground[HERE - 1] = HILLS;
    ground[HERE + WIDE] = FOREST | RICH;
    ground[HERE - WIDE] = FOREST;
    ground[HERE + 2] = WATER | RICH;
    cities[k].aim = AIM_WORK;
    choose_land(k);
    count_land(k);
    EQ(worked, 4);
    OK(ground[HERE + WIDE] & WORKED);
    OK(ground[HERE + 1] & WORKED);
    OK(ground[HERE - 1] & WORKED);
    EQ(cities[k].gain_work, got_work + CENTER_WORK);
    EQ(cities[k].gain_know, got_know + CENTER_KNOW);
    EQ(cities[k].gain_food, got_food + gift(PERSON, G_FOOD, GRASS));
    food = cities[k].gain_food;
    work = cities[k].gain_work;
    cities[k].aim = AIM_FOOD;
    choose_land(k);
    count_land(k);
    EQ(worked, 4);
    OK(cities[k].gain_food > food);
    OK(cities[k].gain_work < work);
    OK(!(ground[HERE + 1] & WORKED));
    cities[k].aim = AIM_KNOW;
    choose_land(k);
    OK(ground[HERE + 2] & WORKED);
    cities[k].aim = AIM_BALANCE;
    choose_land(k);
    count_land(k);
    EQ(worked, 4);
    EQ(cities[k].stale, 0);
}

/* What pick_fields() should do, a sector at a time. */
static unsigned char want[3], sums[3];

static void choose_slowly(unsigned char k, unsigned char aim)
{
    static unsigned char score[FIELDS];
    unsigned char i, n, best, at, c, who = cities[k].owner - 1;
    unsigned char x = cities[k].spot & WIDE - 1, y = cities[k].spot >> 6;

    release(k);
    memset(want, 0, 3);
    memset(sums, 0, 3);
    for (i = 1; i < FIELDS; ++i) {
        score[i] = 0;
        if ((unsigned char)(x + field_x[i]) < WIDE && (unsigned char)(y + field_y[i]) < DEEP) {
            c = ground[cities[k].spot + field_y[i] * WIDE + field_x[i]];
            if (!(c & (WORKED | CITY | UNIT))) {
                score[i] = gives[G_AIMS + aim][KIND(c)];
            }
        }
    }
    for (n = cities[k].size; n; --n) {
        best = 0;
        for (i = 1; i < FIELDS; ++i) {
            if (score[i] > best) {
                best = score[i];
                at = i;
            }
        }
        if (!best) {
            return;
        }
        score[at] = 0;
        want[at >> 3] |= 1 << (at & 7);
        c = ground[cities[k].spot + field_y[at] * WIDE + field_x[at]];
        for (i = 0; i < 3; ++i) {
            sums[i] += gives[i][KIND(c)];
        }
    }
}

static void the_choice_is_right(void)
{
    unsigned char k, n, aim, wrong = 0;
    unsigned spot;
    register unsigned at;
    register unsigned char c;

    meadow();
    learn(PERSON, FARMING);
    learn(PERSON, COMPASS);
    k = city(PERSON, HERE, 1);
    for (n = 0; n < 200; ++n) {
        if (n % 20 == 0) {
            for (at = 0; at < SPOTS; ++at) {
                c = roll();
                ground[at] = TERRAIN(c) ? c & (7 | RICH | FIXED) : WATER;
                if ((c & 0x70) == 0) {
                    ground[at] |= WORKED;       /* by others */
                }
            }
        }
        spot = n < 40 ? AT(roll() & 3, roll() & 3) : n < 80 ? AT(60 + (roll() & 3), 36 + (roll() & 3)) : roll() % SPOTS;
        cities[k].spot = spot;
        memset(cities[k].mask, 0, 3);
        cities[k].size = 1 + chance(16);
        aim = n & 3;
        use_people(PERSON);
        choose_slowly(k, aim);
        pick_fields(k, aim);
        wrong += memcmp(cities[k].mask, want, 3) != 0;
        wrong += sum_food != sums[0] || sum_work != sums[1] || sum_know != sums[2];
        release(k);
    }
    EQ(wrong, 0);
}

static void no_sector_is_worked_twice(void)
{
    static unsigned char mine[2];
    unsigned char a, b, i;
    unsigned n;
    register unsigned at;

    meadow();
    a = city(PERSON, HERE, 16);
    b = city(RIVAL, HERE + 3, 16);
    choose_land(a);
    choose_land(b);
    count_land(a);
    mine[0] = worked;
    count_land(b);
    mine[1] = worked;
    EQ(mine[0], 16);
    n = 0;
    for (at = 0; at < SPOTS; ++at) {
        if (ground[at] & WORKED) {
            ++n;
        }
    }
    EQ(n, mine[0] + mine[1]);
    /* The rival stands on one of them. */
    for (i = 1; !(cities[a].mask[i >> 3] & 1 << (i & 7)); ++i) {
    }
    at = HERE + field_y[i] * WIDE + field_x[i];
    unit(RIVAL, WARRIORS, at);
    OK(cities[a].stale);
    choose_land(a);
    OK(!(cities[a].mask[i >> 3] & 1 << (i & 7)));
}

static void the_edge_ends_a_city(void)
{
    unsigned char k;
    unsigned at;

    meadow();
    k = city(PERSON, AT(62, 1), 16);
    choose_land(k);
    count_land(k);
    /* Columns 60 to 63 and rows 0 to 3, without a corner and the city. */
    EQ(worked, 14);
    for (at = 0; at < 8; ++at) {
        OK(!(ground[AT(at, 1)] & WORKED));
        OK(!(ground[AT(at, 2)] & WORKED));
        OK(!(ground[SPOTS - 1 - at] & WORKED));
    }
}

static void cities_grow_and_starve(void)
{
    unsigned char k;

    meadow();
    k = city(PERSON, HERE, 2);
    choose_land(k);
    cities[k].food = full_store(2) - (cities[k].gain_food - 2 * EATS);
    settle(PERSON);
    EQ(cities[k].size, 3);
    EQ(cities[k].food, 0);
    OK(cities[k].stale || cities[k].mask[0]);
    cities[k].food = 0;
    settle(PERSON);
    EQ(cities[k].size, 3);
    OK(cities[k].food > 0);
    memset(ground, PEAKS, SPOTS);
    ground[HERE] |= CITY;
    cities[k].stale = 1;
    cities[k].food = 0;
    noted = 0;
    settle(PERSON);
    EQ(cities[k].size, 2);
    EQ(cities[k].food, 0);
    EQ(notes[0].kind, N_HUNGER);
    settle(PERSON);
    settle(PERSON);
    settle(PERSON);
    EQ(cities[k].size, 1);
}

static void cities_have_a_limit(void)
{
    unsigned char k;

    meadow();
    k = city(PERSON, HERE, 8);
    cities[k].food = 999;
    settle(PERSON);
    EQ(cities[k].size, 8);
    OK(cities[k].food <= full_store(8));
    cities[k].built = 1 << AQUEDUCT - FIRST_BUILDING;
    settle(PERSON);
    EQ(cities[k].size, 9);
    cities[k].size = 16;
    cities[k].food = 999;
    settle(PERSON);
    EQ(cities[k].size, 16);
}

static void a_granary_keeps_half(void)
{
    unsigned char k;

    meadow();
    k = city(PERSON, HERE, 2);
    cities[k].food = 999;
    cities[k].built = 1 << GRANARY - FIRST_BUILDING;
    settle(PERSON);
    EQ(cities[k].size, 3);
    EQ(cities[k].food, full_store(2) / 2);
}

static void what_is_discovered_can_be_built(void)
{
    unsigned char k;

    meadow();
    k = city(PERSON, HERE, 2);
    OK(can_make(k, SETTLERS));
    OK(can_make(k, WARRIORS));
    OK(!can_make(k, SPEARMEN));
    OK(!can_make(k, WALLS));
    learn(PERSON, BRONZE);
    learn(PERSON, MASONRY);
    OK(can_make(k, SPEARMEN));
    OK(can_make(k, WALLS));
    cities[k].built = 1 << WALLS - FIRST_BUILDING;
    OK(!can_make(k, WALLS));
    k = city(RIVAL, THERE, 2);
    OK(!can_make(k, SPEARMEN));
}

static void work_becomes_units(void)
{
    unsigned char k, i;

    meadow();
    k = city(PERSON, HERE, 2);
    cities[k].making = WARRIORS;
    cities[k].work = item_cost[WARRIORS] - 1;
    settle(PERSON);
    i = find_unit(HERE, 0, UNITS);
    OK(i != NONE);
    EQ(units[i].kind, WARRIORS);
    EQ(units[i].health, HEALTH);
    EQ(cities[k].work, cities[k].gain_work - 1);
    EQ(cities[k].making, WARRIORS);
    EQ(notes[0].kind, N_BUILT);
    EQ(notes[0].what, WARRIORS);
    /* Without an order the work is kept. */
    cities[k].making = 0;
    cities[k].work = 5;
    settle(PERSON);
    EQ(cities[k].work, 5 + cities[k].gain_work);
}

static void settlers_cost_a_citizen(void)
{
    unsigned char k;

    meadow();
    k = city(PERSON, HERE, 1);
    cities[k].making = SETTLERS;
    cities[k].work = 100;
    cities[k].food = 0;
    settle(PERSON);
    EQ(cities[k].size, 1);
    EQ(find_unit(HERE, 0, UNITS), NONE);
    OK(cities[k].work > 100);
    cities[k].size = 3;
    cities[k].food = 0;
    settle(PERSON);
    EQ(cities[k].size, 2);
    OK(find_unit(HERE, 0, UNITS) != NONE);
}

static void a_building_is_there_once(void)
{
    unsigned char k, before;

    meadow();
    learn(PERSON, WRITING);
    k = city(PERSON, HERE, 6);
    choose_land(k);
    before = cities[k].gain_know;
    cities[k].making = LIBRARY;
    cities[k].work = item_cost[LIBRARY];
    settle(PERSON);
    EQ(cities[k].built, 1 << LIBRARY - FIRST_BUILDING);
    EQ(cities[k].making, 0);
    choose_land(k);
    EQ(cities[k].gain_know, before + (before >> 1));
    cities[k].built |= 1 << MILL - FIRST_BUILDING;
    before = cities[k].gain_work;
    choose_land(k);
    EQ(cities[k].gain_work, before + (before >> 1));
}

static void many_units_cost_work(void)
{
    unsigned char k, i, n;

    meadow();
    k = city(PERSON, HERE, 1);
    choose_land(k);
    for (i = 0; i < 2 + 1; ++i) {
        unit(PERSON, WARRIORS, HERE);
    }
    cities[k].work = 0;
    settle(PERSON);
    EQ(peoples[PERSON].units, 3);
    EQ(cities[k].work, cities[k].gain_work - 1);
    /* More than it can pay: those outside go first, and one stays at home. */
    n = cities[k].gain_work;
    for (i = 0; i < 6; ++i) {
        unit(PERSON, ARCHERS, HERE + 1);
    }
    noted = 0;
    settle(PERSON);
    EQ(peoples[PERSON].units, 2 + n);
    EQ(notes[0].kind, N_DISBANDED);
    EQ(notes[0].what, ARCHERS);
    OK(find_unit(HERE, 0, UNITS) != NONE);
}

static void no_city_and_no_upkeep(void)
{
    meadow();
    unit(PERSON, SETTLERS, HERE);
    unit(PERSON, WARRIORS, HERE);
    settle(PERSON);
    EQ(peoples[PERSON].units, 2);
}

/* ---- units ---- */

static void units_walk(void)
{
    unsigned char i;

    meadow();
    i = unit(PERSON, CHARIOTS, HERE);
    EQ(units[i].moves, 2 * MOVE);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].spot, HERE + 1);
    EQ(units[i].moves, MOVE);
    OK(!(ground[HERE] & UNIT));
    OK(ground[HERE + 1] & UNIT);
    EQ(order_move(i, SOUTH + 1), 0);
    EQ(units[i].spot, HERE + WIDE);
    EQ(order_move(i, EAST), E_MOVES);
    EQ(units[i].spot, HERE + WIDE);
}

static void hills_take_long(void)
{
    unsigned char i;

    meadow();
    ground[HERE + 1] = HILLS;
    ground[HERE + 2] = PEAKS;
    i = unit(PERSON, WARRIORS, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].moves, 0);
    i = unit(PERSON, CHARIOTS, HERE - 1);
    EQ(order_move(i, EAST), 0);
    EQ(order_move(i, EAST), E_MOVES);   /* one is left, and two are needed */
    begin_turn(PERSON);
    EQ(order_move(i, EAST), 0);
    begin_turn(PERSON);
    EQ(order_move(i, EAST), 0);         /* three are needed, but it had not moved */
    EQ(units[i].moves, 0);
}

static void some_steps_are_refused(void)
{
    unsigned char i, k;

    meadow();
    i = unit(PERSON, SETTLERS, 0);
    EQ(order_move(i, NORTH), E_EDGE);
    ground[1] = WATER;
    EQ(order_move(i, EAST), E_WATER);
    unit(RIVAL, WARRIORS, WIDE);
    EQ(order_move(i, SOUTH), E_PEACE);
    k = unit(PERSON, WARRIORS, 0);
    EQ(order_move(k, SOUTH), E_FOE);
    EQ(units[k].spot, 0);
    units[k].moves = 0;
    units[k].state = MOVED;
    EQ(order_move(k, SOUTH), E_MOVES);
}

static void a_people_has_24_units(void)
{
    unsigned char i, k;

    meadow();
    k = city(PERSON, HERE, 5);
    for (i = 0; i < MOST_UNITS; ++i) {
        OK(unit(PERSON, WARRIORS, HERE) != NONE);
    }
    EQ(unit(PERSON, WARRIORS, HERE), NONE);
    OK(unit(RIVAL, WARRIORS, THERE) != NONE);
    for (i = 0; i < 8; ++i) {
        OK(unit(BARBARIANS, WARRIORS, THERE) >= RAIDERS);
    }
    EQ(unit(BARBARIANS, WARRIORS, THERE), NONE);
    cities[k].making = WARRIORS;
    cities[k].work = 500;
    cities[k].gain_work = 0;
    make_item(k);
    EQ(cities[k].work, 500);
}

static void guards_wait_for_a_rival(void)
{
    unsigned char i, k;

    meadow();
    i = unit(PERSON, WARRIORS, HERE);
    k = unit(PERSON, WARRIORS, HERE + 1);
    EQ(next_unit(i), k);
    EQ(next_unit(k), i);
    units[k].state = GUARD;
    EQ(next_unit(i), i);
    begin_turn(PERSON);
    EQ(units[k].state, GUARD);
    units[i].state = SKIP;
    EQ(next_unit(i), NONE);
    unit(RIVAL, WARRIORS, HERE + 3);
    begin_turn(PERSON);
    EQ(units[k].state, 0);
    EQ(units[i].state, 0);
}

/* How many of 100 battles the first one wins. */
static unsigned char fights(unsigned char a, unsigned char b, unsigned char terrain)
{
    unsigned char i, n, k, won = 0;

    for (n = 0; n < 100; ++n) {
        memset(units, 0, sizeof(units));
        memset(peoples, 0, sizeof(peoples));
        ground[HERE] = GRASS;
        ground[HERE + 1] = terrain;
        i = unit(PERSON, a, HERE);
        k = unit(RIVAL, b, HERE + 1);
        order_attack(i, EAST);
        if (units[i].kind) {
            ++won;
            EQ(units[k].kind, 0);
            EQ(units[i].spot, HERE);
            OK(units[i].health && units[i].health <= HEALTH);
            OK(!(ground[HERE + 1] & UNIT));
        } else {
            OK(units[k].kind);
            OK(ground[HERE + 1] & UNIT);
            OK(!(ground[HERE] & UNIT));
        }
    }
    return won;
}

static void the_stronger_mostly_wins(void)
{
    static unsigned char won[2];

    meadow();
    OK(fights(KNIGHTS, WARRIORS, GRASS) >= 90);
    won[0] = fights(SWORDSMEN, SPEARMEN, GRASS);
    won[1] = fights(SWORDSMEN, SPEARMEN, HILLS);
    OK(won[1] < won[0]);
    OK(won[1] > 0);
}

/* One against another, with so many more beside the defender. */
static unsigned char matched(unsigned char mine, unsigned char theirs, unsigned char friends, unsigned char trained)
{
    unsigned char n, i, k, won = 0;

    for (n = 0; n < 100; ++n) {
        memset(units, 0, sizeof(units));
        memset(peoples, 0, sizeof(peoples));
        ground[HERE + 1] = GRASS;
        i = unit(PERSON, mine, HERE);
        k = unit(RIVAL, theirs, HERE + 1);
        if (trained & 1) {
            units[i].state |= VETERAN;
        }
        if (trained & 2) {
            units[k].state |= VETERAN;
        }
        for (k = 0; k < friends; ++k) {
            unit(PERSON, ARCHERS, HERE + 2);
        }
        order_attack(i, EAST);
        won += units[i].kind != 0;
    }
    return won;
}

static void support_helps(void)
{
    unsigned char i, k, s;
    unsigned alone;

    meadow();
    i = unit(PERSON, ARCHERS, HERE);
    k = unit(RIVAL, ARCHERS, HERE + 1);
    alone = strength(i, k, 1);
    unit(PERSON, SETTLERS, HERE + 2);           /* they do not fight, */
    unit(PERSON, ARCHERS, HERE + 3);            /* and these are too far away */
    unit(3, ARCHERS, HERE + 1 + WIDE);          /* and these are others */
    EQ(strength(i, k, 1), alone);
    s = unit(PERSON, WARRIORS, HERE);           /* in the same sector */
    EQ(strength(i, k, 1), alone + alone / 4);
    unit(PERSON, WARRIORS, HERE + 1 - WIDE);
    EQ(strength(i, k, 1), alone + alone / 2);
    EQ(helpers, 2);
    unit(PERSON, WARRIORS, HERE + 2 - WIDE);
    EQ(strength(i, k, 1), alone + alone / 2);   /* no more than that */
    OK(matched(ARCHERS, ARCHERS, 2, 0) > matched(ARCHERS, ARCHERS, 0, 0));
}

static void spears_stop_riders(void)
{
    unsigned char i, k, r;

    meadow();
    k = unit(RIVAL, SPEARMEN, HERE + 1);
    i = unit(PERSON, SWORDSMEN, HERE);
    r = unit(PERSON, CHARIOTS, HERE);
    EQ(strength(k, r, 0), 2 * strength(k, i, 0));
    EQ(helps & H_SPEARS, 0);
    strength(k, r, 0);
    EQ(helps & H_SPEARS, H_SPEARS);
    units[r].kind = KNIGHTS;
    EQ(strength(k, r, 0), 2 * strength(k, i, 0));
    units[k].kind = ARCHERS;
    EQ(strength(k, r, 0), strength(k, i, 0));
}

static void who_wins_is_a_veteran(void)
{
    unsigned char i, k, n;
    unsigned before;

    meadow();
    i = unit(PERSON, KNIGHTS, HERE);
    k = unit(RIVAL, WARRIORS, HERE + 1);
    before = strength(i, k, 1);
    units[i].state |= VETERAN;
    EQ(strength(i, k, 1), before + before / 4);
    before = strength(k, i, 0);
    units[k].state |= VETERAN;
    EQ(strength(k, i, 0), before + before / 4);
    units[i].state = units[k].state = 0;
    order_attack(i, EAST);
    n = units[i].kind ? i : k;
    OK(units[n].state & VETERAN);
    begin_turn(PEOPLE_OF(n));
    OK(units[n].state & VETERAN);
    if (n == i) {
        order_move(i, WEST);
        OK(units[n].state & VETERAN);
    }
    OK(matched(ARCHERS, ARCHERS, 0, 1) > matched(ARCHERS, ARCHERS, 0, 2));
}

/* One round after another, as the screen shows them. */
static void rounds_hurt_one_each(void)
{
    unsigned char i, k, before, n = 0;

    meadow();
    i = unit(PERSON, SWORDSMEN, HERE);
    k = unit(RIVAL, SPEARMEN, HERE + 1);
    EQ(begin_attack(i, EAST), 0);
    EQ(units[i].moves, 0);
    do {
        ++n;
        before = units[i].health + units[k].health;
        if (fight_round()) {
            break;
        }
        EQ(units[i].health + units[k].health, before - 2);
    } while (n < 20);
    OK(n >= 5 && n <= 9);
    OK(!units[i].kind != !units[k].kind);
}

static void odds_are_what_happens(void)
{
    static const unsigned char pairs[14][4] = {
        { KNIGHTS, WARRIORS, 0, 0 }, { SWORDSMEN, SPEARMEN, 0, 0 }, { WARRIORS, SPEARMEN, 0, 0 },
        { CATAPULTS, MUSKETEERS, 0, 0 }, { ARCHERS, ARCHERS, 0, 0 }, { CHARIOTS, ARCHERS, 0, 0 },
        { ARCHERS, SPEARMEN, 0, 0 }, { WARRIORS, WARRIORS, 0, 0 }, { CHARIOTS, SPEARMEN, 0, 0 },
        { KNIGHTS, SPEARMEN, 0, 0 }, { ARCHERS, ARCHERS, 2, 0 }, { SWORDSMEN, SPEARMEN, 2, 0 },
        { ARCHERS, ARCHERS, 0, 1 }, { SWORDSMEN, SPEARMEN, 0, 2 }
    };
    unsigned char i, k, n, won, says;

    meadow();
    for (i = 0; i < 14; ++i) {
        won = matched(pairs[i][0], pairs[i][1], pairs[i][2], pairs[i][3]);
        memset(units, 0, sizeof(units));
        memset(peoples, 0, sizeof(peoples));
        ground[HERE + 1] = GRASS;
        n = unit(RIVAL, pairs[i][1], HERE + 1);
        units[n].state = pairs[i][3] & 2 ? VETERAN : 0;
        for (k = 0; k < pairs[i][2]; ++k) {
            unit(PERSON, ARCHERS, HERE + 2);
        }
        k = unit(PERSON, pairs[i][0], HERE);
        units[k].state = pairs[i][3] & 1 ? VETERAN : 0;
        says = odds(k, HERE + 1);
        OK(says != LIKELY || won >= 60);
        OK(says != UNLIKELY || won <= 40);
        OK(says != OPEN || (won > 20 && won < 80));
    }
}

static void the_best_one_defends(void)
{
    unsigned char i, k;

    meadow();
    unit(RIVAL, SETTLERS, HERE + 1);
    k = unit(RIVAL, SPEARMEN, HERE + 1);
    i = unit(RIVAL, ARCHERS, HERE + 1);
    EQ(defender(HERE + 1), k);
    units[k].health = 2;
    EQ(defender(HERE + 1), i);
    EQ(defender(HERE), NONE);
}

static void walls_double_the_defense(void)
{
    unsigned char i, k, c;
    unsigned before;

    meadow();
    i = unit(PERSON, SWORDSMEN, HERE);
    c = city(RIVAL, HERE + 1, 3);
    k = unit(RIVAL, SPEARMEN, HERE + 1);
    before = strength(k, i, 0);
    cities[c].built = 1 << WALLS - FIRST_BUILDING;
    EQ(strength(k, i, 0), 2 * before);
    EQ(helps & H_WALLS, H_WALLS);
    i = unit(PERSON, SETTLERS, HERE);
    EQ(order_attack(i, EAST), E_PEACE);
}

static void rest_heals(void)
{
    unsigned char i, k;

    meadow();
    i = unit(PERSON, WARRIORS, HERE);
    k = unit(PERSON, WARRIORS, HERE + 5);
    units[i].health = 4;
    units[k].health = 4;
    order_move(k, EAST);
    begin_turn(PERSON);
    OK(units[i].health > 4);
    EQ(units[k].health, 4);
    units[i].health = HEALTH - 1;
    begin_turn(PERSON);
    EQ(units[i].health, HEALTH);
}

/* In a city it goes twice as fast. */
static void a_city_heals_more(void)
{
    unsigned char i, k;

    meadow();
    city(PERSON, HERE, 2);
    i = unit(PERSON, ARCHERS, HERE);
    k = unit(PERSON, ARCHERS, THERE);
    units[i].health = 2;
    units[k].health = 2;
    begin_turn(PERSON);
    EQ(units[i].health, 6);
    EQ(units[k].health, 4);
    begin_turn(PERSON);
    begin_turn(PERSON);
    EQ(units[i].health, HEALTH);
}

static void who_rests_is_not_asked(void)
{
    unsigned char i, n;

    meadow();
    i = unit(PERSON, ARCHERS, HERE);
    EQ(order_rest(i), E_HEALTHY);
    EQ(next_unit(i), i);
    units[i].health = 4;
    units[i].state = VETERAN;
    EQ(order_rest(i), 0);
    for (n = 0; n < 2; ++n) {
        EQ(next_unit(i), NONE);
        begin_turn(PERSON);
        EQ(job_of(i), J_REST);
    }
    begin_turn(PERSON);
    EQ(units[i].health, HEALTH);
    EQ(units[i].state, VETERAN);
    EQ(next_unit(i), i);
    units[i].health = 2;                /* somebody comes */
    EQ(order_rest(i), 0);
    unit(RIVAL, WARRIORS, HERE + 2);
    begin_turn(PERSON);
    EQ(units[i].state, VETERAN);
}

/* ---- roads and work on the land ---- */

static void pave(unsigned spot, unsigned char n)
{
    for (; n; --n, ++spot) {
        make_road(spot);
    }
}

static void roads_make_it_short(void)
{
    unsigned char i, k;

    meadow();
    ground[HERE + 2] = HILLS;
    pave(HERE, 4);
    OK(road_at(HERE + 3));
    OK(!road_at(HERE + 4));
    OK(!road_at(HERE + WIDE));
    i = unit(PERSON, WARRIORS, HERE);
    k = unit(RIVAL, SCOUTS, HERE + 3);          /* and for all peoples */
    for (; units[k].spot != HERE + 1; ) {
        EQ(order_move(k, WEST), 0);
    }
    EQ(units[k].moves, 2 * MOVE - 2);
    drop_unit(k);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].moves, MOVE - 1);
    EQ(order_move(i, SOUTH), E_MOVES);          /* off the road it is not enough */
    EQ(order_move(i, EAST), 0);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].spot, HERE + 3);
    EQ(units[i].moves, 0);
    begin_turn(PERSON);
    EQ(order_move(i, EAST), 0);                 /* where it ends */
    EQ(units[i].moves, 0);
}

static void a_city_is_part_of_the_road(void)
{
    unsigned char i;

    meadow();
    city(PERSON, HERE + 1, 2);
    pave(HERE, 1);
    make_road(HERE + 2 + WIDE);
    i = unit(PERSON, WARRIORS, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(order_move(i, EAST + 1), 0);             /* over a corner */
    EQ(units[i].spot, HERE + 2 + WIDE);
    EQ(units[i].moves, MOVE - 2);
}

static void settlers_make_roads(void)
{
    unsigned char i;

    meadow();
    i = unit(PERSON, WARRIORS, HERE);
    EQ(order_road(i), E_WORKERS);
    i = unit(PERSON, SETTLERS, HERE);
    EQ(order_road(i), E_WHEEL);
    EQ(units[i].moves, MOVE);
    learn(PERSON, WHEEL);
    ground[HERE] = PEAKS | UNIT;
    EQ(order_road(i), 0);
    EQ(units[i].moves, 0);
    EQ(order_road(i), E_MOVES);
    begin_turn(PERSON);
    OK(!road_at(HERE));
    EQ(job_of(i), J_ROAD - 1);
    begin_turn(PERSON);
    OK(road_at(HERE));
    EQ(units[i].state, 0);
    EQ(units[i].moves, MOVE);
    EQ(order_road(i), E_DONE);
    units[i].spot = THERE;
    city(PERSON, THERE, 2);                     /* has one, in a way */
    i = unit(PERSON, SETTLERS, THERE);
    EQ(order_road(i), E_DONE);
}

static void work_on_the_land(void)
{
    static const unsigned char lands[7] = { GRASS, PLAIN, DESERT, HILLS, PEAKS, FOREST, GRASS };
    unsigned char i, n, t, what;

    for (n = 0; n < 7; ++n) {
        meadow();
        t = lands[n];
        what = t >= HILLS ? G_WORK : G_FOOD;
        i = unit(PERSON, SETTLERS, HERE);
        ground[HERE] = t | UNIT;
        if (t == FOREST) {
            learn(PERSON, MASONRY);
            learn(PERSON, FARMING);
            EQ(order_improve(i), E_NOTHING);
            EQ(units[i].moves, MOVE);
            continue;
        }
        EQ(order_improve(i), t >= HILLS ? E_MASONRY : E_FARMING);
        learn(PERSON, t >= HILLS ? MASONRY : FARMING);
        EQ(order_improve(i), 0);
        begin_turn(PERSON);
        begin_turn(PERSON);
        begin_turn(PERSON);
        EQ(next_unit(i), NONE);
        OK(!(ground[HERE] & FIXED));
        if (n == 6) {                           /* called away */
            EQ(order_move(i, EAST), 0);
            begin_turn(PERSON);
            OK(!(ground[HERE] & FIXED));
            EQ(units[i].state, 0);
            continue;
        }
        begin_turn(PERSON);
        OK(ground[HERE] & FIXED);
        EQ(next_unit(i), i);
        EQ(order_improve(i), E_DONE);
        EQ(gift(PERSON, what, t | KINDS / 2), gift(PERSON, what, t) + (t >= HILLS ? 2 : 1));
        EQ(gift(PERSON, G_KNOW, t | KINDS / 2), gift(PERSON, G_KNOW, t));
    }
}

/* The city that works the sector has more when the turn ends. */
static void fields_feed_a_city(void)
{
    unsigned char i, k;
    unsigned char food;

    meadow();
    memset(ground, FOREST, SPOTS);
    ground[HERE] = GRASS;
    ground[HERE + 1] = PLAIN | RICH;
    learn(PERSON, FARMING);
    k = city(PERSON, HERE, 1);
    choose_land(k);
    OK(ground[HERE + 1] & WORKED);
    food = cities[k].gain_food;
    i = unit(PERSON, SETTLERS, HERE + 1);
    EQ(order_improve(i), 0);
    for (i = 0; i < 4; ++i) {
        begin_turn(PERSON);
    }
    OK(cities[k].stale);
    choose_land(k);
    EQ(cities[k].gain_food, food + 1);
    i = unit(PERSON, SETTLERS, HERE);
    EQ(order_improve(i), E_NOTHING);            /* a city stands there */
}

/* ---- going far ---- */

/* A meadow with water around it, of which the person knows all. */
static void island(void)
{
    unsigned char i;

    meadow();
    memset(ground, WATER, WIDE);
    memset(ground + SPOTS - WIDE, WATER, WIDE);
    for (i = 0; i < DEEP; ++i) {
        ground[i * WIDE] = WATER;
        ground[i * WIDE + WIDE - 1] = WATER;
    }
    peoples[1].gone = peoples[2].gone = peoples[3].gone = 1;    /* or the news is of that */
}

static void know_all(void)
{
    mm_stash(ground, STORE, KNOWN, SPOTS);
}

static void a_unit_goes_far(void)
{
    unsigned char i, n;

    island();
    know_all();
    city(PERSON, HERE + 9, 2);
    know_all();
    i = unit(PERSON, WARRIORS, HERE);
    noted = 0;
    EQ(order_go(i, HERE), E_THERE);
    EQ(order_go(i, HERE + 9), 0);
    for (n = 1; n < 9; ++n) {
        EQ(next_unit(i), NONE);
        EQ(noted, 0);
        finish_turn();
    }
    EQ(units[i].spot, HERE + 9);
    EQ(noted, 1);
    EQ(notes[0].kind, N_HALT);
    EQ(notes[0].what, WARRIORS);
    EQ(notes[0].name, E_THERE);
    begin_turn(PERSON);
    EQ(next_unit(i), i);
}

static void it_goes_around_water(void)
{
    unsigned char i, n;
    unsigned at;

    island();
    for (n = 0; n < 9; ++n) {
        ground[AT(24, 6 + n)] = WATER;
        ground[AT(15 + n, 6)] = WATER;
        ground[AT(15 + n, 14)] = WATER;
    }
    ground[AT(2, 2)] |= FIXED;
    know_all();
    i = unit(PERSON, WARRIORS, HERE);
    EQ(order_go(i, HERE + 8), 0);
    for (n = 0; n < 30 && units[i].spot != HERE + 8; ++n) {
        finish_turn();
    }
    EQ(units[i].spot, HERE + 8);
    OK(ground[AT(2, 2)] & FIXED);               /* the map is as it was */
    n = 0;
    for (at = 0; at < SPOTS; ++at) {
        n += (ground[at] & FIXED) != 0;
    }
    EQ(n, 1);
}

static void it_needs_a_way_that_is_known(void)
{
    unsigned char i;

    island();
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    i = unit(PERSON, WARRIORS, HERE);
    EQ(order_go(i, THERE), E_NOWAY);
    look_from(HERE);
    look_from(THERE);
    EQ(order_go(i, THERE), E_NOWAY);
    EQ(units[i].spot, HERE);
    EQ(units[i].moves, MOVE);
    know_all();
    memset(ground + AT(1, 20), WATER, 62);
    know_all();
    EQ(order_go(i, THERE), E_NOWAY);
    EQ(order_go(i, AT(5, 20)), E_NOWAY);        /* into the water */
    city(RIVAL, HERE + 6, 3);
    know_all();
    EQ(order_go(i, HERE + 6), E_NOWAY);         /* nobody is attacked by this */
    EQ(next_unit(i), i);
}

static void it_stops_for_others(void)
{
    unsigned char i, k;

    island();
    know_all();
    i = unit(PERSON, SETTLERS, HERE);
    unit(RIVAL, WARRIORS, HERE + 5);
    noted = 0;
    EQ(order_go(i, HERE + 9), 0);
    finish_turn();
    EQ(units[i].spot, HERE + 2);
    finish_turn();
    EQ(units[i].spot, HERE + 3);
    EQ(noted, 1);
    EQ(notes[0].name, E_SIGHT);
    begin_turn(PERSON);
    EQ(next_unit(i), i);
    /* A city that was founded meanwhile is not entered. */
    island();
    know_all();
    k = city(RIVAL, HERE + 2, 3);
    i = unit(PERSON, CHARIOTS, HERE);
    EQ(order_go(i, HERE + 4), 0);
    EQ(apart(units[i].spot, HERE + 4), 2);
    EQ(cities[k].owner, RIVAL + 1);
}

/* Roads that lead all the way are taken, also when they are longer. */
static void it_follows_the_road(void)
{
    unsigned char i, n;

    island();
    city(PERSON, HERE, 2);
    city(PERSON, HERE + 8, 2);
    for (n = 1; n < 8; ++n) {
        make_road(HERE + n + (n == 1 || n == 7 ? WIDE : 2 * WIDE));
    }
    know_all();
    i = unit(PERSON, WARRIORS, HERE);
    EQ(order_go(i, HERE + 8), 0);
    EQ(units[i].spot, HERE + 2 * WIDE + 3);
    finish_turn();
    finish_turn();
    EQ(units[i].spot, HERE + 8);
    EQ(units[i].moves, 1);
}

static void an_empty_city_is_taken(void)
{
    unsigned char i, k, c;

    meadow();
    c = city(RIVAL, HERE + 1, 4);
    cities[c].built = 1 << WALLS - FIRST_BUILDING | 1 << GRANARY - FIRST_BUILDING;
    cities[c].making = WARRIORS;
    choose_land(c);
    k = unit(PERSON, SETTLERS, HERE);
    EQ(order_move(k, EAST), E_PEACE);
    i = unit(PERSON, SWORDSMEN, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].spot, HERE + 1);
    EQ(cities[c].owner, PERSON + 1);
    EQ(cities[c].size, 3);
    EQ(cities[c].built, 1 << GRANARY - FIRST_BUILDING);
    EQ(cities[c].making, 0);
    EQ(peoples[PERSON].cities, 1);
    EQ(peoples[RIVAL].cities, 0);
}

static void a_small_city_is_destroyed(void)
{
    unsigned char i, c;
    register unsigned at;

    meadow();
    c = city(RIVAL, HERE + 1, 1);
    choose_land(c);
    i = unit(PERSON, SWORDSMEN, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(cities[c].owner, 0);
    EQ(find_city(HERE + 1), NONE);
    for (at = 0; at < SPOTS; ++at) {
        if (ground[at] & (CITY | WORKED)) {
            OK(0);
        }
    }
}

/* ---- discoveries ---- */

static void the_tree_leads_to_steam(void)
{
    unsigned char d, n, i, gives;

    meadow();
    for (d = 1; d <= DISCOVERIES; ++d) {
        for (n = 0; n < 3; ++n) {
            OK(needs[d][n] < d);        /* so there is no circle, and the order holds */
        }
        OK(strlen(discovery_name(d)) > 2);
        gives = extra_of[d] != 0;
        for (i = 1; i <= LAST_ITEM; ++i) {
            gives += item_needs[i] == d;
        }
        EQ(gives, 1);
    }
    OK(needs[STEAM][0]);
    /* Everything is on the way to something, or gives something. */
    for (d = 1; d <= DISCOVERIES; ++d) {
        OK(possible(PERSON, d) == (needs[d][0] == 0));
    }
    for (d = 1; d <= DISCOVERIES; ++d) {
        OK(possible(PERSON, d));
        learn(PERSON, d);
        OK(!possible(PERSON, d));
    }
    EQ(peoples[PERSON].known, DISCOVERIES);
    EQ(peoples[RIVAL].known, 0);
}

static void knowledge_becomes_a_discovery(void)
{
    unsigned char k;

    meadow();
    k = city(PERSON, HERE, 3);
    choose_land(k);
    learn(PERSON, FARMING);
    noted = 0;
    peoples[PERSON].learning = POTTERY;
    peoples[PERSON].knowledge = know_cost(POTTERY) - 1;
    OK(!can_make(k, GRANARY));
    settle(PERSON);
    OK(has[PERSON][POTTERY]);
    OK(can_make(k, GRANARY));
    EQ(peoples[PERSON].learning, 0);
    EQ(peoples[PERSON].knowledge, cities[k].gain_know - 1);
    EQ(notes[0].kind, N_FOUND);
    EQ(notes[0].what, POTTERY);
}

static void land_gives_more(void)
{
    unsigned char k, food, know;

    meadow();
    k = city(PERSON, HERE, 4);
    choose_land(k);
    food = cities[k].gain_food;
    learn(PERSON, FARMING);
    OK(cities[k].stale);
    choose_land(k);
    EQ(cities[k].gain_food, food + 5);
    EQ(gift(RIVAL, G_FOOD, GRASS), gift(PERSON, G_FOOD, GRASS) - 1);
    know = cities[k].gain_know;
    learn(PERSON, PAPER);
    choose_land(k);
    EQ(cities[k].gain_know, know + 2);
    learn(PERSON, PRINTING);
    choose_land(k);
    EQ(cities[k].gain_know, know + 5);
    food = gift(PERSON, G_FOOD, WATER);
    know = gift(PERSON, G_KNOW, WATER);
    learn(PERSON, SAILS);
    learn(PERSON, COMPASS);
    EQ(gift(PERSON, G_FOOD, WATER), food + 1);
    EQ(gift(PERSON, G_KNOW, WATER), know + 1);
    food = gift(PERSON, G_FOOD, PLAIN | RICH);
    learn(PERSON, HERDING);
    EQ(gift(PERSON, G_FOOD, PLAIN | RICH), food + 1);
    EQ(far_sight, 0);
    learn(RIVAL, LENSES);
    EQ(far_sight, 0);
    learn(PERSON, LENSES);
    EQ(far_sight, 1);
}

/* ---- the turn and the end ---- */

static void a_turn_passes(void)
{
    unsigned char k, i;

    meadow();
    k = city(PERSON, HERE, 2);
    city(RIVAL, THERE, 2);
    i = unit(PERSON, WARRIORS, HERE);
    order_move(i, EAST);
    turn = 7;
    finish_turn();
    EQ(turn, 8);
    EQ(units[i].moves, MOVE);
    OK(cities[k].food > 0);
    OK(cities[find_city(THERE)].food > 0);
    EQ(over(), 0);
}

static void games_end(void)
{
    unsigned char i, k;

    meadow();
    city(PERSON, HERE, 2);
    i = unit(RIVAL, SETTLERS, THERE);
    k = city(2, THERE + 10, 3);
    unit(3, WARRIORS, THERE + 5);
    EQ(over(), 0);
    EQ(peoples[3].gone, 1);             /* no city, no settlers: its warriors leave */
    EQ(peoples[3].units, 0);
    EQ(peoples[RIVAL].gone, 0);
    units[i].kind = WARRIORS;
    EQ(over(), 0);
    take_city(k, PERSON);
    EQ(over(), O_GONE);
    EQ(winner, PERSON);

    meadow();                           /* three are left, and the person is not */
    city(RIVAL, HERE, 2);
    city(2, THERE, 5);
    city(3, THERE + 10, 2);
    EQ(over(), O_GONE);
    EQ(winner, 2);

    meadow();
    for (i = 0; i < PEOPLES; ++i) {
        city(i, HERE + 5 * i, i == 3 ? 4 : 2);
    }
    turn = TURNS;
    EQ(over(), 0);
    turn = TURNS + 1;
    EQ(over(), O_TIME);
    EQ(winner, 3);
    turn = 5;
    learn(2, STEAM);
    EQ(over(), O_STEAM);
    EQ(winner, 2);
}

static void a_fallen_people_is_told_once(void)
{
    meadow();
    city(PERSON, HERE, 2);
    city(RIVAL, THERE, 2);
    city(2, THERE + 10, 2);
    noted = 0;
    finish_turn();
    EQ(noted, 1);
    EQ(notes[0].kind, N_GONE);
    EQ(notes[0].what, 3);
    noted = 0;
    finish_turn();
    EQ(noted, 0);
}

/* A third people stands in the way, and loses its city. */
static void all_are_foes(void)
{
    unsigned char i, c;

    meadow();
    c = city(2, HERE + 1, 3);
    i = unit(RIVAL, SWORDSMEN, HERE);
    unit(3, WARRIORS, HERE - 1);
    EQ(order_move(i, WEST), E_FOE);
    OK(foreign(HERE - 1, RIVAL));
    OK(!foreign(HERE, RIVAL));
    EQ(holder(HERE + 1), NONE);
    EQ(order_move(i, EAST), 0);
    EQ(cities[c].owner, RIVAL + 1);
    EQ(peoples[2].cities, 0);
    EQ(noted, 0);                       /* the person is not told */
    c = city(PERSON, THERE, 3);
    take_city(c, 3);
    EQ(notes[0].kind, N_TAKEN);
    EQ(notes[0].what, 3);
}

static void scouts_go_over_all_land(void)
{
    unsigned char i;

    meadow();
    ground[HERE + 1] = PEAKS;
    ground[HERE + 2] = PEAKS;
    i = unit(PERSON, SCOUTS, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].spot, HERE + 2);
    EQ(units[i].moves, 0);
    begin_turn(PERSON);
    unit(RIVAL, WARRIORS, HERE + 3);
    EQ(order_move(i, EAST), E_PEACE);
    i = city(PERSON, THERE, 2);
    OK(can_make(i, SCOUTS));
}

/* ---- barbarians ---- */

static void beating_barbarians_pays(void)
{
    unsigned char i, n, k;

    meadow();
    peoples[PERSON].gold = 5;
    i = unit(PERSON, KNIGHTS, HERE);
    for (n = 0; n < 10 && !peoples[BARBARIANS].units; ++n) {
        k = unit(BARBARIANS, WARRIORS, HERE + 1);
        units[k].state = GUARD;
        units[i].moves = MOVE;
        units[i].health = HEALTH;
        order_attack(i, EAST);
        if (!units[i].kind) {
            i = unit(PERSON, KNIGHTS, HERE);
        }
    }
    OK(peoples[PERSON].gold >= 15);
    EQ(peoples[PERSON].gold % 10, 5);
    EQ(notes[0].kind, N_REWARD);
    EQ(peoples[BARBARIANS].gold, 0);
}

static void barbarians_plunder(void)
{
    unsigned char i, c;

    meadow();
    c = city(PERSON, HERE + 1, 4);
    peoples[PERSON].gold = 40;
    i = unit(BARBARIANS, WARRIORS, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].kind, 0);
    EQ(peoples[BARBARIANS].units, 0);
    EQ(cities[c].owner, PERSON + 1);
    EQ(cities[c].size, 3);
    EQ(peoples[PERSON].gold, 20);
    EQ(peoples[PERSON].cities, 1);
    EQ(notes[0].kind, N_PLUNDER);
    OK(!(ground[HERE] & UNIT));
    cities[c].size = 1;
    i = unit(BARBARIANS, WARRIORS, HERE);
    EQ(order_move(i, EAST), 0);
    EQ(cities[c].owner, 0);
    EQ(peoples[PERSON].cities, 0);
    EQ(peoples[BARBARIANS].cities, 0);
}

static void guards_stand_from_the_start(void)
{
    unsigned char n, i, k;

    for (n = 1; n <= 5; ++n) {
        seed = n * 777;
        begin_game();
        EQ(peoples[BARBARIANS].units, 4);
        for (i = RAIDERS; i < RAIDERS + 4; ++i) {
            OK(units[i].state & GUARD);
            for (k = 0; k < PEOPLES; ++k) {
                OK(apart(units[i].spot, homes[k]) >= 6);
            }
        }
        for (k = 0; k < PEOPLES; ++k) {
            EQ(peoples[k].units, 3);
        }
    }
}

static void points_are_counted(void)
{
    unsigned before;

    meadow();
    EQ(points(PERSON), 0);
    city(PERSON, HERE, 4);
    before = points(PERSON);
    OK(before > 0);
    learn(PERSON, ARCHERY);
    OK(points(PERSON) > before);
    EQ(points(RIVAL), 0);
}

static void notes_have_an_end(void)
{
    unsigned char i;

    meadow();
    for (i = 0; i < 100; ++i) {
        note(PERSON, N_HUNGER, 0, 0);
    }
    EQ(noted, NOTES);
    noted = 0;
    note(RIVAL, N_HUNGER, 0, 0);
    EQ(noted, 0);
}

int main(void)
{
    RUN(names_come_from_their_file);
    RUN(settlers_found_a_city);
    RUN(a_city_needs_its_place);
    RUN(every_city_has_its_name);
    RUN(a_city_works_what_it_wants);
    RUN(the_choice_is_right);
    RUN(no_sector_is_worked_twice);
    RUN(the_edge_ends_a_city);
    RUN(cities_grow_and_starve);
    RUN(cities_have_a_limit);
    RUN(a_granary_keeps_half);
    RUN(what_is_discovered_can_be_built);
    RUN(work_becomes_units);
    RUN(settlers_cost_a_citizen);
    RUN(a_building_is_there_once);
    RUN(many_units_cost_work);
    RUN(no_city_and_no_upkeep);
    RUN(units_walk);
    RUN(hills_take_long);
    RUN(some_steps_are_refused);
    RUN(a_people_has_24_units);
    RUN(guards_wait_for_a_rival);
    RUN(the_stronger_mostly_wins);
    RUN(support_helps);
    RUN(spears_stop_riders);
    RUN(who_wins_is_a_veteran);
    RUN(rounds_hurt_one_each);
    RUN(odds_are_what_happens);
    RUN(the_best_one_defends);
    RUN(walls_double_the_defense);
    RUN(rest_heals);
    RUN(a_city_heals_more);
    RUN(who_rests_is_not_asked);
    RUN(roads_make_it_short);
    RUN(a_city_is_part_of_the_road);
    RUN(settlers_make_roads);
    RUN(work_on_the_land);
    RUN(fields_feed_a_city);
    RUN(a_unit_goes_far);
    RUN(it_goes_around_water);
    RUN(it_needs_a_way_that_is_known);
    RUN(it_stops_for_others);
    RUN(it_follows_the_road);
    RUN(an_empty_city_is_taken);
    RUN(a_small_city_is_destroyed);
    RUN(the_tree_leads_to_steam);
    RUN(knowledge_becomes_a_discovery);
    RUN(land_gives_more);
    RUN(a_turn_passes);
    RUN(games_end);
    RUN(a_fallen_people_is_told_once);
    RUN(all_are_foes);
    RUN(scouts_go_over_all_land);
    RUN(beating_barbarians_pays);
    RUN(barbarians_plunder);
    RUN(guards_stand_from_the_start);
    RUN(points_are_counted);
    RUN(notes_have_an_end);
    return test_end();
}
