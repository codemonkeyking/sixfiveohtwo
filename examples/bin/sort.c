/* sort.c: print the lines of files, or of standard input, in order (ADR 0186).
 *
 * Runs from the OS shell as `sort [-nru] [file...]`. Lines are compared byte by
 * byte, or with -n by the whole number that they start with, however long it is.
 * -r turns the order, and -u prints one of the lines that are the same. The exit
 * status is 0, or 2 after an error, and then nothing is printed. A name of - is
 * standard input.
 *
 * All lines are in the heap: the text from its start, and from its end two tables
 * of pointers, between which a merge sort goes back and forth. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DFLAG (*(unsigned char*)0xA7)   /* bit 7: fopen opened a directory */
#define STEP 512                /* so much less heap is asked for */

static unsigned char by_number;
static unsigned char backward;
static unsigned char once;

static char* text;              /* the heap */
static char* text_end;
static char* top;
static char** line;             /* the lines, in order after order() */
static unsigned lines;

static void die(char* what, char* why)
{
    fprintf(stderr, "sort: %s%s\n", what, why);
    exit(2);
}

/* Empty the memory, all of which is one block. */
static void begin(void)
{
    unsigned size = 0xB000u;

    if (text == NULL) {
        while ((text = malloc(size)) == NULL) {
            size -= STEP;
        }
        top = text + size;
    }
    text_end = text;
    lines = 0;
}

/* Open a file to read, or standard input for -. A directory opens too, and has no
 * bytes. */
static FILE* input(char* name)
{
    FILE* f;

    if (strcmp(name, "-") == 0) {
        return stdin;
    }
    f = fopen(name, "r");
    if (f == NULL || DFLAG & 0x80) {
        die(name, ": cannot read");
    }
    return f;
}

/* Add a file to the text. One without a new line at its end gets it. */
static void add(char* name)
{
    FILE* f = input(name);
    unsigned room;
    int n;

    do {
        room = top - text_end;
        if (room < 2) {
            die(name, ": too large");
        }
        if (room > 256) {
            room = 256;
        }
        n = fread(text_end, 1, room - 1, f);
        text_end += n;
    } while (n > 0);
    if (text_end > text && text_end[-1] != '\n') {
        *text_end = '\n';
        ++text_end;
    }
    fclose(f);
}

/* Find the lines, and end each with a NUL. */
static void split(void)
{
    char* p = text;
    char* q;
    unsigned n = 0;

    if (text_end > text && text_end[-1] != '\n') {
        *text_end = '\n';
        ++text_end;
    }
    while (p < text_end) {
        p = memchr(p, '\n', text_end - p);
        ++p;
        ++n;
    }
    if (n > (unsigned)(top - text_end) / (2 * sizeof(char*))) {
        die("too many lines", "");
    }
    line = (char**)top - n;
    lines = n;
    p = text;
    for (n = 0; n < lines; ++n) {
        line[n] = p;
        q = memchr(p, '\n', text_end - p);
        *q = 0;
        p = q + 1;
    }
}

/* The first digit that counts of the number at the start of s. */
static char* number(char* s, unsigned char* negative)
{
    while (*s == ' ' || *s == '\t') {
        ++s;
    }
    *negative = *s == '-';
    if (*negative) {
        ++s;
    }
    while (*s == '0') {
        ++s;
    }
    return s;
}

static int digits(char* s)
{
    int n = 0;

    while (s[n] >= '0' && s[n] <= '9') {
        ++n;
    }
    return n;
}

static int by_value(char* a, char* b)
{
    unsigned char minus_a, minus_b;
    int na, nb, d;

    a = number(a, &minus_a);
    b = number(b, &minus_b);
    na = digits(a);
    nb = digits(b);
    if (na == 0 && nb == 0) {
        return 0;               /* -0 is 0 */
    }
    if (na == 0) {
        minus_a = 0;
    }
    if (nb == 0) {
        minus_b = 0;
    }
    if (minus_a != minus_b) {
        return minus_a ? -1 : 1;
    }
    d = na != nb ? na - nb : strncmp(a, b, na);
    return minus_a ? -d : d;
}

static int compare(char* a, char* b)
{
    return by_number ? by_value(a, b) : strcmp(a, b);
}

/* Order the pointers. Lines that are the same stay as they came. */
static void order(void)
{
    char** from = line;
    char** to = line - lines;
    char** swap;
    unsigned width, i, j, k, middle, end;
    int d;

    for (width = 1; width < lines; width *= 2) {
        k = 0;
        while (k < lines) {
            i = k;
            middle = lines - k > width ? k + width : lines;
            j = middle;
            end = lines - middle > width ? middle + width : lines;
            while (i < middle && j < end) {
                d = compare(from[i], from[j]);
                if (backward ? d >= 0 : d <= 0) {
                    to[k] = from[i];
                    ++i;
                } else {
                    to[k] = from[j];
                    ++j;
                }
                ++k;
            }
            while (i < middle) {
                to[k] = from[i];
                ++i;
                ++k;
            }
            while (j < end) {
                to[k] = from[j];
                ++j;
                ++k;
            }
        }
        swap = from;
        from = to;
        to = swap;
    }
    line = from;
}

/* Is line i printed, or was the same one before it? */
static int shown(unsigned i)
{
    return !once || i == 0 || compare(line[i - 1], line[i]) != 0;
}

int main(int argc, char* argv[])
{
    char* p;
    unsigned n;
    int i;

    for (i = 1; i < argc && argv[i][0] == '-' && argv[i][1]; ++i) {
        for (p = argv[i] + 1; *p; ++p) {
            if (*p == 'n') {
                by_number = 1;
            } else if (*p == 'r') {
                backward = 1;
            } else if (*p == 'u') {
                once = 1;
            } else {
                die("usage: sort [-nru] [file...]", "");
            }
        }
    }
    begin();
    if (i == argc) {
        add("-");
    }
    for (; i < argc; ++i) {
        add(argv[i]);
    }
    split();
    order();
    for (n = 0; n < lines; ++n) {
        if (shown(n)) {
            puts(line[n]);
        }
    }
    return 0;
}
