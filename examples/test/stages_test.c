/* stages_test.c: names and words of the lines that cc and run queue. */

#include "../lib/test/test.h"
#include <stdlib.h>
#include <six.h>
#include "../src/cc/stages.c"

static char* word(char* s)
{
    used = 0;
    addword(s);
    return line;
}

static void quotes_what_the_shell_reads(void)
{
    STREQ(word("bin/a.c"), "bin/a.c");
    STREQ(word("my notes"), "'my notes'");
    STREQ(word("a*"), "'a*'");
    STREQ(word("it's"), "'it'\"'\"'s'");
}

static void stops_at_the_end_of_a_line(void)
{
    unsigned char i;

    used = 0;
    for (i = 0; i < 9; ++i) {
        add("0123456789");
    }
    EQ(used, QLEN);
    EQ(strlen(line), QLEN);
}

static void knows_its_sources(void)
{
    EQ(suffix("a.c"), 2);
    EQ(suffix("a.asm"), 4);
    EQ(suffix(".c"), 0);
    EQ(suffix("a.h"), 0);
}

static void hides_what_is_between(void)
{
    char buf[40];

    hide(buf, "bin/life.c", 8, ".asm");
    STREQ(buf, "bin/.life.asm");
    hide(buf, "life.c", 4, ".i");
    STREQ(buf, ".life.i");
}

static void compares_times(void)
{
    static const unsigned char old[4] = { 255, 1, 0, 0 };
    static const unsigned char young[4] = { 0, 2, 0, 0 };

    OK(newer(young, old));
    OK(!newer(old, young));
    OK(!newer(old, old));
}

int main(void)
{
    RUN(quotes_what_the_shell_reads);
    RUN(stops_at_the_end_of_a_line);
    RUN(knows_its_sources);
    RUN(hides_what_is_between);
    RUN(compares_times);
    return test_end();
}
