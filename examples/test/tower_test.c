/* tower_test.c: the rules of tower and what they ask for, ../lib/tower/rules.h and
 * acts.h. The railroad here only writes down what is sent, and the clock is set by
 * the tests. */

#include <stdio.h>
#include <string.h>
#define TEST_BRIEF
#include "../lib/test/test.h"
#include "../lib/tower/acts.h"
#include "../lib/tower/rules.h"

static char told[400];
static unsigned char refuses;

static void tell(char* form, unsigned char what, unsigned number, unsigned char value)
{
    static char text[24];

    sprintf(text, form, what, number, value);
    if (strlen(told) < 370) {
        strcat(told, text);
    }
}

static unsigned char command(unsigned char kind, unsigned number, unsigned char value)
{
    if (refuses) {
        return 0;
    }
    tell("%c%u=%u ", kind, number, value);
    return 1;
}

static void show(char* s)
{
    strcat(told, s);
    strcat(told, " ");
}

static void report(unsigned char what, unsigned char kind, unsigned number, unsigned char value)
{
    if (what != SENT) {
        tell("(%c%u) ", what, number, value);
    }
}

static void moved(unsigned number, unsigned char closed)
{
    tell("%c%u:%u ", 'm', number, closed);
}

static void fresh(void)
{
    forget_rules();
    forget_waits();
    go_on();
    now = 1000;
    sends = 1;
    refuses = 0;
    told[0] = 0;
}

static void rule(char* s)
{
    if (parse(s)) {
        STREQ(parse(s), "");
    }
}

/* So many jiffies pass. */
static void pass(unsigned n)
{
    for (; n; --n) {
        ++now;
        look_at_waits();
    }
}

static void conditions_and_actions(void)
{
    fresh();
    rule("when turnout 12 thrown then turnout 2040 closed");
    rule("  WHEN Turnout 1 CLOSED\tthen SHOW \"Yard Full\"  ");
    rule("when power on then stop after 60");
    rule("when power off then show \"\" after 0.1\r\n");
    rule("");
    rule("  # a comment");
    EQ(rule_count, 4);
    EQ(rules[0].kind, TURNOUT);
    EQ(rules[0].number, 12);
    EQ(rules[0].value, 0);
    EQ(rules[0].act, TURNOUT);
    EQ(rules[0].to, 2040);
    EQ(rules[0].set, 1);
    EQ(rules[0].after, 0);
    EQ(rules[1].value, 1);
    STREQ(rules[1].text, "Yard Full");
    EQ(rules[2].kind, POWER);
    EQ(rules[2].act, STOP);
    EQ(rules[2].after, 600);
    EQ(rules[3].after, 1);
}

static void what_is_no_rule(void)
{
    fresh();
    STREQ(parse("if turnout 1 thrown"), "a rule begins with when");
    STREQ(parse("when sensor 1 on then stop"), "a condition is of a turnout or the power");
    STREQ(parse("when turnout 0 thrown then stop"), "a turnout has a number from 1 to 2040");
    STREQ(parse("when turnout 2041 thrown then stop"), "a turnout has a number from 1 to 2040");
    STREQ(parse("when turnout 1x thrown then stop"), "a turnout has a number from 1 to 2040");
    STREQ(parse("when turnout 1 open then stop"), "a turnout is thrown or closed");
    STREQ(parse("when power 1 then stop"), "the power is on or off");
    STREQ(parse("when power on stop"), "after the condition comes then");
    STREQ(parse("when power on then engine 3 stop"), "an action is turnout, stop or show");
    STREQ(parse("when power on then show Hello"), "a text is between \" and \"");
    STREQ(parse("when power on then show \"Hello"), "a text is between \" and \"");
    STREQ(parse("when power on then stop now"), "nothing can follow the action");
    STREQ(parse("when power on then stop after 0"), "a time is 0.1 to 60 seconds");
    STREQ(parse("when power on then stop after 60.1"), "a time is 0.1 to 60 seconds");
    STREQ(parse("when power on then stop after 0.25"), "a time is 0.1 to 60 seconds");
    EQ(rule_count, 0);
}

static void more_than_there_is_room_for(void)
{
    unsigned char i;

    fresh();
    for (i = 0; i < 64; ++i) {
        rule("when power on then stop");
    }
    STREQ(parse("when power on then stop"), "there are more than 64 rules");
    fresh();
    for (i = 0; i < 48; ++i) {
        rule("when power on then show \"1234567890123456789012345678901234567890\"");
    }
    STREQ(parse("when power on then show \"1234567890123456789012345678901234567890\""),
          "the texts are too long");
}

static void in_the_order_of_the_file(void)
{
    fresh();
    rule("when turnout 12 thrown then turnout 13 closed");
    rule("when turnout 12 thrown then show \"Branch\"");
    rule("when turnout 12 closed then stop");
    rule("when power on then stop");
    set_off(TURNOUT, 12, 0);
    STREQ(told, "T13=1 m13:1 Branch ");
    set_off(TURNOUT, 13, 1);
    STREQ(told, "T13=1 m13:1 Branch ");
}

static void the_output_goes_off(void)
{
    fresh();
    rule("when power on then turnout 13 thrown");
    set_off(POWER, 0, 1);
    pass(6);
    STREQ(told, "T13=0 m13:0 ");
    pass(1);
    STREQ(told, "T13=0 m13:0 O13=0 ");
    pass(100);
    STREQ(told, "T13=0 m13:0 O13=0 ");
}

static void later(void)
{
    fresh();
    rule("when power on then show \"second\" after 2");
    rule("when power on then show \"first\" after 0.1");
    set_off(POWER, 0, 1);
    pass(5);
    STREQ(told, "");
    pass(1);
    STREQ(told, "first ");
    pass(113);
    STREQ(told, "first ");
    pass(1);
    STREQ(told, "first second ");
    /* A pass that comes late does both, in order. */
    told[0] = 0;
    set_off(POWER, 0, 1);
    now += 500;
    look_at_waits();
    STREQ(told, "first second ");
}

static void too_much_waits(void)
{
    unsigned char i;

    fresh();
    for (i = 0; i < 17; ++i) {
        rule("when power on then stop after 1");
    }
    rule("when power on then turnout 13 closed");
    set_off(POWER, 0, 1);
    STREQ(told, "(D0) (D13) ");         /* no turnout without a place for its off */
    pass(60);
    EQ(strlen(told), 11 + 16 * 5);
    told[0] = 0;
    act(TURNOUT, 13, 1, NULL);          /* the places are free again */
    STREQ(told, "T13=1 m13:1 ");
}

static void nothing_is_sent(void)
{
    fresh();
    sends = 0;
    rule("when power on then turnout 13 closed");
    rule("when power on then stop after 1");
    rule("when power on then show \"Hello\"");
    set_off(POWER, 0, 1);
    pass(100);
    halt();
    STREQ(told, "(N13) Hello (N0) (N0) ");
}

static void a_refusal(void)
{
    fresh();
    refuses = 1;
    act(TURNOUT, 13, 1, NULL);
    STREQ(told, "(R13) ");              /* and it has not moved */
}

static void eight_times_in_ten_seconds(void)
{
    unsigned char i;

    fresh();
    rule_line = 5;
    rule("when power on then show \"x\"");
    for (i = 0; i < 9; ++i) {
        set_off(POWER, 0, 1);
        pass(80);
    }
    STREQ(told, "x x x x x x x (C5) x ");
    go_on();
    told[0] = 0;
    set_off(POWER, 0, 1);
    STREQ(told, "x ");
}

static void nine_times_in_twelve(void)
{
    unsigned char i;

    fresh();
    rule("when power on then show \"x\"");
    for (i = 0; i < 9; ++i) {
        set_off(POWER, 0, 1);
        pass(90);
    }
    STREQ(told, "x x x x x x x x x ");
}

static void everything_stops(void)
{
    fresh();
    rule("when power on then turnout 13 closed");
    rule("when power on then show \"never\" after 1");
    set_off(POWER, 0, 1);
    told[0] = 0;
    halt();
    STREQ(told, "S0=0 O13=1 ");         /* the trains first */
    set_off(POWER, 0, 1);
    pass(100);
    go_on();
    pass(100);
    STREQ(told, "S0=0 O13=1 ");
    set_off(POWER, 0, 1);
    STREQ(told, "S0=0 O13=1 T13=1 m13:1 ");
}

int main(void)
{
    RUN(conditions_and_actions);
    RUN(what_is_no_rule);
    RUN(more_than_there_is_room_for);
    RUN(in_the_order_of_the_file);
    RUN(the_output_goes_off);
    RUN(later);
    RUN(too_much_waits);
    RUN(nothing_is_sent);
    RUN(a_refusal);
    RUN(eight_times_in_ten_seconds);
    RUN(nine_times_in_twelve);
    RUN(everything_stops);
    return test_end();
}
