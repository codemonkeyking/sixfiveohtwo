/* realms_rules_test.c: the rules of realms, ../lib/realms/rules.h: orders, battles,
 * and what a season brings. The numbers have names there, and most tests use those. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/realms/land.h"
#include "../lib/realms/rules.h"
#define TEST_BRIEF
#include "../lib/test/test.h"

#pragma paged           /* or the tests do not fit */

#define AT(x, y) ((y) * WIDE + (x))
#define MINE1   (1 << 3)        /* the owner of a sector: the person, */
#define THEIRS  (2 << 3)        /* and the second realm */
#define HERE    AT(20, 10)

static struct sector s;

static void place(unsigned spot, unsigned char c, unsigned people, unsigned char soil, unsigned char ore)
{
    ground[spot] = c;
    s.people = people;
    s.soil = soil;
    s.ore = ore;
    put_sector(spot, &s);
}

static unsigned people_at(unsigned spot)
{
    get_sector(spot, &s);
    return s.people;
}

static void army(unsigned char i, unsigned spot, unsigned men)
{
    armies[i].spot = spot;
    armies[i].men = men;
    armies[i].moves = MOVES;
    armies[i].came = 0;
}

/* Plains of nobody without people, and each realm with a town in a corner. */
static void flat(void)
{
    unsigned char i;

    memset(ground, PLAIN, SPOTS);
    mm_fill(STORE, 0, 0x5000u, 0);
    memset(armies, 0, sizeof(armies));
    memset(realms, 0, sizeof(realms));
    noted = 0;
    seed = 4711;
    for (i = 0; i < REALMS; ++i) {
        homes[i] = AT(5 + 10 * i, 35);
        realms[i].kind = i;
        realms[i].alive = 1;
        realms[i].gold = 1000;
        realms[i].food = 1000;
        place(homes[i], PLAIN | TOWN | (i + 1) << 3, 400, 0, 0);
    }
    season = 1;
    take_stock();
}

static void yields_are_products(void)
{
    unsigned char by;

    for (by = 0; by < 16; ++by) {
        EQ(yield(500, by), 500 * by >> 4);
        EQ(yield(2047, by), 2047 * by >> 4);
        EQ(yield(1, by), 0);
    }
}

/* ---- orders ---- */

static void a_use_costs_gold(void)
{
    flat();
    place(HERE, PLAIN | MINE1, 100, 8, 0);
    take_stock();
    EQ(order_use(0, HERE, FARM), 0);
    EQ(ground[HERE], PLAIN | MINE1 | FARM);
    EQ((int)realms[0].gold, 1000 - FARMCOST);
    EQ((int)realms[0].made_food, 50);
    EQ(order_use(0, HERE, FARM), E_SAME);
    EQ(order_use(0, HERE, TOWN), 0);
    EQ((int)realms[0].gold, 1000 - FARMCOST - TOWNCOST);
    EQ(realms[0].towns, 2);
    EQ((int)realms[0].made_food, 0);
    EQ(order_use(0, HERE, FARM), E_TOWN);
    EQ(town_cost(0), 2 * TOWNCOST);             /* each one more */
    place(HERE + 1, PLAIN | MINE1, 100, 8, 0);
    realms[0].gold = 2 * TOWNCOST - 1;
    EQ(order_use(0, HERE + 1, TOWN), E_GOLD);
}

static void a_use_needs_its_terrain(void)
{
    static const unsigned char can[6][3] = { /* farm, mine, town */
        { 0, 0, 0 }, { 0, 0, 0 }, { 1, 0, 1 }, { 1, 0, 1 }, { 1, 1, 1 }, { 0, 1, 0 }
    };
    unsigned char t, u;

    for (t = WATER; t < TERRAINS; ++t) {
        for (u = 0; u < 3; ++u) {
            flat();
            place(HERE, t | MINE1, 100, 8, 8);
            take_stock();
            EQ(order_use(0, HERE, (u + 1) << 6), can[t][u] ? 0 : E_TERRAIN);
            EQ(USE(ground[HERE]), can[t][u] ? (u + 1) << 6 : WILD);
            OK(can[t][u] || realms[0].gold == 1000);
        }
    }
}

static void a_use_is_refused(void)
{
    flat();
    place(HERE, PLAIN | THEIRS, 100, 8, 0);
    EQ(order_use(0, HERE, FARM), E_NOTMINE);
    EQ(order_use(0, HERE + 1, FARM), E_NOTMINE);
    ground[HERE] = PLAIN | MINE1;
    realms[0].gold = TOWNCOST - 1;
    EQ(order_use(0, HERE, TOWN), E_GOLD);
    EQ(ground[HERE], PLAIN | MINE1);
    EQ((int)realms[0].gold, TOWNCOST - 1);
    realms[0].gold = TOWNCOST;
    EQ(order_use(0, HERE, TOWN), 0);
    EQ((int)realms[0].gold, 0);
}

static void soldiers_come_from_a_town(void)
{
    flat();
    EQ(order_raise(0, homes[0], 100), 0);
    EQ(people_at(homes[0]), 300);
    EQ((int)realms[0].people, 300);
    EQ((int)realms[0].gold, 1000 - 100 * MANCOST);
    EQ(armies[0].men, 100);
    EQ(armies[0].spot, homes[0]);
    EQ(armies[0].moves, 0);
    armies[0].moves = MOVES;
    EQ(order_raise(0, homes[0], 50), 0);        /* they join */
    EQ(armies[0].men, 150);
    EQ(armies[0].moves, 0);
    EQ(armies[1].men, 0);
    EQ(order_raise(3, homes[3], 100), 0);       /* orcs cost less */
    EQ((int)realms[3].gold, 1000 - 100 * MANCOST / 2);
}

static void soldiers_are_refused(void)
{
    unsigned char i;

    flat();
    EQ(order_raise(0, homes[1], 10), E_NOTMINE);
    place(HERE, PLAIN | MINE1 | FARM, 100, 8, 0);
    EQ(order_raise(0, HERE, 10), E_NOTOWN);
    EQ(order_raise(0, homes[0], 400), E_PEOPLE);
    EQ(order_raise(0, homes[0], 0), E_PEOPLE);
    realms[0].gold = 10 * MANCOST - 1;
    EQ(order_raise(0, homes[0], 10), E_GOLD);
    realms[0].gold = 1000;
    for (i = 0; i < ARMIES; ++i) {
        army(i, HERE + 1 + i, 10);
    }
    EQ(order_raise(0, homes[0], 10), E_ARMIES);
    EQ(people_at(homes[0]), 400);
    EQ((int)realms[0].gold, 1000);
    army(3, homes[0], 9995);
    EQ(order_raise(0, homes[0], 10), E_MANY);
    EQ(order_raise(0, homes[0], 4), 0);
    EQ(armies[3].men, 9999);
}

static void a_step_takes_moves(void)
{
    flat();
    army(0, HERE, 100);
    ground[HERE + 1] = FOREST;
    ground[HERE + 2] = HILLS;
    ground[HERE + 3] = PEAKS;
    EQ(order_move(0, EAST, 100), 0);
    EQ(armies[0].spot, HERE + 1);
    EQ(armies[0].moves, MOVES - 2);
    EQ(order_move(0, EAST, 100), 0);
    EQ(armies[0].moves, MOVES - 4);
    EQ(order_move(0, EAST, 100), E_MOVES);
    EQ(armies[0].spot, HERE + 2);
    EQ(armies[0].moves, MOVES - 4);
    EQ(order_move(0, NORTH, 100), 0);
    EQ(order_move(0, NORTH, 100), 0);
    EQ(armies[0].moves, 0);
    EQ(order_move(0, NORTH, 100), E_MOVES);
    army(16, HERE, 100);                        /* elves are at home there */
    EQ(order_move(16, EAST, 100), 0);
    EQ(armies[16].moves, MOVES - 1);
}

static void water_and_edges_stop(void)
{
    flat();
    army(0, HERE, 100);
    ground[HERE - WIDE] = WATER;
    EQ(order_move(0, NORTH, 100), E_WATER);
    EQ(armies[0].spot, HERE);
    EQ(armies[0].moves, MOVES);
    army(0, AT(63, 0), 100);
    EQ(order_move(0, EAST, 100), E_WATER);
    EQ(order_move(0, NORTH, 100), E_WATER);
}

static void an_enemy_holds_an_army(void)
{
    flat();
    army(0, HERE, 100);
    army(16, HERE + 1, 100);
    EQ(order_move(0, EAST, 100), 0);
    EQ(armies[0].moves, 0);
    EQ(order_move(16, EAST, 100), E_FIGHT);
    EQ(armies[16].spot, HERE + 1);
}

static void armies_join(void)
{
    flat();
    army(0, HERE, 100);
    army(5, HERE + 1, 50);
    armies[5].moves = 3;
    EQ(order_move(0, EAST, 100), 0);
    EQ(armies[0].men, 0);
    EQ(armies[5].men, 150);
    EQ(armies[5].moves, 3);
    army(0, HERE, 100);
    armies[0].moves = 2;
    EQ(order_move(0, EAST, 100), 0);
    EQ(armies[5].moves, 1);
    army(0, HERE, 9800);
    EQ(order_move(0, EAST, 9800), E_MANY);
    EQ(armies[0].men, 9800);
    EQ(armies[5].men, 250);
}

static void armies_split(void)
{
    unsigned char i;

    flat();
    army(0, HERE, 200);
    EQ(order_move(0, EAST, 50), 0);
    EQ(armies[0].men, 150);
    EQ(armies[0].spot, HERE);
    EQ(armies[0].moves, MOVES);
    EQ(moved, 1);
    EQ(armies[1].men, 50);
    EQ(armies[1].spot, HERE + 1);
    EQ(armies[1].moves, MOVES - 1);
    EQ(order_move(0, EAST, 50), 0);             /* after them */
    EQ(armies[1].men, 100);
    EQ(armies[2].men, 0);
    EQ(order_move(0, EAST, 0), E_MEN);
    EQ(order_move(0, EAST, 101), E_MEN);
    for (i = 2; i < ARMIES; ++i) {
        army(i, AT(i, 1), 10);
    }
    EQ(order_move(0, SOUTH, 50), E_ARMIES);
    EQ(armies[0].men, 100);
    EQ(order_move(0, EAST, 50), 0);
}

/* ---- battles ---- */

/* How often the first of two wins, of 100. They meet where the second is. */
static unsigned char wins(unsigned char attacker, unsigned men, unsigned char defender, unsigned against)
{
    unsigned char i, n = 0;

    memset(armies, 0, sizeof(armies));
    for (i = 0; i < 100; ++i) {
        army(attacker, HERE, men);
        armies[attacker].came = 1;
        army(defender, HERE, against);
        noted = 0;
        fight_all();
        if (armies[attacker].men && armies[attacker].spot == HERE) {
            ++n;
            OK(armies[defender].men == 0);
            OK(armies[attacker].men < men);
        } else {
            OK(armies[attacker].men == 0);
            OK(armies[defender].men && armies[defender].men < against);
        }
    }
    return n;
}

static void ten_beat_one(void)
{
    unsigned char i;

    flat();
    EQ(wins(0, 1000, 16, 100), 100);
    EQ(wins(0, 100, 16, 1000), 0);
    for (i = 0; i < 100; ++i) {
        army(0, HERE, 1000);
        armies[0].came = 1;
        army(16, HERE, 100);
        fight_all();
        OK(armies[0].men > 900);
    }
}

static void ground_helps_the_defender(void)
{
    unsigned char plain, hills;

    flat();
    plain = wins(0, 500, 16, 500);
    OK(plain > 30 && plain < 70);
    ground[HERE] = HILLS;
    hills = wins(0, 500, 16, 500);
    OK(hills > 0 && hills < 40);
    ground[HERE] = PLAIN | TOWN;
    OK(wins(0, 500, 16, 500) < 40);
}

static void peoples_fight_differently(void)
{
    unsigned char n;

    flat();
    n = wins(0, 500, 16, 500);
    OK(wins(48, 500, 16, 500) > n);             /* orcs attack */
    ground[HERE] = HILLS;
    n = wins(0, 500, 16, 500);
    OK(wins(0, 500, 32, 500) < n);              /* dwarves in the hills */
}

static void three_in_a_sector(void)
{
    unsigned char i, left = 0;

    flat();
    army(0, HERE, 500);
    army(16, HERE, 500);
    armies[16].came = 1;
    army(32, HERE, 500);
    armies[32].came = 2;
    fight_all();
    for (i = 0; i < 48; ++i) {
        if (armies[i].men) {
            ++left;
        }
    }
    EQ(left, 1);
}

static void the_owner_defends(void)
{
    unsigned char i, n = 0;

    /* The owner came back after the enemy, and still has the hills. */
    flat();
    ground[HERE] = HILLS | MINE1;
    for (i = 0; i < 100; ++i) {
        army(0, HERE, 500);
        armies[0].came = 9;
        army(16, HERE, 500);
        fight_all();
        if (armies[0].men) {
            ++n;
        }
    }
    OK(n > 60);
}

static void who_loses_goes_home(void)
{
    flat();
    ground[HERE + WIDE] = PLAIN | THEIRS;
    army(0, HERE, 600);
    armies[0].came = 1;
    army(16, HERE, 300);
    fight_all();
    EQ(armies[16].spot, HERE + WIDE);
    OK(armies[16].men > 0 && armies[16].men < 300);
    EQ(noted, 1);
    EQ(notes[0].kind, N_WON);
    EQ(notes[0].who, 1);
    EQ(notes[0].spot, HERE);
    EQ(notes[0].lost, 600 - armies[0].men);
    EQ(notes[0].killed, 300 - armies[16].men);
    /* Not where another enemy stands. */
    army(0, HERE, 600);
    army(16, HERE, 300);
    army(1, HERE + WIDE, 10);
    fight_all();
    EQ(armies[16].men, 0);
}

/* ---- a season ---- */

static void twenty_take_land(void)
{
    flat();
    place(HERE, PLAIN, 30, 5, 0);
    army(0, HERE, 19);
    take_land();
    EQ(OWNER(ground[HERE]), 0);
    armies[0].men = 20;
    take_land();
    EQ(OWNER(ground[HERE]), 1);
    EQ(realms[0].sectors, 2);
    EQ(people_at(HERE), 30);
    EQ(gained, 1);
}

static void a_town_takes_more(void)
{
    flat();
    place(homes[1], PLAIN | TOWN | THEIRS, 500, 0, 0);
    take_stock();
    army(0, homes[1], 49);
    take_land();
    EQ(OWNER(ground[homes[1]]), 2);
    armies[0].men = 50;
    take_land();
    EQ(ground[homes[1]], PLAIN | TOWN | MINE1);
    EQ(people_at(homes[1]), 375);
    EQ(realms[0].towns, 2);
    EQ(realms[1].towns, 0);
    army(16, HERE, 100);
    ground[HERE] = PLAIN | THEIRS;
    fall();
    EQ(realms[1].alive, 0);
    EQ(armies[16].men, 0);
    EQ(ground[HERE], PLAIN);
    EQ(notes[noted - 1].kind, N_GONE);
    EQ(notes[noted - 1].who, 1);
}

static void the_forecast_is_right(void)
{
    unsigned char i;
    long food, gold;

    for (i = 0; i < REALMS; ++i) {
        flat();
        place(HERE, PLAIN | FARM | (i + 1) << 3, 480, 7, 0);
        place(HERE + 1, HILLS | MINE | (i + 1) << 3, 150, 1, 5);
        army(i << 4, HERE, 100);
        take_stock();
        forecast(i);
        food = realms[i].food + food_change;
        gold = realms[i].gold + gold_change;
        settle();
        OK(realms[i].food == food);
        OK(realms[i].gold == gold);
        forecast(i);
        /* A farm gives people * soil / 16, a mine people * ore / 16, a town
         * people / 8; people eat an eighth, soldiers eat and earn a quarter. */
        EQ((int)food_change, (i == ELVES ? 262 : 210) - 128 - 25);
        EQ((int)gold_change, (i == DWARVES ? 108 : 96) - 25);
    }
}

static void people_grow_to_a_limit(void)
{
    flat();
    place(HERE, PLAIN | MINE1 | FARM, 160, 7, 0);
    place(HERE + 5, PLAIN | THEIRS | FARM, 160, 7, 0);
    place(HERE + 9, PLAIN, 160, 7, 0);
    take_stock();
    grow();
    EQ(people_at(HERE + 5), 171);
    OK(people_at(HERE) > 171);                  /* humans */
    EQ(people_at(HERE + 9), 160);               /* nobody's */
    EQ((int)realms[1].people, 171 + 400 + 26);
    place(HERE, PLAIN | MINE1 | FARM, 500, 7, 0);
    grow();
    EQ(people_at(HERE), 500);
    place(HERE, FOREST | MINE1, 199, 7, 0);
    grow();
    EQ(people_at(HERE), 200);
}

static void people_go_to_neighbors(void)
{
    unsigned char way;
    unsigned there;

    for (way = 0; way < 4; ++way) {
        flat();
        there = beside(HERE, way);
        place(HERE, PLAIN | THEIRS | FARM, 500, 7, 0);
        place(there, PLAIN | THEIRS, 0, 7, 0);
        grow();
        EQ(people_at(HERE), 500);
        OK(people_at(there) >= 32);
        EQ((int)realms[1].people, people_at(there) + 500 + 426);
    }
    /* Not to others, nor to nobody. */
    flat();
    place(HERE, PLAIN | THEIRS | FARM, 500, 7, 0);
    place(HERE + 1, PLAIN | MINE1, 0, 7, 0);
    grow();
    EQ(people_at(HERE + 1), 1);
    EQ(people_at(HERE - 1), 0);
}

static void hunger_takes_a_quarter(void)
{
    unsigned char i, n = 0;

    flat();
    for (i = 0; i < 60; ++i) {
        place(AT(i, 3), PLAIN | MINE1, 400, 0, 0);
    }
    army(0, AT(0, 3), 100);
    realms[0].food = 0;
    take_stock();
    settle();
    EQ((int)realms[0].food, 0);
    EQ(armies[0].men, 75);
    grow();
    EQ(people_at(homes[0]), 300);
    EQ(people_at(AT(0, 3)), 300);
    EQ(OWNER(ground[homes[0]]), 1);
    EQ(OWNER(ground[AT(0, 3)]), 1);             /* an army is there */
    for (i = 0; i < 60; ++i) {
        if (OWNER(ground[AT(i, 3)]) == 0) {
            ++n;
        }
    }
    OK(n > 0 && n < 30);
    EQ(revolts, n);
    EQ(realms[0].sectors, 61 - n);
}

static void a_little_hunger(void)
{
    flat();
    army(0, HERE, 1000);
    realms[0].food = 290;                       /* of 300 */
    settle();
    EQ((int)realms[0].food, 0);
    OK(armies[0].men > 940 && armies[0].men < 1000);
    /* Exactly enough. */
    flat();
    army(0, HERE, 1000);
    realms[0].food = 300;
    settle();
    EQ((int)realms[0].food, 0);
    EQ(armies[0].men, 1000);
}

static void debt_takes_half_at_most(void)
{
    flat();
    army(0, HERE, 1000);
    army(1, HERE + 3, 40);
    realms[0].gold = 80;                        /* and 50 from the town are half */
    settle();
    EQ((int)realms[0].gold, 0);
    EQ(armies[0].men, 500);
    EQ(armies[1].men, 20);
    realms[0].gold = 0;
    realms[0].food = 9000;
    armies[0].men = 9999;
    settle();
    OK(armies[0].men >= 4999 && armies[0].men <= 5000);
}

static void the_home_does_not_revolt(void)
{
    unsigned char i;

    flat();
    for (i = 0; i < 40; ++i) {
        realms[0].food = 0;
        settle();
        grow();
    }
    EQ(OWNER(ground[homes[0]]), 1);
}

static void a_season_ends(void)
{
    flat();
    army(0, HERE, 100);
    armies[0].moves = 0;
    armies[0].came = 4;
    end_season();
    EQ(season, 2);
    EQ(armies[0].moves, MOVES);
    EQ(armies[0].came, 0);
    EQ(OWNER(ground[HERE]), 1);
    EQ(known(HERE + 2), PLAIN);
}

static void games_end(void)
{
    flat();
    EQ(over(), 0);
    realms[1].alive = 0;
    realms[2].alive = 0;
    EQ(over(), 0);
    realms[3].alive = 0;
    EQ(over(), O_ALONE);
    realms[1].alive = 1;
    season = SEASONS;
    EQ(over(), 0);
    ++season;
    EQ(over(), O_TIME);
    realms[0].alive = 0;
    EQ(over(), O_GONE);
}

static void points_count(void)
{
    unsigned before;

    flat();
    before = points(0);
    realms[0].gold += 1000;
    EQ(points(0), before + 10);
    place(HERE, PLAIN | MINE1, 0, 0, 0);
    take_stock();
    EQ(points(0), before + 11);
    realms[0].alive = 0;
    EQ(points(0), 0);
}

static void a_game_starts(void)
{
    unsigned char i, kinds = 0;

    seed = 99;
    new_game(DWARVES);
    EQ(realms[0].kind, DWARVES);
    EQ(season, 1);
    for (i = 0; i < REALMS; ++i) {
        kinds |= 1 << realms[i].kind;
        EQ(realms[i].towns, 1);
        EQ(realms[i].sectors, 5);
        EQ(armies[i << 4].spot, homes[i]);
        EQ(armies[i << 4].moves, MOVES);
        forecast(i);
        OK(food_change > 0);
        OK(gold_change > 0);
    }
    EQ(kinds, 15);
    EQ(known(homes[0]), ground[homes[0]]);
    EQ(known(homes[1]), UNSEEN);
}

static int all(void)
{
    RUN(yields_are_products);
    RUN(a_use_costs_gold);
    RUN(a_use_needs_its_terrain);
    RUN(a_use_is_refused);
    RUN(soldiers_come_from_a_town);
    RUN(soldiers_are_refused);
    RUN(a_step_takes_moves);
    RUN(water_and_edges_stop);
    RUN(an_enemy_holds_an_army);
    RUN(armies_join);
    RUN(armies_split);
    RUN(ten_beat_one);
    RUN(ground_helps_the_defender);
    RUN(peoples_fight_differently);
    RUN(three_in_a_sector);
    RUN(the_owner_defends);
    RUN(who_loses_goes_home);
    RUN(twenty_take_land);
    RUN(a_town_takes_more);
    RUN(the_forecast_is_right);
    RUN(people_grow_to_a_limit);
    RUN(people_go_to_neighbors);
    RUN(hunger_takes_a_quarter);
    RUN(a_little_hunger);
    RUN(debt_takes_half_at_most);
    RUN(the_home_does_not_revolt);
    RUN(a_season_ends);
    RUN(games_end);
    RUN(points_count);
    RUN(a_game_starts);
    return test_end();
}

#pragma resident

int main(void)
{
    return all();
}
