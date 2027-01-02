/* ages_land_test.c: the map of ages, ../lib/ages/land.h: its sectors, how it is
 * made by chance, and what a person sees of it. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/ages/land.h"
#define TEST_BRIEF
#include "../lib/test/test.h"

#define AT(x, y) ((y) * WIDE + (x))

static void chance_follows_the_seed(void)
{
    unsigned a;
    unsigned char i;

    seed = 77;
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

static void the_edges_have_no_neighbors(void)
{
    static const unsigned around[8] = {
        AT(10, 9), AT(11, 9), AT(11, 10), AT(11, 11), AT(10, 11), AT(9, 11), AT(9, 10), AT(9, 9)
    };
    unsigned char i;

    for (i = 0; i < 8; ++i) {
        EQ(beside(AT(10, 10), i), around[i]);
    }
    EQ(beside(0, NORTH), NOWHERE);
    EQ(beside(0, WEST), NOWHERE);
    EQ(beside(0, NORTH + 1), NOWHERE);
    EQ(beside(0, SOUTH + 1), NOWHERE);
    EQ(beside(0, SOUTH), WIDE);
    EQ(beside(0, EAST + 1), WIDE + 1);
    EQ(beside(SPOTS - 1, SOUTH), NOWHERE);
    EQ(beside(SPOTS - 1, EAST), NOWHERE);
    EQ(beside(SPOTS - 1, EAST + 1), NOWHERE);
    EQ(beside(SPOTS - 1, WEST + 1), SPOTS - 2 - WIDE);
}

static void distance_is_the_larger_one(void)
{
    EQ(apart(AT(10, 3), AT(8, 9)), 6);
    EQ(apart(AT(8, 9), AT(10, 3)), 6);
    EQ(apart(0, SPOTS - 1), 63);
}

static void units_and_cities_are_found(void)
{
    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    units[40].spot = 1000;
    units[40].kind = 2;
    units[50].spot = 1000;
    units[50].kind = 1;
    units[7].spot = 1000;
    EQ(find_unit(1000, 0, 64), 40);
    EQ(find_unit(1000, 41, 64), 50);
    EQ(find_unit(1000, 0, 40), NONE);
    EQ(find_unit(1000 + 256, 0, 64), NONE);
    units[ALL_UNITS - 1].spot = 999;
    units[ALL_UNITS - 1].kind = 1;
    EQ(find_unit(999, 0, ALL_UNITS), ALL_UNITS - 1);
    cities[47].spot = 1000;
    EQ(find_city(1000), NONE);
    cities[47].owner = RIVAL + 1;
    EQ(find_city(1000), 47);
    EQ(find_city(999), NONE);
}

/* Over 20 seeds, what holds for every map. */
static void every_map_can_be_played(void)
{
    static unsigned found[8];
    unsigned char i, k, n;
    unsigned at, rich;
    register unsigned spot;

    for (i = 1; i <= 20; ++i) {
        seed = i * 1000;
        make_land();
        memset(found, 0, sizeof(found));
        rich = 0;
        for (spot = 0; spot < SPOTS; ++spot) {
            ++found[TERRAIN(ground[spot])];
            if (ground[spot] & RICH) {
                ++rich;
            }
            if (ground[spot] & ~(7 | RICH)) {
                OK(0);
            }
        }
        for (k = WATER; k <= PEAKS; ++k) {
            OK(found[k] >= 15);
        }
        EQ(found[UNSEEN], 0);
        OK(rich >= 40 && rich < 300);
        for (k = 0; k < WIDE; ++k) {
            EQ(TERRAIN(ground[k]), WATER);
            EQ(TERRAIN(ground[SPOTS - 1 - k]), WATER);
        }
        for (k = 0; k < DEEP; ++k) {
            EQ(TERRAIN(ground[AT(0, k)]), WATER);
            EQ(TERRAIN(ground[AT(63, k)]), WATER);
        }
        for (k = 0; k < PEOPLES; ++k) {
            at = homes[k];
            for (n = 0; n < k; ++n) {
                OK(apart(at, homes[n]) >= 16);
            }
            EQ(TERRAIN(ground[at]), GRASS);
            n = 0;
            for (rich = 0; rich < 8; ++rich) {
                n += TERRAIN(ground[beside(at, rich)]) == GRASS;
            }
            OK(n >= 3);         /* with three food each they feed four */
        }
        OK(fill(homes[0]) >= MAINLAND);
        for (k = 1; k < PEOPLES; ++k) {
            OK(reached(homes[k]));
        }
    }
}

static void seeds_make_different_maps(void)
{
    static unsigned sums[2];
    unsigned char i;
    register unsigned spot, sum;

    for (i = 0; i < 2; ++i) {
        seed = 5 + i;
        make_land();
        sum = 0;
        for (spot = 0; spot < SPOTS; ++spot) {
            sum = (sum << 1) + (sum >> 15) + ground[spot];
        }
        sums[i] = sum;
    }
    OK(sums[0] != sums[1]);
}

static void meadow(void)
{
    memset(ground, GRASS, SPOTS);
    memset(units, 0, sizeof(units));
    memset(cities, 0, sizeof(cities));
    mm_fill(STORE, KNOWN, SPOTS, UNSEEN);
    far_sight = 0;
}

static void two_sectors_are_seen(void)
{
    meadow();
    ground[AT(12, 10)] = HILLS | RICH;
    look_from(AT(10, 10));
    EQ(known(AT(12, 10)), HILLS | RICH);
    EQ(known(AT(8, 8)), GRASS);
    EQ(known(AT(12, 12)), GRASS);
    EQ(known(AT(13, 10)), UNSEEN);
    EQ(known(AT(7, 10)), UNSEEN);
    EQ(known(AT(10, 13)), UNSEEN);
    far_sight = 1;
    look_from(AT(10, 10));
    EQ(known(AT(13, 13)), GRASS);
    EQ(known(AT(14, 10)), UNSEEN);
}

static void sight_ends_at_the_edges(void)
{
    meadow();
    look_from(AT(1, 0));
    look_from(AT(62, 39));
    EQ(known(AT(0, 0)), GRASS);
    EQ(known(AT(3, 2)), GRASS);
    EQ(known(AT(63, 0)), UNSEEN);
    EQ(known(AT(63, 1)), UNSEEN);
    EQ(known(AT(63, 39)), GRASS);
    EQ(known(AT(0, 39)), UNSEEN);
    EQ(known(AT(60, 37)), GRASS);
}

static void what_was_seen_stays(void)
{
    meadow();
    cities[3].spot = AT(11, 10);
    cities[3].owner = 2 + 1;
    cities[3].size = 5;
    ground[AT(11, 10)] |= CITY;
    look_from(AT(10, 10));
    OK(known(AT(11, 10)) & CITY);
    EQ(known_city(AT(11, 10)), 5 | 2 << 5);
    cities[3].size = 9;
    cities[3].owner = PERSON + 1;
    EQ(known_city(AT(11, 10)), 5 | 2 << 5);
    look_from(AT(10, 10));
    EQ(known_city(AT(11, 10)), 9);
}

static void only_the_near_is_in_sight(void)
{
    meadow();
    EQ(in_sight(AT(10, 10)), 0);
    units[31].spot = AT(12, 8);
    units[31].kind = 1;
    EQ(in_sight(AT(10, 10)), 1);
    EQ(in_sight(AT(9, 10)), 0);
    far_sight = 1;
    EQ(in_sight(AT(9, 10)), 1);
    far_sight = 0;
    units[31].kind = 0;
    units[32].spot = AT(10, 10);        /* one of the rival */
    units[32].kind = 1;
    EQ(in_sight(AT(10, 10)), 0);
    cities[31].spot = AT(10, 12);
    cities[31].owner = RIVAL + 1;
    EQ(in_sight(AT(10, 10)), 0);
    cities[31].owner = PERSON + 1;
    EQ(in_sight(AT(10, 10)), 1);
    EQ(in_sight(AT(10, 9)), 0);
    EQ(in_sight(AT(63, 11)), 0);
}

static void others_come_in_sight(void)
{
    meadow();
    units[3].spot = AT(11, 10);
    units[3].kind = 1;
    EQ(foe_in_sight(AT(10, 10)), 0);    /* one of the person */
    units[ALL_UNITS - 1].spot = AT(12, 12);
    units[ALL_UNITS - 1].kind = 1;
    EQ(foe_in_sight(AT(10, 10)), 1);
    EQ(foe_in_sight(AT(9, 10)), 0);
    far_sight = 1;
    EQ(foe_in_sight(AT(9, 10)), 1);
    far_sight = 0;
    units[32].spot = AT(30, 30);
    units[32].kind = 1;
    EQ(foe_in_sight(AT(28, 30)), 1);
}

static void near_cities_are_found_in_turn(void)
{
    meadow();
    cities[0].spot = AT(10, 10);
    cities[0].owner = PERSON + 1;
    cities[9].spot = AT(12, 13);
    cities[9].owner = RIVAL + 1;
    cities[47].spot = AT(8, 9);
    cities[47].owner = 3 + 1;
    cities[30].spot = AT(10, 10);       /* nobody's */
    EQ(near_city(AT(10, 11), 2, 0), 0);
    EQ(near_city(AT(10, 11), 2, 1), 9);
    EQ(near_city(AT(10, 11), 2, 10), 47);
    EQ(near_city(AT(10, 11), 2, 48), NONE);
    EQ(near_city(AT(10, 10), 2, 1), 47);
    EQ(near_city(AT(10, 10), 3, 1), 9);
    EQ(near_city(AT(63, 10), 3, 0), NONE);
    EQ(near_city(AT(0, 0), 3, 0), NONE);
}

static void a_row_is_seen_at_once(void)
{
    static unsigned char line[WIDE];
    unsigned char y, x, wrong = 0, seen = 0;

    meadow();
    units[0].spot = AT(0, 10);
    units[0].kind = 1;
    units[9].spot = AT(62, 11);
    units[9].kind = 1;
    units[40].spot = AT(20, 11);        /* one of the rival */
    units[40].kind = 1;
    cities[31].spot = AT(30, 13);
    cities[31].owner = PERSON + 1;
    cities[2].spot = AT(40, 12);
    cities[2].owner = RIVAL + 1;
    for (far_sight = 0; far_sight < 2; ++far_sight) {
        for (y = 7; y < 17; ++y) {
            sight_row(y, line);
            for (x = 0; x < WIDE; ++x) {
                wrong += line[x] != in_sight(AT(x, y));
                seen += line[x];
            }
        }
    }
    far_sight = 0;
    EQ(wrong, 0);
    EQ(seen, 5 * (3 + 4 + 5) + 7 * (4 + 5 + 7));
}

static void all_look_around(void)
{
    meadow();
    units[0].spot = AT(5, 5);
    units[0].kind = 1;
    units[33].spot = AT(30, 30);
    units[33].kind = 1;
    cities[4].spot = AT(20, 20);
    cities[4].owner = PERSON + 1;
    look_around();
    EQ(known(AT(7, 7)), GRASS);
    EQ(known(AT(22, 18)), GRASS);
    EQ(known(AT(30, 30)), UNSEEN);
}

static void good_land_is_worth_more(void)
{
    meadow();
    memset(ground + AT(0, 20), DESERT, SPOTS / 2);
    ground[AT(30, 10)] = WATER;
    ground[AT(31, 10)] = PEAKS;
    judge_land();
    OK(worth(AT(10, 10)) > worth(AT(10, 30)));
    OK(worth(AT(10, 30)) > 0);
    EQ(worth(AT(30, 10)), 0);
    EQ(worth(AT(31, 10)), 0);
    EQ(worth(AT(0, 10)), 0);            /* the edge */
    ground[AT(12, 12)] |= RICH;
    judge_land();
    OK(worth(AT(10, 10)) > worth(AT(9, 9)));
}

static void a_city_takes_the_places_near_it(void)
{
    unsigned char was;

    meadow();
    judge_land();
    was = worth(AT(10, 10));
    claim_land(AT(10, 10));
    EQ(worth(AT(10, 10)), 0);
    EQ(worth(AT(12, 12)), 0);
    EQ(worth(AT(8, 9)), 0);
    OK(worth(AT(13, 10)) > 0);
    OK(worth(AT(13, 10)) < was);
    EQ(worth(AT(15, 10)), was);
}

int main(void)
{
    RUN(chance_follows_the_seed);
    RUN(the_edges_have_no_neighbors);
    RUN(distance_is_the_larger_one);
    RUN(units_and_cities_are_found);
    RUN(every_map_can_be_played);
    RUN(seeds_make_different_maps);
    RUN(two_sectors_are_seen);
    RUN(sight_ends_at_the_edges);
    RUN(what_was_seen_stays);
    RUN(only_the_near_is_in_sight);
    RUN(others_come_in_sight);
    RUN(near_cities_are_found_in_turn);
    RUN(a_row_is_seen_at_once);
    RUN(all_look_around);
    RUN(good_land_is_worth_more);
    RUN(a_city_takes_the_places_near_it);
    return test_end();
}
