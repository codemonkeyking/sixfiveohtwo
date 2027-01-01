/* ages_minds_test.c: how the machine leads a people in ages, ../lib/ages/minds.h:
 * what it discovers and builds, where it settles, and how it fights. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/ages/land.h"
#include "../lib/ages/rules.h"
#include "../lib/ages/minds.h"
#define TEST_BRIEF
#include "../lib/test/test.h"

#pragma paged           /* or the tests do not fit */

#define AT(x, y) ((y) * WIDE + (x))
#define HERE    AT(20, 10)
#define THERE   AT(40, 30)

/* A meadow with water around it. */
static void meadow(void)
{
    unsigned char i;

    memset(ground, GRASS, SPOTS);
    memset(ground, WATER, WIDE);
    memset(ground + SPOTS - WIDE, WATER, WIDE);
    for (i = 0; i < DEEP; ++i) {
        ground[i * WIDE] = WATER;
        ground[i * WIDE + WIDE - 1] = WATER;
    }
    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    seed = 4711;
    judge_land();
    begin_rules();
}

static unsigned char city(unsigned char who, unsigned spot, unsigned char size)
{
    unsigned char i = add_unit(who, SETTLERS, spot);

    EQ(order_found(i), 0);
    i = find_city(spot);
    cities[i].size = size;
    return i;
}

static unsigned char make_of(unsigned char k)
{
    survey(cities[k].owner - 1);
    plan_city(k);
    return cities[k].making;
}

static void it_always_learns(void)
{
    unsigned char n, d;

    meadow();
    for (n = 0; n < DISCOVERIES; ++n) {
        survey(RIVAL);
        peoples[RIVAL].learning = 0;
        choose_learning(RIVAL);
        d = peoples[RIVAL].learning;
        OK(d);
        OK(possible(RIVAL, d));
        learn(RIVAL, d);
    }
    peoples[RIVAL].learning = 0;
    choose_learning(RIVAL);
    EQ(peoples[RIVAL].learning, 0);
    peoples[RIVAL].learning = STEAM;
    choose_learning(RIVAL);
    EQ(peoples[RIVAL].learning, STEAM);
}

static void it_learns_to_defend_itself(void)
{
    meadow();
    city(RIVAL, HERE, 3);
    add_unit(PERSON, SWORDSMEN, HERE + 3);
    learn(RIVAL, FARMING);
    learn(RIVAL, POTTERY);
    survey(RIVAL);
    choose_learning(RIVAL);
    EQ(peoples[RIVAL].learning, BRONZE);
}

static void a_defender_comes_first(void)
{
    unsigned char k;

    meadow();
    k = city(RIVAL, HERE, 4);
    EQ(make_of(k), WARRIORS);
    learn(RIVAL, BRONZE);
    EQ(make_of(k), SPEARMEN);
    add_unit(RIVAL, SPEARMEN, HERE);
    OK(make_of(k) != SPEARMEN);
    add_unit(PERSON, SWORDSMEN, HERE + 3);
    EQ(make_of(k), SPEARMEN);
}

static void settlers_while_there_is_land(void)
{
    unsigned char k;
    register unsigned at;

    meadow();
    k = city(RIVAL, HERE, 3);
    add_unit(RIVAL, WARRIORS, HERE);
    EQ(make_of(k), SETTLERS);
    cities[k].size = 1;
    OK(make_of(k) != SETTLERS);
    cities[k].size = 3;
    mm_fill(STORE, WORTH, SPOTS, 0);
    OK(make_of(k) != SETTLERS);
}

static void buildings_when_they_help(void)
{
    unsigned char k;

    meadow();
    mm_fill(STORE, WORTH, SPOTS, 0);
    k = city(RIVAL, HERE, 7);
    add_unit(RIVAL, WARRIORS, HERE);
    learn(RIVAL, POTTERY);
    EQ(make_of(k), GRANARY);
    cities[k].built = 1 << GRANARY - FIRST_BUILDING;
    learn(RIVAL, WRITING);
    EQ(make_of(k), LIBRARY);
    learn(RIVAL, AQUEDUCTS);
    cities[k].size = 8;
    EQ(make_of(k), AQUEDUCT);
    OK(can_make(k, cities[k].making));
}

static void soldiers_have_to_be_paid(void)
{
    unsigned char k, i;

    meadow();
    mm_fill(STORE, WORTH, SPOTS, 0);
    k = city(RIVAL, HERE, 3);
    choose_land(k);
    for (i = 0; i < 5; ++i) {
        add_unit(RIVAL, WARRIORS, HERE);
    }
    i = make_of(k);
    OK(i == 0 || i >= FIRST_BUILDING);
}

static void settlers_go_to_good_land(void)
{
    unsigned char i, n;

    meadow();
    city(RIVAL, HERE, 3);
    i = add_unit(RIVAL, SETTLERS, HERE);
    for (n = 0; n < 12 && peoples[RIVAL].cities == 1; ++n) {
        survey(RIVAL);
        lead_settlers(i);
        begin_turn(RIVAL);
    }
    EQ(peoples[RIVAL].cities, 2);
    EQ(units[i].kind, 0);
}

static void a_step_leads_around_water(void)
{
    unsigned char i, n;

    meadow();
    for (n = 0; n < 5; ++n) {
        ground[AT(24, 8 + n)] = WATER;
    }
    i = add_unit(RIVAL, WARRIORS, HERE);
    for (n = 0; n < 20 && units[i].spot != HERE + 8; ++n) {
        step_to(i, HERE + 8);
        begin_turn(RIVAL);
    }
    EQ(units[i].spot, HERE + 8);
    OK(n >= 8);
}

/* A bay that opens away from the goal: the way out leads back first. */
static void a_bay_is_no_trap(void)
{
    unsigned char i, n;
    register unsigned at;

    meadow();
    for (n = 0; n < 9; ++n) {
        ground[AT(24, 6 + n)] = WATER;
        ground[AT(15 + n, 6)] = WATER;
        ground[AT(15 + n, 14)] = WATER;
    }
    i = add_unit(RIVAL, WARRIORS, HERE);
    for (n = 0; n < 40 && units[i].spot != HERE + 8; ++n) {
        step_to(i, HERE + 8);
        begin_turn(RIVAL);
    }
    EQ(units[i].spot, HERE + 8);
    OK(n < 30);
    for (at = 0; at < SPOTS; ++at) {
        if (ground[at] & MARK) {
            OK(0);
        }
    }
    /* And an island is out of reach. */
    memset(ground + AT(1, 20), WATER, 62);
    EQ(way_to(HERE, THERE), NOWHERE);
    EQ(step_to(i, THERE), 0);
}

/* One turn of a soldier. */
static void lead(unsigned char i)
{
    survey(PEOPLE_OF(i));
    lead_soldier(i);
}

static void one_stays_at_home(void)
{
    unsigned char i;

    meadow();
    city(RIVAL, HERE, 3);
    city(PERSON, HERE + 6, 3);
    i = add_unit(RIVAL, KNIGHTS, HERE);
    lead(i);
    EQ(units[i].spot, HERE);
}

static void it_comes_home_in_danger(void)
{
    unsigned char i, n;

    meadow();
    city(RIVAL, HERE, 3);
    add_unit(PERSON, MUSKETEERS, HERE - 3);
    i = add_unit(RIVAL, SPEARMEN, HERE + 5);
    for (n = 0; n < 5; ++n) {
        lead(i);
        begin_turn(RIVAL);
    }
    EQ(units[i].spot, HERE);
}

static void only_the_weak_are_attacked(void)
{
    unsigned char i, k;

    meadow();
    i = add_unit(RIVAL, KNIGHTS, HERE);
    k = add_unit(PERSON, WARRIORS, HERE + 1);
    lead(i);
    OK(!units[k].kind || !units[i].kind || units[i].health < HEALTH || units[k].health < HEALTH);
    meadow();
    i = add_unit(RIVAL, WARRIORS, HERE);
    k = add_unit(PERSON, MUSKETEERS, HERE + 1);
    lead(i);
    EQ(units[i].health, HEALTH);
    EQ(units[k].health, HEALTH);
}

static void an_army_takes_a_city(void)
{
    unsigned char i, n, k;

    meadow();
    city(RIVAL, HERE, 3);
    add_unit(RIVAL, WARRIORS, HERE);
    k = city(PERSON, HERE + 8, 3);
    for (i = 0; i < 5; ++i) {
        add_unit(RIVAL, SWORDSMEN, HERE);
    }
    for (n = 0; n < 20 && cities[k].owner == PERSON + 1; ++n) {
        survey(RIVAL);
        for (i = FIRST(RIVAL); i < 2 * UNITS; ++i) {
            if (units[i].kind) {
                lead_soldier(i);
            }
        }
        begin_turn(RIVAL);
    }
    EQ(cities[k].owner, RIVAL + 1);
    OK(find_unit(HERE, FIRST(RIVAL), 2 * UNITS) != NONE);
}

static void one_soldier_starts_no_war(void)
{
    unsigned char i;

    meadow();
    city(RIVAL, HERE, 3);
    add_unit(RIVAL, WARRIORS, HERE);
    city(PERSON, HERE + 8, 3);
    i = add_unit(RIVAL, SWORDSMEN, HERE);
    lead(i);
    EQ(units[i].spot, HERE);
}

/* Both peoples, from the first turn on. */
static void it_plays_a_game(void)
{
    unsigned char n;

    seed = 99;
    begin_game();
    for (n = 0; n < 40; ++n) {
        think(PERSON);
        think(RIVAL);
        finish_turn();
    }
    OK(peoples[PERSON].cities >= 2);
    OK(peoples[RIVAL].cities >= 2);
    OK(peoples[PERSON].known >= 2);
    OK(peoples[RIVAL].known >= 2);
}

int main(void)
{
    RUN(it_always_learns);
    RUN(it_learns_to_defend_itself);
    RUN(a_defender_comes_first);
    RUN(settlers_while_there_is_land);
    RUN(buildings_when_they_help);
    RUN(soldiers_have_to_be_paid);
    RUN(settlers_go_to_good_land);
    RUN(a_step_leads_around_water);
    RUN(a_bay_is_no_trap);
    RUN(one_stays_at_home);
    RUN(it_comes_home_in_danger);
    RUN(only_the_weak_are_attacked);
    RUN(an_army_takes_a_city);
    RUN(one_soldier_starts_no_war);
    RUN(it_plays_a_game);
    return test_end();
}
