/* rails_test.c: the rules of ../bin/rails.c about money and distance. */

#define main game
#include "../bin/rails.c"
#undef main
#pragma paged
#define TEST_BRIEF               /* the game leaves half a KB for texts */
#include "../lib/test/test.h"

/* Two railroads as at the start of a game, and the first has its turn. */
static void start(void)
{
    count = 2;
    draw_map();
    set_up(0);
    me = roads;
    bit = 1;
}

static void distance_goes_over_moved_rows(void)
{
    EQ(apart(post[0], post[0]), 0);
    EQ(apart(5 * COLS + 5, 5 * COLS + 9), 4);
    EQ(apart(5 * COLS + 5, 7 * COLS + 6), 2);
    EQ(apart(post[3], post[18]), apart(post[18], post[3]));
}

static void a_delivery_is_kept_or_shared(void)
{
    start();
    roads[1].holds[0] = 2;
    settle(40, 0);
    EQ(roads[0].cash, START + 40);
    EQ(roads[0].price, 5);
    settle(40, 1);
    EQ(roads[0].cash, START + 40 + 20);
    EQ(roads[1].cash, START + 8);
    EQ(roads[0].price, 6);
}

static void one_share_a_turn(void)
{
    start();
    EQ(unsold(1), 5);
    OK(buy(1));
    EQ(me->cash, START - prices[6]);
    OK(!buy(1));
    me->traded = 0;
    me->cash = prices[6] - 1;
    OK(!buy(1));
    EQ(me->holds[1], 1);
}

static void selling_makes_shares_cheaper(void)
{
    start();
    OK(!sell(1));
    OK(sell(0));
    EQ(me->cash, START + prices[6]);
    EQ(roads[0].price, 5);
}

static void prices_have_ends(void)
{
    start();
    roads[1].price = 0;
    gain(&roads[1], 0);
    EQ(roads[1].price, 0);
    roads[1].price = PRICES - 1;
    gain(&roads[1], 1);
    EQ(roads[1].price, PRICES - 1);
}

static void a_new_kind_makes_engines_old(void)
{
    start();
    OK(order());
    OK(!old(&roads[1]));
    me->cash = 100;
    OK(order());
    OK(old(&roads[1]));
    OK(!old(me));
}

static int all(void)
{
    RUN(distance_goes_over_moved_rows);
    RUN(a_delivery_is_kept_or_shared);
    RUN(one_share_a_turn);
    RUN(selling_makes_shares_cheaper);
    RUN(prices_have_ends);
    RUN(a_new_kind_makes_engines_old);
    return test_end();
}
#pragma resident

int main(void)
{
    return all();
}
