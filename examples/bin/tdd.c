/* tdd.c: run tests and sum up (ADR 0183).
 *
 * Runs from the OS shell as `tdd file...`, or as `tdd` for the files *_test.c and
 * *_test.asm of this directory and of test/ in it. Each file is a program that
 * prints TAP, with /lib/test/test.h or /lib/test/test.asm. Of a file that passes
 * one line is shown, and of another also what was wrong. The exit status is 1 if
 * a test failed.
 *
 * A program cannot run another one and wait for it, so tdd writes a script that
 * runs each file and then `tdd -n file status`, and at last `tdd -e`, and queues
 * that. A line of a script that fails does not stop it, and one whose program has
 * to be built first waits for that. The sums are in a file meanwhile. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <six.h>

#define STATE  ".tdd"           /* the sums */
#define SCRIPT ".tdd.sh"
#define OUTPUT ".tdd.out"       /* what the test printed */
#define WIDTH  80

static char line[WIDTH + 1];
static int files;
static int tests;
static int failed;

static void die(char* what)
{
    printf("tdd: %s\n", what);
    exit(2);
}

static void keep(void)
{
    FILE* f = fopen(STATE, "w");

    if (f == NULL) {
        die("cannot write here");
    }
    fprintf(f, "%d\n%d\n%d\n", files, tests, failed);
    if (fclose(f)) {
        die("cannot write here");
    }
}

/* Read a number from a line of its own. */
static int number(FILE* f)
{
    return fgets(line, WIDTH, f) == NULL ? 0 : atoi(line);
}

static void recall(void)
{
    FILE* f = fopen(STATE, "r");

    if (f == NULL) {
        die("nothing runs");
    }
    files = number(f);
    tests = number(f);
    failed = number(f);
    fclose(f);
}

static char* plural(int n)
{
    return n == 1 ? "" : "s";
}

/* Read a line of any length, of which the first characters are kept. Returns 0 at
 * the end. */
static int next_line(FILE* f)
{
    int c, n = 0;

    while ((c = fgetc(f)) >= 0 && c != '\n') {
        if (n < WIDTH) {
            line[n] = c;
            ++n;
        }
    }
    line[n] = 0;
    return c >= 0 || n > 0;
}

static int begins(char* with)
{
    return strncmp(line, with, strlen(with)) == 0;
}

/* Count what a file printed, and show what was wrong. */
static void count(char* name, int status)
{
    FILE* f;
    int good = 0, bad = 0, plan = -1;

    f = fopen(OUTPUT, "r");
    if (f != NULL) {
        while (next_line(f)) {
            good += begins("ok ");
            bad += begins("not ok ");
            if (begins("1..")) {
                plan = atoi(line + 3);
            }
        }
        fclose(f);
    }
    ++files;
    tests += good + bad;
    failed += bad;
    printf("%s: ", name);
    if (plan == good + bad && plan > 0 && status == (bad > 0)) {
        printf("%d test%s", plan, plural(plan));
        if (bad) {
            printf(", %d failed", bad);
        }
        puts("");
    } else {
        ++failed;               /* the file counts as one */
        if (plan < 0 && good + bad == 0 && status) {
            puts("does not build or run");
        } else {
            puts("ended early");
        }
        bad = 1;
    }
    if (bad) {
        f = fopen(OUTPUT, "r");
        while (f != NULL && next_line(f)) {
            if (!begins("ok ") && !begins("1..")) {
                printf("  %s\n", line);
            }
        }
        if (f != NULL) {
            fclose(f);
        }
    }
    remove(OUTPUT);
}

/* Say how all went. Returns the exit status. */
static int sum(void)
{
    remove(STATE);              /* the shell still reads the script */
    printf("%d file%s, %d test%s, %d failed\n", files, plural(files), tests, plural(tests), failed);
    return failed != 0;
}

int main(int argc, char* argv[])
{
    FILE* f = NULL;
    int i;

    if (argc == 1) {
        return six_queue(" tdd *_test.c *_test.asm test/*_test.c test/*_test.asm") != 0;
    }
    if (strcmp(argv[1], "-n") == 0 && argc == 4) {
        recall();
        count(argv[2], atoi(argv[3]));
        keep();
        return 0;
    }
    if (strcmp(argv[1], "-e") == 0) {
        recall();
        return sum();
    }
    for (i = 1; i < argc; ++i) {
        if (strchr(argv[i], '*') != NULL) {
            continue;           /* a pattern that nothing matches */
        }
        if (f == NULL) {
            keep();             /* zeros */
            f = fopen(SCRIPT, "w");
            if (f == NULL) {
                die("cannot write here");
            }
        }
        /* A name without a directory would be looked for in /bin. */
        fprintf(f, strchr(argv[i], '/') ? "'%s'" : "'./%s'", argv[i]);
        fprintf(f, " > " OUTPUT "\ntdd -n '%s' $?\n", argv[i]);
    }
    if (f == NULL) {
        die("no tests here");
    }
    fputs("tdd -e\n", f);
    if (fclose(f) || six_queue(" sh " SCRIPT) != 0) {
        die("cannot run the script");
    }
    return 0;
}
