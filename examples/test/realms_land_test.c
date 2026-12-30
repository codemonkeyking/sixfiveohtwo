/* realms_land_test.c: the map of realms, ../lib/realms/land.h: its sectors, how it
 * is made by chance, and what a person sees of it. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/realms/land.h"
#define TEST_BRIEF
#include "../lib/test/test.h"

static void chance_follows_the_seed(void)
{
    unsigned a, b;
    unsigned char i;

    seed = 77;
    a = roll();
    b = roll();
    OK(a != b);
    seed = 77;
    EQ(roll(), a);
    EQ(roll(), b);
    /* What the shifts of fast.asm give in C. */
    for (i = 0; i < 100; ++i) {
        a = seed;
        a ^= a << 7;
        a ^= a >> 9;
        a ^= a << 8;
        EQ(roll(), a);
    }
    for (i = 0; i < 200; ++i) {
        OK(chance(6) < 6);
    }
}

static void a_sector_comes_back(void)
{
    static struct sector s, t;

    s.people = 1234;
    s.soil = 7;
    s.ore = 2;
    s.fort = 0;
    put_sector(SPOTS - 1, &s);
    get_sector(SPOTS - 1, &t);
    EQ(t.people, 1234);
    EQ(t.soil, 7);
    EQ(t.ore, 2);
    ground[100] = TOWN | 3 << 3 | HILLS;
    EQ(TERRAIN(ground[100]), HILLS);
    EQ(OWNER(ground[100]), 3);
    EQ(USE(ground[100]), TOWN);
}

static void a_row_comes_back(void)
{
    static struct sector s;

    get_row(5, row);
    row[63].people = 99;
    put_row(5, row);
    get_sector(5 * WIDE + 63, &s);
    EQ(s.people, 99);
}

static void the_edges_have_no_neighbors(void)
{
    EQ(beside(0, NORTH), NOWHERE);
    EQ(beside(0, WEST), NOWHERE);
    EQ(beside(0, EAST), 1);
    EQ(beside(0, SOUTH), WIDE);
    EQ(beside(SPOTS - 1, SOUTH), NOWHERE);
    EQ(beside(SPOTS - 1, EAST), NOWHERE);
    EQ(beside(WIDE, WEST), NOWHERE);
    EQ(beside(WIDE, NORTH), 0);
}

static void distance_is_the_larger_one(void)
{
    EQ(apart(0, 5), 5);
    EQ(apart(3 * WIDE + 10, 9 * WIDE + 8), 6);
    EQ(apart(9 * WIDE + 8, 3 * WIDE + 10), 6);
    EQ(apart(0, SPOTS - 1), 63);
    EQ(apart(39 * WIDE + 5, 5), 39);
}

static void armies_are_found(void)
{
    memset(armies, 0, sizeof(armies));
    armies[40].spot = 1000;
    armies[40].men = 256;
    armies[50].spot = 1000;
    armies[50].men = 1;
    armies[7].spot = 1000;
    EQ(find(1000, 0, 64), 40);
    EQ(find(1000, 41, 64), 50);
    EQ(find(1000, 0, 40), NONE);
    EQ(find(1000, 51, 64), NONE);
    EQ(find(1000 + 256, 0, 64), NONE);
    EQ(find(1000, 40, 40), NONE);
}

/* Over 20 seeds, what holds for every map. */
static void every_map_can_be_played(void)
{
    static struct sector s;
    static unsigned found[TERRAINS];
    unsigned char i, k, n, hills;
    unsigned at, there;
    register unsigned spot;

    for (n = 1; n <= 20; ++n) {
        seed = n * 777u;
        make_land();
        memset(found, 0, sizeof(found));
        for (spot = 0; spot < SPOTS; ++spot) {
            ++found[TERRAIN(ground[spot])];
        }
        EQ(found[UNSEEN], 0);
        for (i = WATER; i < TERRAINS; ++i) {
            OK(found[i] > 40);
        }
        for (i = 0; i < WIDE; ++i) {
            OK(ground[i] == WATER && ground[SPOTS - 1 - i] == WATER);
        }
        for (i = 0; i < DEEP; ++i) {
            OK(ground[i * WIDE] == WATER && ground[i * WIDE + WIDE - 1] == WATER);
        }
        for (i = 1; i <= REALMS; ++i) {
            EQ(OWNER(ground[homes[i - 1]]), i);
        }
        /* From the first town the sea does not cut off the others. */
        fill(homes[0]);
        for (i = 0; i < REALMS; ++i) {
            at = homes[i];
            OK(USE(ground[at]) == TOWN);
            OK(reached(at));
            for (k = 0; k < i; ++k) {
                OK(apart(at, homes[k]) >= 14);
            }
            hills = 0;
            for (k = 0; k < 4; ++k) {
                there = beside(at, k);
                get_sector(there, &s);
                if (s.ore >= 4) {
                    ++hills;
                }
            }
            OK(hills);
            get_sector(at, &s);
            OK(s.people == 400);
        }
    }
}

static void seeds_make_different_maps(void)
{
    unsigned first, second;

    seed = 1;
    make_land();
    first = homes[0] ^ homes[1] << 4;
    seed = 2;
    make_land();
    second = homes[0] ^ homes[1] << 4;
    OK(first != second);
    seed = 1;
    make_land();
    EQ(homes[0] ^ homes[1] << 4, first);
}

/* A plain without anybody, all around. */
static void flat(void)
{
    memset(ground, PLAIN, SPOTS);
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    memset(armies, 0, sizeof(armies));
}

#define AT(x, y) ((y) * WIDE + (x))

static void land_is_seen_two_sectors_far(void)
{
    flat();
    ground[AT(20, 10)] = PLAIN | 1 << 3;
    look_around();
    EQ(known(AT(20, 10)), PLAIN | 1 << 3);
    EQ(known(AT(22, 12)), PLAIN);
    EQ(known(AT(18, 8)), PLAIN);
    EQ(known(AT(23, 10)), UNSEEN);
    EQ(known(AT(20, 13)), UNSEEN);
    EQ(known(AT(17, 10)), UNSEEN);
    EQ(known(AT(20, 7)), UNSEEN);
}

static void the_edge_does_not_wrap(void)
{
    flat();
    ground[AT(63, 10)] = PLAIN | 1 << 3;
    ground[AT(0, 39)] = PLAIN | 1 << 3;
    look_around();
    EQ(known(AT(61, 9)), PLAIN);
    EQ(known(AT(0, 11)), UNSEEN);
    EQ(known(AT(1, 10)), UNSEEN);
    EQ(known(AT(2, 37)), PLAIN);
    EQ(known(AT(63, 38)), UNSEEN);
}

static void armies_see_and_memory_stays(void)
{
    flat();
    armies[0].spot = AT(30, 20);
    armies[0].men = 50;
    look_from(AT(30, 20));
    EQ(known(AT(32, 22)), PLAIN);
    EQ(known(AT(33, 20)), UNSEEN);
    /* The land changes hands, but nobody is there any more to see it. */
    armies[0].spot = AT(50, 20);
    ground[AT(30, 20)] = PLAIN | 2 << 3;
    look_around();
    EQ(known(AT(30, 20)), PLAIN);
    EQ(known(AT(50, 20)), PLAIN);
    /* Somebody comes back. */
    look_from(AT(29, 20));
    EQ(known(AT(30, 20)), PLAIN | 2 << 3);
}

static void armies_are_seen_only_from_near(void)
{
    flat();
    ground[AT(10, 10)] = PLAIN | 1 << 3;
    armies[0].spot = AT(40, 30);
    armies[0].men = 50;
    OK(in_sight(AT(12, 12)));
    OK(!in_sight(AT(13, 10)));
    OK(in_sight(AT(42, 28)));
    OK(!in_sight(AT(43, 30)));
    armies[0].men = 0;
    OK(!in_sight(AT(40, 30)));
}

/* As the rule says it, on boards by chance, edges and corners too. */
static void sight_is_two_sectors_far(void)
{
    static unsigned spot, at, wrong, yes;
    unsigned char n, i, want;

    flat();
    wrong = yes = 0;
    for (n = 0; n < 150; ++n) {
        memset(ground, PLAIN | 2 << 3, SPOTS);
        for (i = 0; i < 8; ++i) {
            do {
                at = roll() & 4095;
            } while (at >= SPOTS);
            armies[i * 5 & 31].spot = at;       /* some are of the other realm */
            armies[i * 5 & 31].men = i & 3 ? 256 : 0;
        }
        spot = armies[roll() & 7].spot + (roll() & 3) * WIDE + (roll() & 3);
        spot = n < 4 ? n * (WIDE - 1) : spot >= SPOTS ? SPOTS - 1 - (spot & 3) : spot;
        want = 0;
        for (i = 0; i < ARMIES; ++i) {
            if (armies[i].men && apart(armies[i].spot, spot) <= 2) {
                want = 1;
            }
        }
        if (n & 1) {
            at = spot + (roll() & 3) * WIDE + (roll() & 3);
            at = at < SPOTS ? at : spot;
            ground[at] = TOWN | PLAIN | 1 << 3;
            if (apart(at, spot) <= 2) {
                want = 1;
            }
        }
        yes += want;
        wrong += in_sight(spot) != want;
    }
    EQ(wrong, 0);
    OK(yes > 30 && yes < 120);
}

int main(void)
{
    RUN(chance_follows_the_seed);
    RUN(a_sector_comes_back);
    RUN(a_row_comes_back);
    RUN(the_edges_have_no_neighbors);
    RUN(distance_is_the_larger_one);
    RUN(armies_are_found);
    RUN(land_is_seen_two_sectors_far);
    RUN(the_edge_does_not_wrap);
    RUN(armies_see_and_memory_stays);
    RUN(armies_are_seen_only_from_near);
    RUN(sight_is_two_sectors_far);
    RUN(seeds_make_different_maps);
    RUN(every_map_can_be_played);
    return test_end();
}
