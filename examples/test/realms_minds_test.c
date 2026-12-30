/* realms_minds_test.c: how the machine leads a realm, ../lib/realms/minds.h. The
 * second realm thinks here, that of the elves. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "../lib/realms/land.h"
#include "../lib/realms/rules.h"
#include "../lib/realms/minds.h"
#define TEST_BRIEF
#include "../lib/test/test.h"

#pragma paged           /* or the tests do not fit */

#define AT(x, y) ((y) * WIDE + (x))
#define OURS    (2 << 3)        /* the owner of a sector: the realm that thinks, */
#define FOES    (3 << 3)        /* and another */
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

#define MINE2   16              /* its first army */
#define FOE     32

static void the_nearest_foe_is_found(void)
{
    flat();
    army(FOE, HERE + 5, 10);
    army(FOE + 1, HERE - 3 * WIDE, 10);
    army(FOE + 2, HERE + 4 * WIDE + 4, 10);
    army(MINE2, HERE + 1, 10);
    find_foes(1);
    EQ(foe_count, 3);
    EQ(foe_near(HERE, 9), 1);
    EQ(foe_near(HERE, 3), 1);
    EQ(foe_near(HERE, 2), NONE);
    EQ(foe_near(HERE + 6, 1), 0);
    EQ(foe_near(HERE + 5, 0), 0);
    EQ(foe_near(0, 63), 1);
}

static void goals_are_taken(void)
{
    flat();
    army(63, HERE, 10);
    armies[63].goal = 700;
    army(48, HERE, 256);
    armies[48].goal = 800;
    armies[50].goal = 900;                      /* nobody is there */
    armies[47].men = 10;
    armies[47].goal = 1000;                     /* another realm */
    OK(taken(50, 700));
    OK(taken(50, 800));
    OK(!taken(63, 700));
    OK(!taken(48, 800));
    OK(!taken(49, 900));
    OK(!taken(49, 1000));
    OK(!taken(49, 701));
}

static void short_of_food_makes_farms(void)
{
    flat();
    place(HERE, PLAIN | OURS, 100, 8, 0);
    place(HERE + 1, PLAIN | OURS, 100, 3, 0);
    realms[1].food = 0;
    realms[1].gold = FARMCOST;
    take_stock();
    survey(1);
    think_use(1);
    EQ(USE(ground[HERE]), FARM);                /* the better soil */
    EQ(USE(ground[HERE + 1]), WILD);
    EQ((int)realms[1].gold, 0);
}

static void short_of_gold_makes_mines(void)
{
    flat();
    place(HERE, HILLS | OURS, 100, 1, 6);
    place(HERE + 1, HILLS | OURS, 100, 1, 3);
    place(HERE + 5, PLAIN | FARM | OURS, 500, 9, 0);
    realms[1].food = 9000;
    realms[1].gold = 2 * MINECOST;
    take_stock();
    survey(1);
    think_use(1);
    EQ(USE(ground[HERE]), MINE);
}

static void riches_make_a_town(void)
{
    unsigned char i;

    flat();
    for (i = 0; i < 14; ++i) {
        place(HERE + i, PLAIN | FARM | OURS, 400, 9, 0);
    }
    place(HERE + 14, PLAIN | OURS, 400, 5, 0);
    realms[1].food = 9000;
    realms[1].gold = 3000;
    take_stock();
    survey(1);
    think_use(1);
    EQ(USE(ground[HERE + 14]), TOWN);
}

static void a_poor_realm_orders_nothing(void)
{
    flat();
    place(HERE, PLAIN | OURS, 100, 8, 0);
    realms[1].food = 0;
    realms[1].gold = FARMCOST - 1;
    take_stock();
    survey(1);
    think_use(1);
    think_raise(1);
    EQ(ground[HERE], PLAIN | OURS);
    EQ((int)realms[1].gold, FARMCOST - 1);
}

static void soldiers_can_be_paid(void)
{
    unsigned char i;

    flat();
    for (i = 0; i < 10; ++i) {
        place(HERE + i, PLAIN | FARM | OURS, 400, 9, 0);
        place(HERE + WIDE + i, HILLS | MINE | OURS, 200, 0, 5);
    }
    place(homes[1], PLAIN | TOWN | OURS, 2000, 0, 0);
    realms[1].gold = 5000;
    take_stock();
    for (i = 0; i < 8; ++i) {
        survey(1);
        think_raise(1);
    }
    OK(armies[MINE2].men > 200);
    EQ(armies[MINE2].spot, homes[1]);
    forecast(1);
    OK(food_change >= 0);
    OK(gold_change >= 0);
}

static void a_party_takes_free_land(void)
{
    unsigned at;

    flat();
    ground[HERE] = PLAIN | OURS;
    army(MINE2, HERE, LEAST);
    think_move(1);
    at = armies[MINE2].spot;
    OK(at != HERE);
    EQ(OWNER(ground[at]), 0);
}

static void two_armies_have_two_goals(void)
{
    flat();
    ground[HERE] = PLAIN | OURS;
    ground[HERE + 1] = PLAIN | OURS;
    army(MINE2, HERE, LEAST);
    army(MINE2 + 1, HERE + 1, LEAST);
    think_move(1);
    OK(armies[MINE2].men == LEAST && armies[MINE2 + 1].men == LEAST);
    OK(armies[MINE2].spot != armies[MINE2 + 1].spot);
}

static void a_large_army_sends_parties(void)
{
    unsigned char i, n = 0;

    flat();
    army(MINE2, homes[1], 200);
    think_move(1);
    for (i = MINE2; i < MINE2 + ARMIES; ++i) {
        if (armies[i].men) {
            ++n;
        }
    }
    OK(n > 2);
    i = army_at(homes[1], 1);
    OK(i != NONE);
}

static void a_town_in_danger_is_helped(void)
{
    unsigned char before;
    unsigned town;

    flat();
    town = homes[1];
    army(MINE2, town - 3 * WIDE - 3, 300);
    army(FOE, town + 1, 100);
    before = apart(armies[MINE2].spot, town);
    think_move(1);
    OK(apart(armies[MINE2].spot, town) < before);
    OK(apart(armies[MINE2].spot, town) <= 1);
}

static void the_weaker_is_attacked(void)
{
    flat();
    army(MINE2, HERE, 500);
    army(FOE, HERE + 3, 100);
    think_move(1);
    OK(foe_at(HERE + 3, 2) != NONE);
}

static void the_stronger_is_avoided(void)
{
    unsigned char i;

    flat();
    army(MINE2, HERE, 50);
    army(FOE, HERE + 2, 900);
    think_move(1);
    for (i = MINE2; i < MINE2 + ARMIES; ++i) {
        OK(armies[i].men == 0 || armies[i].spot != HERE + 2);
    }
}

static void water_is_gone_around(void)
{
    unsigned char y, i;

    /* A lake between the army and the only town of the others. */
    flat();
    for (y = 6; y < 14; ++y) {
        ground[AT(24, y)] = WATER;
    }
    army(MINE2, HERE, 100);
    for (i = 0; i < 6 && armies[MINE2].spot != AT(28, 10); ++i) {
        armies[MINE2].moves = MOVES;
        go(MINE2, AT(28, 10), 100);
    }
    EQ(armies[MINE2].spot, AT(28, 10));
}

static void nobody_cheats(void)
{
    long gold;
    unsigned char i;
    unsigned men = 0;

    flat();
    gold = realms[1].gold;
    take_stock();
    survey(1);
    think_raise(1);
    for (i = MINE2; i < MINE2 + ARMIES; ++i) {
        men += armies[i].men;
    }
    OK(realms[1].gold == gold - (long)men * MANCOST);
    EQ((int)realms[1].people, 400 - men);
}

static int all(void)
{
    RUN(the_nearest_foe_is_found);
    RUN(goals_are_taken);
    RUN(short_of_food_makes_farms);
    RUN(short_of_gold_makes_mines);
    RUN(riches_make_a_town);
    RUN(a_poor_realm_orders_nothing);
    RUN(soldiers_can_be_paid);
    RUN(a_party_takes_free_land);
    RUN(two_armies_have_two_goals);
    RUN(a_large_army_sends_parties);
    RUN(a_town_in_danger_is_helped);
    RUN(the_weaker_is_attacked);
    RUN(the_stronger_is_avoided);
    RUN(water_is_gone_around);
    RUN(nobody_cheats);
    return test_end();
}

#pragma resident

int main(void)
{
    return all();
}
