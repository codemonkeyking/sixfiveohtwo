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

/* A city that has enough to eat works, and one that is hungry does not. */
static void cities_work(void)
{
    unsigned char k, i, n;

    for (n = 3; n <= 8; n += 5) {
        meadow();
        k = city(RIVAL, HERE, n);
        for (i = 0; i < 4; ++i) {
            ground[HERE - 2 * WIDE - 1 + i] = HILLS;
            ground[HERE + 2 * WIDE - 1 + i] = HILLS;
        }
        choose_land(k);
        i = cities[k].gain_work;
        make_of(k);
        EQ(cities[k].aim, AIM_WORK);
        OK(cities[k].stale);
        choose_land(k);
        OK(cities[k].gain_work > i);
        cities[k].gain_food = n * EATS;
        make_of(k);
        EQ(cities[k].aim, AIM_BALANCE);
    }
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

/* Without a place for another city they join those that are there, and work on the land. */
static void settlers_work_when_all_is_full(void)
{
    unsigned char a, b, c, i, n, fields = 0;
    unsigned at;

    meadow();
    a = city(PERSON, HERE, 3);
    b = city(PERSON, HERE + 6, 3);
    c = city(PERSON, HERE + 3 + 5 * WIDE, 3);
    mm_fill(STORE, WORTH, SPOTS, 0);
    choose_land(a);
    choose_land(b);
    choose_land(c);
    EQ(way_by(HERE, HERE + 6, BY_ROAD), NOWHERE);
    i = add_unit(PERSON, SETTLERS, HERE);
    for (n = 0; n < 10; ++n) {          /* they know nothing that they could do */
        lead_settlers(i);
        begin_turn(PERSON);
    }
    for (at = 0; at < SPOTS / 8; ++at) {
        EQ(roads[at], 0);
    }
    learn(PERSON, WHEEL);
    learn(PERSON, FARMING);
    for (n = 0; n < 150; ++n) {
        lead_settlers(i);
        begin_turn(PERSON);
    }
    OK(units[i].kind);
    mm_stash(ground, STORE, KNOWN, SPOTS);
    OK(way_by(HERE, HERE + 6, BY_ROAD) != NOWHERE);
    OK(way_by(HERE, HERE + 3 + 5 * WIDE, BY_ROAD) != NOWHERE);
    for (at = 0; at < SPOTS; ++at) {
        fields += (ground[at] & FIXED) != 0;
    }
    OK(fields >= 2);
}

/* A people with all the cities that it may have does not look for more places. */
static void settlers_work_with_12_cities(void)
{
    unsigned char k, i, n, worked = 0;

    meadow();
    for (k = 0; k < MOST_CITIES; ++k) {
        city(RIVAL, AT(4 + 4 * (k & 7), 4 + 4 * (k >> 3)), 2);
    }
    learn(RIVAL, WHEEL);
    i = add_unit(RIVAL, SETTLERS, AT(8, 4));
    for (n = 0; n < 12; ++n) {
        lead_settlers(i);
        worked += job_of(i) != 0;
        begin_turn(RIVAL);
    }
    OK(worked >= 6);
}

/* And a people that has none builds some for it. */
static void it_builds_settlers_for_work(void)
{
    unsigned char a, k, n;

    meadow();
    a = city(RIVAL, HERE, 5);
    city(RIVAL, HERE + 6, 1);
    city(RIVAL, HERE + 12, 1);
    mm_fill(STORE, WORTH, SPOTS, 0);
    for (k = 0; k < 3; ++k) {
        for (n = 0; n < 2; ++n) {
            add_unit(RIVAL, ARCHERS, cities[k].spot);
        }
    }
    OK(make_of(a) != SETTLERS);
    learn(RIVAL, WHEEL);
    EQ(make_of(a), SETTLERS);
    OK(make_of(a + 1) != SETTLERS);     /* it is too small */
    add_unit(RIVAL, SETTLERS, HERE);
    OK(make_of(a) != SETTLERS);
}

/* Soldiers leave a place for them, also when many are free. */
static void soldiers_leave_room(void)
{
    unsigned char k, n;

    meadow();
    for (k = 0; k < MOST_CITIES; ++k) {
        n = city(RIVAL, AT(4 + 4 * (k & 7), 4 + 4 * (k >> 3)), 2);
        add_unit(RIVAL, ARCHERS, cities[n].spot);
    }
    mm_fill(STORE, WORTH, SPOTS, 0);
    while (peoples[RIVAL].units < MOST_UNITS - 2) {
        add_unit(RIVAL, ARCHERS, cities[0].spot);
    }
    for (turn = 1; turn < 5; ++turn) {
        OK(make_of(0) == 0 || make_of(0) >= FIRST_BUILDING);
    }
}

/* The same in C: a neighbor that is nearer, straight ahead first, and rather not one that
 * is high. */
static unsigned char slow_way(unsigned spot, unsigned goal, unsigned char who)
{
    static const unsigned char ahead[9] = { 7, 0, 1, 6, 0, 2, 5, 4, 3 };
    unsigned char n, way, hill = NONE, far = apart(spot, goal), c;
    unsigned char x = spot & WIDE - 1, y = spot >> 6, gx = goal & WIDE - 1, gy = goal >> 6;
    unsigned at;

    for (n = 0; n < 9; ++n) {
        way = n ? n - 1 : ahead[(gy < y ? 0 : gy == y ? 3 : 6) + (gx < x ? 0 : gx == x ? 1 : 2)];
        at = beside(spot, way);
        c = ground[at];
        if (apart(at, goal) >= far || TERRAIN(c) == WATER || (c & UNIT && foreign(at, who))) {
            continue;
        }
        if (TERRAIN(c) < HILLS) {
            return way;
        }
        if (hill == NONE) {
            hill = way;
        }
    }
    return hill;
}

static void the_nearest_step_is_right(void)
{
    unsigned char n, i;
    unsigned at, goal;

    meadow();
    for (at = 0; at < 1500; ++at) {
        goal = roll() % SPOTS;
        if (ground[goal] == GRASS) {
            ground[goal] = 1 + chance(7);
        }
    }
    for (i = 0; i < 20; ++i) {
        add_unit(i & 3, WARRIORS, AT(28 + chance(5), 18 + chance(5)));
    }
    for (n = 0; n < 250; ++n) {
        at = n & 1 ? AT(27 + chance(7), 17 + chance(7)) : AT(1 + chance(62), 1 + chance(38));
        goal = n & 2 ? at + chance(4) : AT(1 + chance(62), 1 + chance(38));
        i = nearest_way(at, goal, n & 3);
        EQ(i, slow_way(at, goal, n & 3));
    }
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

/* The nearest city is that of a third people. */
static void the_nearest_is_the_target(void)
{
    meadow();
    city(RIVAL, HERE, 3);
    city(PERSON, HERE + 15, 3);
    city(3, HERE - 7, 3);
    add_unit(2, SWORDSMEN, HERE + 30);
    add_unit(BARBARIANS, WARRIORS, HERE + 28);
    survey(RIVAL);
    EQ(target, HERE - 7);
    EQ(foe_count, 2);
    EQ(alarm, 0);
    add_unit(3, SWORDSMEN, HERE + 3);
    survey(RIVAL);
    EQ(alarm, 1);
}

static void scouts_find_a_people(void)
{
    unsigned char i, n;

    meadow();
    homes[0] = HERE;
    homes[1] = HERE + 30;
    homes[2] = HERE + 16;
    homes[3] = HERE + 20 * WIDE;
    i = add_unit(RIVAL, SCOUTS, homes[1]);
    for (n = 0; n < 8 && apart(units[i].spot, homes[2]) > 2; ++n) {
        lead_scouts(i);
        begin_turn(RIVAL);
    }
    OK(apart(units[i].spot, homes[2]) <= 2);
    OK(n <= 7);
    i = add_unit(RIVAL, SCOUTS, HERE);
    city(RIVAL, HERE, 3);
    EQ(soldiers_at(HERE, RIVAL), 0);    /* they do not defend it */
}

/* An open battle waits for a friend who is near, and riders leave spears alone. */
static void soldiers_wait_for_support(void)
{
    unsigned char i, k, d, n, early = 0;

    for (n = 0; n < 20; ++n) {
        meadow();
        seed = n * 321 + 1;
        city(RIVAL, HERE, 3);
        city(PERSON, HERE + 9, 3);
        add_unit(RIVAL, WARRIORS, HERE);
        d = add_unit(PERSON, SPEARMEN, HERE + 9);
        i = add_unit(RIVAL, SWORDSMEN, HERE + 8);
        k = add_unit(RIVAL, SWORDSMEN, HERE + 6);
        survey(RIVAL);
        lead_soldier(i);
        early += !units[i].kind || !units[d].kind;
        if (units[i].kind && units[d].kind) {
            lead_soldier(k);
            EQ(apart(units[k].spot, HERE + 9), 2);
            begin_turn(RIVAL);
            lead_soldier(k);
            EQ(apart(units[k].spot, HERE + 9), 1);
            begin_turn(RIVAL);
            lead_soldier(i);            /* now it has support */
            OK(!units[i].kind || !units[d].kind);
        }
    }
    OK(early <= 9);
}

static void riders_leave_spears_alone(void)
{
    unsigned char i, d;

    meadow();
    city(RIVAL, HERE, 3);
    d = add_unit(PERSON, SPEARMEN, HERE + 1);
    i = add_unit(RIVAL, KNIGHTS, HERE);
    add_unit(RIVAL, KNIGHTS, HERE);
    add_unit(RIVAL, KNIGHTS, HERE);
    survey(RIVAL);
    EQ(alarm, 1);
    EQ(strike(i), 0);
    units[d].kind = ARCHERS;
    EQ(strike(i), 1);
}

/* ---- barbarians ---- */

/* A soldier that no city needs goes for a barbarian near home, one that is needed not. */
static void soldiers_hunt_barbarians(void)
{
    unsigned char i, k, n;

    meadow();
    city(RIVAL, HERE, 3);
    add_unit(RIVAL, WARRIORS, HERE);
    k = add_unit(BARBARIANS, WARRIORS, HERE + 7);
    units[k].state = GUARD;
    for (n = 0; n < 9; ++n) {
        survey(RIVAL);
        lead_soldier(FIRST(RIVAL));
        begin_turn(RIVAL);
    }
    EQ(units[FIRST(RIVAL)].spot, HERE);
    i = add_unit(RIVAL, SWORDSMEN, HERE);
    for (n = 0; n < 12 && units[i].kind && units[k].kind; ++n) {
        survey(RIVAL);
        EQ(prey, HERE + 7);
        lead_soldier(i);
        begin_turn(RIVAL);
    }
    OK(!units[i].kind || !units[k].kind);
    units[k].kind = WARRIORS;
    units[k].spot = HERE + 20;          /* too far away */
    survey(RIVAL);
    EQ(prey, NOWHERE);
    city(PERSON, HERE + 30, 3);         /* the city to attack is farther than that */
    units[k].spot = HERE + 7;
    survey(RIVAL);
    EQ(prey, HERE + 7);
    EQ(target, HERE + 30);
    units[k].spot = HERE + 3;
    units[k].state = GUARD;
    survey(RIVAL);
    EQ(alarm, 0);                       /* it stays where it is */
    units[k].state = 0;
    survey(RIVAL);
    EQ(alarm, 1);
}

static void guards_keep_their_place(void)
{
    unsigned char i, k, n;

    meadow();
    city(PERSON, HERE + 6, 3);
    i = add_unit(BARBARIANS, WARRIORS, HERE);
    units[i].state = GUARD;
    for (n = 0; n < 5; ++n) {
        raid();
        begin_turn(BARBARIANS);
    }
    EQ(units[i].spot, HERE);
    k = add_unit(PERSON, SETTLERS, HERE + 1);
    raid();
    OK(!units[k].kind || !units[i].kind || units[k].health < HEALTH || units[i].health < HEALTH);
    OK(!units[i].kind || units[i].spot == HERE && units[i].state & GUARD);
}

static void raiders_come_to_a_city(void)
{
    unsigned char i, n, c;

    meadow();
    c = city(2, HERE + 6, 3);
    city(PERSON, HERE + 20, 3);
    i = add_unit(BARBARIANS, WARRIORS, HERE);
    for (n = 0; n < 10 && units[i].kind; ++n) {
        raid();
        begin_turn(BARBARIANS);
    }
    EQ(units[i].kind, 0);
    EQ(cities[c].size, 2);
    EQ(cities[c].owner, 3);
}

/* On a made map, from turn 20 on, and never more than eight. */
static void raiders_land(void)
{
    unsigned char i, k, landed = 0;

    seed = 1234;
    begin_game();
    for (i = 0; i < PEOPLES; ++i) {
        order_found(FIRST(i));
    }
    for (turn = 1; turn < 20; ++turn) {
        raid();
        EQ(peoples[BARBARIANS].units, 4);
    }
    for (; turn < 120; ++turn) {
        k = peoples[BARBARIANS].units;
        if (k <= 5) {
            land_raiders();
        }
        if (peoples[BARBARIANS].units > k) {
            ++landed;
            k = peoples[BARBARIANS].units;
            OK(k <= 8);
            for (i = RAIDERS; i < ALL_UNITS; ++i) {
                if (units[i].kind && !(units[i].state & GUARD)) {
                    EQ(near_city(units[i].spot, 4, 0), NONE);
                    EQ(in_sight(units[i].spot), 0);
                    drop_unit(i);
                }
            }
        }
    }
    OK(landed > 50);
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

/* All peoples, from the first turn on. */
static void it_plays_a_game(void)
{
    unsigned char n, i, many = 0;

    seed = 99;
    begin_game();
    for (n = 0; n < 40; ++n) {
        for (i = 0; i < PEOPLES; ++i) {
            think(i);
        }
        raid();
        finish_turn();
    }
    for (i = 0; i < PEOPLES; ++i) {
        OK(peoples[i].known >= 2);
        many += peoples[i].cities >= 2;
    }
    OK(many >= 3);
}

int main(void)
{
    RUN(cities_work);
    RUN(it_always_learns);
    RUN(it_learns_to_defend_itself);
    RUN(a_defender_comes_first);
    RUN(settlers_while_there_is_land);
    RUN(buildings_when_they_help);
    RUN(soldiers_have_to_be_paid);
    RUN(settlers_go_to_good_land);
    RUN(settlers_work_when_all_is_full);
    RUN(settlers_work_with_12_cities);
    RUN(it_builds_settlers_for_work);
    RUN(soldiers_leave_room);
    RUN(the_nearest_step_is_right);
    RUN(a_step_leads_around_water);
    RUN(a_bay_is_no_trap);
    RUN(one_stays_at_home);
    RUN(it_comes_home_in_danger);
    RUN(only_the_weak_are_attacked);
    RUN(an_army_takes_a_city);
    RUN(the_nearest_is_the_target);
    RUN(scouts_find_a_people);
    RUN(soldiers_wait_for_support);
    RUN(riders_leave_spears_alone);
    RUN(soldiers_hunt_barbarians);
    RUN(guards_keep_their_place);
    RUN(raiders_come_to_a_city);
    RUN(raiders_land);
    RUN(one_soldier_starts_no_war);
    RUN(it_plays_a_game);
    return test_end();
}
