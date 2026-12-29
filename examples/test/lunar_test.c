/* lunar_test.c: which year the card of ../bin/lunar.c is for. */

#define main card
#include "../bin/lunar.c"
#undef main
#include "../lib/test/test.h"

static void the_next_one_is_shown(void)
{
    EQ(card_year(2026, 12, 24), 2027);
    EQ(card_year(2027, 1, 1), 2027);
    EQ(card_year(2027, 2, 5), 2027);
    EQ(card_year(2042, 1, 21), 2042);
}

static void the_festival_has_fifteen_days(void)
{
    EQ(card_year(2027, 2, 6), 2027);
    EQ(card_year(2027, 2, 20), 2027);
    EQ(card_year(2027, 2, 21), 2028);
    EQ(card_year(2042, 2, 5), 2042);
    EQ(card_year(2042, 2, 6), 2043);
}

static void it_may_end_in_march(void)
{
    EQ(card_year(2026, 3, 3), 2026);
    EQ(card_year(2026, 3, 4), 2027);
    EQ(card_year(2026, 4, 1), 2027);
    EQ(card_year(2056, 2, 29), 2056);
    EQ(card_year(2056, 3, 1), 2057);
}

static void the_table_has_an_end(void)
{
    EQ(card_year(2025, 12, 24), 2026);
    EQ(card_year(2060, 2, 16), 2060);
    EQ(card_year(2060, 2, 17), 2061);
    EQ(known(2025), 0);
    EQ(known(2026), 1);
    EQ(known(2060), 1);
    EQ(known(2061), 0);
}

static void a_year_has_four_digits(void)
{
    EQ(to_year("2030"), 2030);
    EQ(to_year("goat"), 0);
    EQ(to_year("203x"), 0);
    EQ(to_year("67566"), 0);        /* 2030 in 16 bits */
    EQ(to_year(""), 0);
}

static void the_greeting_has_the_days(void)
{
    greet(2027);
    STREQ(first_line, "2027 Year of the Goat");
    STREQ(second_line, "Lunar New Year: Feb 6 - 20");
    greet(2028);
    STREQ(first_line, "2028 Year of the Monkey");
    STREQ(second_line, "Lunar New Year: Jan 26 - Feb 9");
    greet(2053);
    STREQ(first_line, "2053 Year of the Rooster");
    STREQ(second_line, "Lunar New Year: Feb 19 - Mar 5");
}

static void a_leap_day_counts(void)
{
    greet(2048);
    STREQ(second_line, "Lunar New Year: Feb 14 - 28");
    greet(2056);
    STREQ(second_line, "Lunar New Year: Feb 15 - 29");
    greet(2037);
    STREQ(second_line, "Lunar New Year: Feb 15 - Mar 1");
}

int main(void)
{
    RUN(the_next_one_is_shown);
    RUN(the_festival_has_fifteen_days);
    RUN(it_may_end_in_march);
    RUN(the_table_has_an_end);
    RUN(a_year_has_four_digits);
    RUN(the_greeting_has_the_days);
    RUN(a_leap_day_counts);
    return test_end();
}
