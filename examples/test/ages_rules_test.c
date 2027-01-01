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
    for (k = 0; k < 16; ++k) {
        city(PERSON, AT(5 + 4 * (k & 7), 5 + 4 * (k >> 3)), 1);
    }
    i = unit(PERSON, SETTLERS, THERE);
    EQ(order_found(i), E_CITIES);
    OK(units[i].kind);
    EQ(peoples[PERSON].cities, 16);
}

/* A city keeps its name when it is taken, so a people can need a 17th. */
static void every_city_has_its_name(void)
{
    unsigned char i, k;

    meadow();
    for (k = 0; k < 16; ++k) {
        city(PERSON, AT(5 + 4 * (k & 7), 5 + 4 * (k >> 3)), 2);
    }
    take_city(3, RIVAL);
    k = city(PERSON, THERE, 1);
    for (i = 0; i < CITIES; ++i) {
        OK(i == k || !cities[i].owner || cities[i].name != cities[k].name);
    }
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
            got_food += foods[cities[k].owner - 1][ground[at] & 15];
            got_work += works[cities[k].owner - 1][ground[at] & 15];
            got_know += knows[cities[k].owner - 1][ground[at] & 15];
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
    EQ(cities[k].gain_food, got_food + foods[PERSON][GRASS]);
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
    EQ(units[i].moves, 2);
    EQ(order_move(i, EAST), 0);
    EQ(units[i].spot, HERE + 1);
    EQ(units[i].moves, 1);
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

static void a_people_has_32_units(void)
{
    unsigned char i, k;

    meadow();
    k = city(PERSON, HERE, 5);
    for (i = 0; i < UNITS; ++i) {
        OK(unit(PERSON, WARRIORS, HERE) != NONE);
    }
    EQ(unit(PERSON, WARRIORS, HERE), NONE);
    OK(unit(RIVAL, WARRIORS, THERE) != NONE);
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

static void odds_are_what_happens(void)
{
    static const unsigned char pairs[8][2] = {
        { KNIGHTS, WARRIORS }, { SWORDSMEN, SPEARMEN }, { WARRIORS, SPEARMEN }, { CATAPULTS, MUSKETEERS },
        { ARCHERS, ARCHERS }, { CHARIOTS, ARCHERS }, { ARCHERS, SPEARMEN }, { WARRIORS, WARRIORS }
    };
    unsigned char i, won, says;

    meadow();
    for (i = 0; i < 8; ++i) {
        memset(units, 0, sizeof(units));
        ground[HERE + 1] = GRASS;
        unit(RIVAL, pairs[i][1], HERE + 1);
        says = odds(unit(PERSON, pairs[i][0], HERE), HERE + 1);
        won = fights(pairs[i][0], pairs[i][1], GRASS);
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
    EQ(defender(HERE + 1, RIVAL), k);
    units[k].health = 2;
    EQ(defender(HERE + 1, RIVAL), i);
    EQ(defender(HERE, RIVAL), NONE);
}

static void walls_double_the_defense(void)
{
    unsigned char i, k, c;
    unsigned before;

    meadow();
    c = city(RIVAL, HERE + 1, 3);
    k = unit(RIVAL, SPEARMEN, HERE + 1);
    before = defense(k);
    cities[c].built = 1 << WALLS - FIRST_BUILDING;
    EQ(defense(k), 2 * before);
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
        OK(strlen(discovery_name[d]) > 2);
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
    EQ(foods[RIVAL][GRASS], foods[PERSON][GRASS] - 1);
    know = cities[k].gain_know;
    learn(PERSON, PAPER);
    choose_land(k);
    EQ(cities[k].gain_know, know + 2);
    learn(PERSON, PRINTING);
    choose_land(k);
    EQ(cities[k].gain_know, know + 5);
    food = foods[PERSON][WATER];
    know = knows[PERSON][WATER];
    learn(PERSON, SAILS);
    learn(PERSON, COMPASS);
    EQ(foods[PERSON][WATER], food + 1);
    EQ(knows[PERSON][WATER], know + 1);
    food = foods[PERSON][PLAIN | RICH];
    learn(PERSON, HERDING);
    EQ(foods[PERSON][PLAIN | RICH], food + 1);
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
    EQ(units[i].moves, 1);
    OK(cities[k].food > 0);
    OK(cities[find_city(THERE)].food > 0);
    EQ(over(), 0);
}

static void games_end(void)
{
    unsigned char i;

    meadow();
    city(PERSON, HERE, 2);
    i = unit(RIVAL, SETTLERS, THERE);
    EQ(over(), 0);
    units[i].kind = WARRIORS;
    EQ(over(), O_GONE);
    EQ(winner, PERSON);
    units[i].kind = SETTLERS;
    turn = TURNS;
    EQ(over(), 0);
    turn = TURNS + 1;
    EQ(over(), O_TIME);
    EQ(winner, PERSON);
    turn = 5;
    learn(RIVAL, STEAM);
    EQ(over(), O_STEAM);
    EQ(winner, RIVAL);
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
    RUN(settlers_found_a_city);
    RUN(a_city_needs_its_place);
    RUN(every_city_has_its_name);
    RUN(a_city_works_what_it_wants);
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
    RUN(a_people_has_32_units);
    RUN(guards_wait_for_a_rival);
    RUN(the_stronger_mostly_wins);
    RUN(odds_are_what_happens);
    RUN(the_best_one_defends);
    RUN(walls_double_the_defense);
    RUN(rest_heals);
    RUN(an_empty_city_is_taken);
    RUN(a_small_city_is_destroyed);
    RUN(the_tree_leads_to_steam);
    RUN(knowledge_becomes_a_discovery);
    RUN(land_gives_more);
    RUN(a_turn_passes);
    RUN(games_end);
    RUN(points_are_counted);
    RUN(notes_have_an_end);
    return test_end();
}
