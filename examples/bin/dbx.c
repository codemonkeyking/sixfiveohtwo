/* dbx.c: a debugger for C, like that of Berkeley's Unix in 1983 (ADR 0191).
 *
 * Runs from the OS shell as `dbx prog.c` or `dbx prog.asm`. It reads commands and
 * shows what comes of them. The host builds the program, runs it and stops it,
 * because only it can see each instruction; while the program runs, dbx is not in
 * memory at all. `help` lists the commands. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../lib/dbx/host.asm"
unsigned char request(unsigned char number);
unsigned char typed(char* to);

#define IOBUF ((char*)0x0400)
#define MODE  (*(unsigned char*)0x00A3)
#define COUNT (*(unsigned*)0x00A4)
#define CURCOL (*(unsigned char*)0x0024)
#define PORT  (*(volatile unsigned char*)0x08A0) /* bit 6: input is a file */

/* The requests to the host, as in crates/monitor/src/dbx.rs. */
#define BUILD   40
#define STOP_AT 41
#define STOP_IN 42
#define STOPS   43
#define DELETE  44
#define RUN     45
#define GO_ON   46
#define CALL    47
#define PRINT   48
#define LINE_OF 49

/* What becomes of them. */
#define DONE    0
#define FAILED  1

/* How to go on. */
#define CONT 0
#define STEP 1
#define NEXT 2

#define MAXLINE 256
#define PAGE    10

static char line[MAXLINE];
static unsigned at;             /* the line that list shows next */

/* Show what the host says. Returns 1 if it has done what it was asked to. */
static int ask(int number)
{
    int errno = request((unsigned char)number);

    if (errno == FAILED) {
        printf("%s\n", IOBUF);
    }
    return errno == DONE;
}

static char* skip(char* s)
{
    while (*s == ' ') {
        ++s;
    }
    return s;
}

static int digit(char c)
{
    return c >= '0' && c <= '9';
}

/* If s starts with a word, return what follows it, else NULL. */
static char* word(char* s, char* what)
{
    unsigned n = strlen(what);

    if (strncmp(s, what, n) != 0 || (s[n] != 0 && s[n] != ' ')) {
        return NULL;
    }
    return skip(s + n);
}

/* Show a line of the source. Returns 0 if there is none. */
static int show(unsigned n)
{
    COUNT = n;
    if (request(LINE_OF) != DONE) {
        return 0;
    }
    printf("%5u  %s\n", n, IOBUF);
    return 1;
}

/* Run the program with a request, and say how that ended. */
static void go(int number, int how)
{
    MODE = (unsigned char)how;
    if (!ask(number)) {
        return;
    }
    if (CURCOL != 0) {
        putchar('\n');
    }
    printf("%s\n", IOBUF);
    if (MODE == 0 && COUNT != 0) {
        at = COUNT;
        show(at);
        at = at > PAGE / 2 ? at - PAGE / 2 : 1; /* list shows what is around it */
    }
}

/* stop at 12, stop at "file.c":12, stop in name */
static void stop(char* s)
{
    char* name;
    char* end;

    name = word(s, "in");
    if (name != NULL && *name != 0) {
        strcpy(IOBUF, name);
        if (ask(STOP_IN)) {
            printf("%s\n", IOBUF);
        }
        return;
    }
    name = "";
    s = word(s, "at");
    if (s != NULL && *s == '"') {
        name = s + 1;
        end = strchr(name, '"');
        if (end == NULL || end[1] != ':') {
            s = NULL;
        } else {
            *end = 0;
            s = end + 2;
        }
    }
    if (s == NULL || !digit(*s)) {
        puts("usage: stop at line, stop at \"file\":line, stop in function");
        return;
    }
    COUNT = atoi(s);
    strcpy(IOBUF, name);
    if (ask(STOP_AT)) {
        printf("%s\n", IOBUF);
    }
}

/* Show all that a request numbers from 0. */
static void all(int number)
{
    unsigned n = 0;

    for (;;) {
        COUNT = n;
        if (!ask(number)) {
            return;
        }
        printf("%s\n", IOBUF);
        ++n;
    }
}

/* list, list 12, list 3,9 */
static void list(char* s)
{
    unsigned last;

    if (*s != 0 && !digit(*s)) {
        puts("usage: list, list line, list first,last");
        return;
    }
    if (*s != 0) {
        at = atoi(s);
        last = at;
        s = strchr(s, ',');
        if (s != NULL) {
            last = atoi(skip(s + 1));
        }
    } else {
        last = at + PAGE - 1;
    }
    if (at == 0) {
        at = 1;
    }
    while (at <= last && show(at)) {
        ++at;
    }
}

static void help(void)
{
    puts("run [args]              start the program");
    puts("stop at [\"file\":]line   stop each time before a line");
    puts("stop in function        stop at its first line");
    puts("status, delete n        the stops, and take one away");
    puts("cont                    go on");
    puts("step, next              run a line; next also runs what it calls");
    puts("where                   who called whom");
    puts("print name              a value; also *p, &n, a[2], s.x, p->x");
    puts("list [first[,last]]     the source");
    puts("quit");
}

/* Read a command. Returns 0 at the end of the input. */
static int read(void)
{
    char* end;

    printf("(dbx) ");
    if ((PORT & 0x40) == 0) {
        return typed(line);
    }
    if (fgets(line, MAXLINE, stdin) == NULL) {
        return 0;
    }
    end = strchr(line, '\n');
    if (end != NULL) {
        *end = 0;
    }
    printf("%s\n", line);
    return 1;
}

/* Do a command. Returns 0 for quit. */
static int command(char* s)
{
    char* rest;

    for (rest = s + strlen(s); rest > s && rest[-1] == ' '; --rest) {
        rest[-1] = 0;
    }
    if (*s == 0) {
        return 1;
    }
    if (word(s, "quit") != NULL) {
        return 0;
    }
    if ((rest = word(s, "run")) != NULL) {
        strcpy(IOBUF, rest);
        go(RUN, 0);
    } else if (word(s, "cont") != NULL) {
        go(GO_ON, CONT);
    } else if (word(s, "step") != NULL) {
        go(GO_ON, STEP);
    } else if (word(s, "next") != NULL) {
        go(GO_ON, NEXT);
    } else if ((rest = word(s, "stop")) != NULL) {
        stop(rest);
    } else if (word(s, "status") != NULL) {
        all(STOPS);
    } else if ((rest = word(s, "delete")) != NULL) {
        COUNT = atoi(rest);
        ask(DELETE);
    } else if (word(s, "where") != NULL) {
        all(CALL);
    } else if ((rest = word(s, "print")) != NULL) {
        strcpy(IOBUF, rest);
        if (ask(PRINT)) {
            printf("%s\n", IOBUF);
        }
    } else if ((rest = word(s, "list")) != NULL) {
        list(rest);
    } else if (word(s, "help") != NULL) {
        help();
    } else {
        printf("unknown command: %s (try help)\n", s);
    }
    return 1;
}

int main(int argc, char* argv[])
{
    if (argc != 2) {
        puts("usage: dbx file.c|file.asm");
        return 1;
    }
    strcpy(IOBUF, argv[1]);
    printf("building %s\n", argv[1]);
    strcpy(IOBUF, argv[1]);
    if (!ask(BUILD)) {
        return 1;
    }
    at = 1;
    while (read() && command(skip(line))) {
    }
    return 0;
}
