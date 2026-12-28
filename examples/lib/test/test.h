/* test.h: a small framework for tests in C that run in the machine (ADR 0183).
 *
 * A test is a function without arguments, and a file of them is a program:
 *
 *     #include "../lib/test/test.h"
 *
 *     static void adds(void)
 *     {
 *         EQ(2 + 2, 4);
 *     }
 *
 *     int main(void)
 *     {
 *         RUN(adds);
 *         return test_end();
 *     }
 *
 * `tdd` runs the files whose names end in _test.c. What they print is TAP: a line
 * for each test, and before that of one that fails a line for each check that
 * was wrong. A check that fails does not end its test. */

#include <stdio.h>
#include <string.h>

/* A program that fills the memory defines TEST_BRIEF first. Then a check that is
 * wrong has its line, but not its text. */
#ifdef TEST_BRIEF
#define TEST_TEXT(code) NULL
#else
#define TEST_TEXT(code) #code
#endif

/* The checks: two numbers of 16 bits, two strings, and anything that is not 0.
 * The value that the program gives comes first, then the one that is right. */
#define EQ(got, want)    test_eq(__LINE__, TEST_TEXT(got), (got), (want))
#define STREQ(got, want) test_streq(__LINE__, TEST_TEXT(got), (got), (want))
#define OK(true)         test_ok(__LINE__, TEST_TEXT(true), (true) != 0)
#define RUN(test)        test_run(__FILE__, #test, test)

static char* test_file;
static int test_count;
static int test_failed;         /* tests, */
static int test_wrong;          /* and checks of this one */

static void test_at(int line, char* what)
{
    ++test_wrong;
    printf("# %s:%d: %s: ", test_file, line, what ? what : "check");
}

static void test_eq(int line, char* what, int got, int want)
{
    if (got != want) {
        test_at(line, what);
        printf("%d, not %d\n", got, want);
    }
}

static void test_streq(int line, char* what, char* got, char* want)
{
    if (strcmp(got, want) != 0) {
        test_at(line, what);
        printf("\"%s\", not \"%s\"\n", got, want);
    }
}

static void test_ok(int line, char* what, int is)
{
    if (!is) {
        test_at(line, what);
        puts("is not so");
    }
}

static void test_run(char* file, char* name, void (*test)(void))
{
    test_file = file;
    test_wrong = 0;
    test();
    ++test_count;
    if (test_wrong) {
        ++test_failed;
        printf("not ");
    }
    printf("ok %d - %s\n", test_count, name);
}

/* The last line says how many tests there were, so `tdd` sees when a program
 * stops early. The result is that of main. */
static int test_end(void)
{
    printf("1..%d\n", test_count);
    return test_failed != 0;
}
