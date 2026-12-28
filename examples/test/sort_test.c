/* sort_test.c: the order of lines in ../bin/sort.c. */

#define main sort_main
#include "../bin/sort.c"
#undef main
#include "../lib/test/test.h"

/* Sort the lines of a text, and join them with a / behind each. */
static char* sorted(char* text, char* flags)
{
    static char out[80];
    unsigned i;

    by_number = strchr(flags, 'n') != NULL;
    backward = strchr(flags, 'r') != NULL;
    once = strchr(flags, 'u') != NULL;
    begin();
    memcpy(text_end, text, strlen(text));
    text_end += strlen(text);
    split();
    order();
    out[0] = 0;
    for (i = 0; i < lines; ++i) {
        if (shown(i)) {
            strcat(out, line[i]);
            strcat(out, "/");
        }
    }
    return out;
}

static void puts_lines_in_order(void)
{
    STREQ(sorted("pear\napple\nfig\n", ""), "apple/fig/pear/");
    STREQ(sorted("b\na", ""), "a/b/");
    STREQ(sorted("b\n\na\n", ""), "/a/b/");
    STREQ(sorted("", ""), "");
    STREQ(sorted("one\n", ""), "one/");
    STREQ(sorted("e\nd\nc\nb\na\n", ""), "a/b/c/d/e/");
    STREQ(sorted("ab\na\nabc\nB\n", ""), "B/a/ab/abc/");
}

static void takes_bytes_over_127_as_large(void)
{
    STREQ(sorted("\xC3\xA4\nz\n", ""), "z/\xC3\xA4/");
}

static void turns_the_order(void)
{
    STREQ(sorted("b\nc\na\n", "r"), "c/b/a/");
}

static void compares_numbers(void)
{
    STREQ(sorted("10\n9\n100\n", ""), "10/100/9/");
    STREQ(sorted("10\n9\n100\n", "n"), "9/10/100/");
    STREQ(sorted("  7 b\n 12 a\n7 a\n", "n"), "  7 b/7 a/ 12 a/");
    STREQ(sorted("2\n-3\n-10\n0\nx\n", "n"), "-10/-3/0/x/2/");
    STREQ(sorted("70000\n9\n123456789012\n70001\n", "n"), "9/70000/70001/123456789012/");
    STREQ(sorted("007\n6\n08\n", "nr"), "08/007/6/");
}

static void drops_lines_that_are_the_same(void)
{
    STREQ(sorted("b\na\nb\na\nb\n", "u"), "a/b/");
    STREQ(sorted("1 x\n01 y\n2\n", "nu"), "1 x/2/");
    STREQ(sorted("a\nb\na\n", "ur"), "b/a/");
}

int main(void)
{
    RUN(puts_lines_in_order);
    RUN(takes_bytes_over_127_as_large);
    RUN(turns_the_order);
    RUN(compares_numbers);
    RUN(drops_lines_that_are_the_same);
    return test_end();
}
