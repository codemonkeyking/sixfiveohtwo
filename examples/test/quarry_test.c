/* quarry_test.c: the rules of ../bin/quarry.c. */

#define main game
#include "../bin/quarry.c"
#undef main
#include "../lib/test/test.h"

#define LONG    1               /* the kinds the tests ask for */
#define SQUARE  2

/* An empty pit, and a stone at column x of row y, both from 0. */
static void put(unsigned char what, unsigned char turned, int x, int y)
{
    clear_pit();
    kind = what;
    turn = turned;
    spot = SPOT(y) + x;
}

/* Fill row y but for one column, or all of it when that is WIDE. */
static void fill(unsigned char y, unsigned char but)
{
    unsigned char x;
    for (x = 0; x < WIDE; ++x) {
        pit[SPOT(y) + x] = x == but ? EMPTY : 3;
    }
}

static unsigned char count_row(unsigned char y)
{
    unsigned char x, n = 0;
    for (x = 0; x < WIDE; ++x) {
        n += pit[SPOT(y) + x] != EMPTY;
    }
    return n;
}

/* Blocks that touch have offsets 1 or 16 apart. Four joined ones touch three or
 * four times. */
static unsigned char touches(const unsigned char* s)
{
    unsigned char i, k, n = 0;
    for (i = 0; i < 4; ++i) {
        for (k = 0; k < i; ++k) {
            n += s[i] - s[k] == 1 || s[i] - s[k] == 16;
        }
    }
    return n;
}

static void stones_are_four_joined_blocks(void)
{
    unsigned char k, t, n;
    for (k = 1; k <= KINDS; ++k) {
        for (t = 0; t < 4; ++t) {
            n = touches(shape(k, t));
            EQ(n, k == SQUARE ? 4 : 3);
            OK(shape(k, t)[0] < 16);
        }
    }
}

/* Each turn is the one before, turned clockwise: (x, y) goes to (-y, x). */
static void turns_are_clockwise(void)
{
    unsigned char k, t, i, j, high, found;
    const unsigned char *a, *b;
    int left, x, y, bx;

    for (k = 1; k <= KINDS; ++k) {
        for (t = 0; t < 4; ++t) {
            a = shape(k, t);
            b = shape(k, (t + 1) & 3);
            high = 0;
            left = bx = 9;
            for (i = 0; i < 4; ++i) {
                if (a[i] >> 4 > high) high = a[i] >> 4;
                if ((a[i] & 15) < left) left = a[i] & 15;
                if ((b[i] & 15) < bx) bx = b[i] & 15;
            }
            found = 0;
            for (i = 0; i < 4; ++i) {
                x = bx + high - (a[i] >> 4);
                y = (a[i] & 15) - left;
                for (j = 0; j < 4; ++j) {
                    found += b[j] == (y << 4) + x;
                }
            }
            EQ(found, 4);
        }
    }
}

static void kinds_differ(void)
{
    unsigned char k, i;
    for (k = 1; k <= KINDS; ++k) {
        for (i = 1; i < k; ++i) {
            OK(marks[k] != marks[i]);
            OK(memcmp(shape(k, 0), shape(i, 0), 4) != 0);
        }
    }
}

static void walls_floor_and_stones_stop(void)
{
    put(SQUARE, 0, -1, 0);      /* its blocks are in columns 1 and 2 */
    OK(fits(turn, spot));
    OK(!fits(turn, spot - 1));
    OK(fits(turn, SPOT(0) + 9));
    OK(!fits(turn, SPOT(0) + 10));
    OK(fits(turn, SPOT(18)));
    OK(!fits(turn, SPOT(19)));
    pit[SPOT(7) + 5] = 3;
    OK(!fits(turn, SPOT(6) + 4));
    OK(fits(turn, SPOT(5) + 4));
}

static void a_stone_moves_if_there_is_room(void)
{
    put(SQUARE, 0, 0, 5);
    OK(move(-1));
    EQ(spot, SPOT(5) - 1);
    OK(!move(-1));
    EQ(spot, SPOT(5) - 1);
    OK(move(ROW));
    EQ(spot, SPOT(6) - 1);
}

static void four_turns_are_none(void)
{
    unsigned char k, i;
    for (k = 1; k <= KINDS; ++k) {
        put(k, 0, 4, 8);
        for (i = 0; i < 4; ++i) {
            OK(turn_stone());
        }
        EQ(turn, 0);
        EQ(spot, SPOT(8) + 4);
    }
}

/* The long stone upright has its blocks in column 2 of its four. */
static void a_turn_moves_off_a_wall(void)
{
    put(LONG, 1, 9, 5);
    OK(turn_stone());
    EQ(spot, SPOT(5) + 8);
    put(LONG, 1, -2, 5);
    OK(turn_stone());
    EQ(spot, SPOT(5));
}

static void a_turn_takes_the_left_first(void)
{
    put(LONG, 1, 4, 5);
    pit[SPOT(5) + 4] = 3;       /* one to the right, as two are free there */
    OK(turn_stone());
    EQ(spot, SPOT(5) + 5);
    put(LONG, 1, 4, 5);
    pit[SPOT(5) + 7] = 3;
    OK(turn_stone());
    EQ(spot, SPOT(5) + 3);
}

static void no_turn_in_a_gap(void)
{
    unsigned char y;
    put(LONG, 1, 3, 15);
    for (y = 14; y < DEEP; ++y) {
        fill(y, 5);
    }
    OK(fits(turn, spot));
    OK(!turn_stone());
    EQ(turn, 1);
    EQ(spot, SPOT(15) + 3);
}

static void a_landed_stone_stays(void)
{
    put(SQUARE, 0, 4, 18);
    land();
    EQ(pit[SPOT(19) + 5], SQUARE);
    EQ(pit[SPOT(18) + 6], SQUARE);
    EQ(count_row(19), 2);
    EQ(count_row(17), 0);
}

static void no_row_goes(void)
{
    clear_pit();
    fill(19, 0);
    EQ(clear_rows(), 0);
    EQ(count_row(19), 11);
}

static void two_rows_go_around_one(void)
{
    clear_pit();
    pit[SPOT(16) + 7] = 4;
    fill(17, WIDE);
    fill(18, 3);
    fill(19, WIDE);
    OK(full(17));
    OK(!full(18));
    EQ(clear_rows(), 2);
    EQ(count_row(19), 11);
    EQ(pit[SPOT(19) + 3], EMPTY);
    EQ(pit[SPOT(18) + 7], 4);
    EQ(count_row(18), 1);
    EQ(count_row(17), 0);
}

static void four_rows_and_the_top_one_go(void)
{
    unsigned char y;
    clear_pit();
    for (y = 16; y < DEEP; ++y) {
        fill(y, WIDE);
    }
    EQ(clear_rows(), 4);
    for (y = 0; y < DEEP; ++y) {
        EQ(count_row(y), 0);
    }
    fill(0, WIDE);
    fill(1, 2);
    EQ(clear_rows(), 1);
    EQ(count_row(0), 0);
    EQ(count_row(1), 11);
    OK(!fits(0, SPOT(DEEP)));   /* the floor is still there */
}

static void rows_give_points(void)
{
    static const unsigned char want[5] = {0, 10, 30, 60, 100};
    unsigned char n;
    level = 1;
    for (n = 0; n < 5; ++n) {
        EQ(points(n), want[n]);
    }
    level = 2;
    EQ(points(3), 120);
    level = 10;
    EQ(points(4), 1000);
}

static void the_score_stops(void)
{
    score = 65500u;
    add(100);
    EQ(score, 65535u);
    score = 65500u;
    add(35);
    EQ(score, 65535u);
    score = 7;
    add(1);
    EQ(score, 8);
}

static void levels_get_faster(void)
{
    level = 1;
    rows = 9;
    EQ(interval(), 30);
    OK(count_rows(2));
    EQ(rows, 11);
    EQ(level, 2);
    EQ(interval(), 27);
    OK(!count_rows(1));
    rows = 89;
    OK(count_rows(1));
    EQ(level, 10);
    EQ(interval(), 3);
    OK(!count_rows(10));
    EQ(level, 10);
}

/* A list with these scores. */
static void list(unsigned char n)
{
    unsigned char i;
    memset(bests, 0, sizeof(bests));
    count = n;
    for (i = 0; i < n; ++i) {
        bests[i].score = 800 - i * 100;
        bests[i].name[0] = 'a' + i;
    }
}

static void scores_find_their_place(void)
{
    level = 3;
    list(0);
    EQ(place_score(0), BESTS);
    EQ(place_score(1), 0);
    list(3);
    EQ(place_score(900), 0);
    EQ(place_score(700), 2);    /* behind the one that was first */
    EQ(place_score(5), 3);
    list(8);
    EQ(place_score(100), BESTS);
    EQ(place_score(101), 7);
    EQ(place_score(65535u), 0);
}

static void a_score_moves_others_down(void)
{
    level = 3;
    list(8);
    enter_score(1, 750, "ada");
    EQ(count, 8);
    STREQ(bests[1].name, "ada");
    EQ(bests[1].score, 750);
    EQ(bests[1].level, 3);
    EQ(bests[0].score, 800);
    EQ(bests[2].score, 700);
    EQ(bests[7].score, 200);
    list(0);
    enter_score(0, 10, "eightchr");
    EQ(count, 1);
    STREQ(bests[0].name, "eightchr");
}

int main(void)
{
    RUN(stones_are_four_joined_blocks);
    RUN(turns_are_clockwise);
    RUN(kinds_differ);
    RUN(walls_floor_and_stones_stop);
    RUN(a_stone_moves_if_there_is_room);
    RUN(four_turns_are_none);
    RUN(a_turn_moves_off_a_wall);
    RUN(a_turn_takes_the_left_first);
    RUN(no_turn_in_a_gap);
    RUN(a_landed_stone_stays);
    RUN(no_row_goes);
    RUN(two_rows_go_around_one);
    RUN(four_rows_and_the_top_one_go);
    RUN(rows_give_points);
    RUN(the_score_stops);
    RUN(levels_get_faster);
    RUN(scores_find_their_place);
    RUN(a_score_moves_others_down);
    return test_end();
}
