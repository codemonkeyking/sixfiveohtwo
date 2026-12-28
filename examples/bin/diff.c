/* diff.c: say how two files differ, line by line (ADR 0186).
 *
 * Runs from the OS shell as `diff [-q] old new`, and prints what to change in the
 * old file, as diff has always done: 3c3, 5d4 or 7a8,9, then lines with < of the
 * old file and lines with > of the new one. A name of - is standard input. -q only
 * says that they differ. The exit status is 0 when they are the same, 1 when not,
 * and 2 after an error.
 *
 * It looks for the fewest changes, from both ends to the middle and then on each
 * side of that, so it needs little memory (Eugene W. Myers, "An O(ND) Difference
 * Algorithm and Its Variations", 1986). Lines that the other file does not have are
 * changed in any case, and are taken away first. When a part takes more than LIMIT
 * steps, all of it counts as changed: right, but longer than it could be.
 *
 * The two texts are in banks 2 and 3, behind the hires pages, up to 64 KB each. The
 * tables are in the heap, 7 bytes for a line and at most some 2,700 lines a file. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#define DFLAG (*(unsigned char*)0xA7)   /* bit 7: fopen opened a directory */
#define CHUNK 256               /* of a text, on its way */
#define STEP  512               /* so much less heap is asked for */
#define LIMIT 100               /* steps from each end */
#define SEEN  1024              /* flags for hashes; a power of two */

struct side {
    char* name;
    unsigned char bank;
    unsigned size;
    unsigned lines;
    unsigned* line;             /* where each starts, and the end of the last */
    unsigned char* changed;
    unsigned* hash;             /* of the lines that the other side may have, */
    unsigned* index;            /*   and which these are */
    unsigned kept;
    unsigned char open;         /* the last line has no new line */
};

static struct side old = { "", 2 }, new = { "", 3 };

static char buf[CHUNK], other[CHUNK];
static char* heap;
static char* text_end;          /* what is used of it */
static char* top;
static int* ahead;              /* how far each diagonal came from the start, */
static int* back;               /*   and from the end */

static void die(char* what, char* why)
{
    fprintf(stderr, "diff: %s%s\n", what, why);
    exit(2);
}

/* Empty the memory, all of which is one block. */
static void begin(void)
{
    unsigned size = 0xB000u;

    if (heap == NULL) {
        while ((heap = malloc(size)) == NULL) {
            size -= STEP;
        }
        top = heap + size;
    }
    text_end = heap;
}

static void* room(unsigned size)
{
    char* p = text_end;

    if (size > (unsigned)(top - text_end)) {
        die("files are too large", "");
    }
    text_end += size;
    return p;
}

/* Add n bytes, a chunk at most, to the text of a side. */
static void more(struct side* s, char* from, unsigned n)
{
    char* p = from;
    char* end = from + n;

    if (n == 0) {
        return;
    }
    if (s->size > 0xFFFFu - n) {
        die(s->name, ": too large");
    }
    mm_stash(from, s->bank, s->size, n);
    s->size += n;
    s->open = end[-1] != '\n';
    while ((p = memchr(p, '\n', end - p)) != NULL) {
        ++s->lines;
        ++p;
        if (p == end) {
            break;
        }
    }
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

static void load(struct side* s, char* name)
{
    FILE* f = input(name);
    int n;

    s->name = name;
    while ((n = fread(buf, 1, CHUNK, f)) > 0) {
        more(s, buf, n);
    }
    fclose(f);
}

/* Find the lines of a side. */
static void split(struct side* s)
{
    unsigned at = 0, left = s->size, h = 0, i = 0, n;
    char* p;
    char* end;

    s->lines += s->open;
    s->line = room((s->lines + 1) * sizeof(unsigned));
    s->hash = room((s->lines + 1) * sizeof(unsigned));
    s->index = room(s->lines * sizeof(unsigned));
    s->changed = room(s->lines);
    memset(s->changed, 0, s->lines);
    s->line[0] = 0;
    while (left) {
        n = left > CHUNK ? CHUNK : left;
        mm_fetch(buf, s->bank, at, n);
        end = buf + n;
        for (p = buf; p < end; ++p) {
            h = (h << 3) + h + *p;
            if (*p == '\n') {
                s->hash[i] = h;
                ++i;
                s->line[i] = at + (p - buf) + 1;
                h = 0;
            }
        }
        at += n;
        left -= n;
    }
    if (s->open) {
        s->hash[i] = h;
        s->line[i + 1] = at;
    }
}

/* Mark the lines of s that the other side does not have, and keep the others. */
static void keep(struct side* s, unsigned char* seen, unsigned char flag)
{
    unsigned i, n = 0;

    for (i = 0; i < s->lines; ++i) {
        if (seen[s->hash[i] & (SEEN - 1)] & flag) {
            s->hash[n] = s->hash[i];
            s->index[n] = i;
            ++n;
        } else {
            s->changed[i] = 1;
        }
    }
    s->kept = n;
}

static void see(struct side* s, unsigned char* seen, unsigned char flag)
{
    unsigned i;

    for (i = 0; i < s->lines; ++i) {
        seen[s->hash[i] & (SEEN - 1)] |= flag;
    }
}

/* Are two kept lines with the same hash the same? The new line at the end counts. */
static int equal(int a, int b)
{
    unsigned* i = old.line + old.index[a];
    unsigned* j = new.line + new.index[b];
    unsigned at = i[0], to = j[0], left = i[1] - at, n;

    if (left != j[1] - to) {
        return 0;
    }
    while (left) {
        n = left > CHUNK ? CHUNK : left;
        mm_fetch(buf, old.bank, at, n);
        mm_fetch(other, new.bank, to, n);
        if (memcmp(buf, other, n)) {
            return 0;
        }
        at += n;
        to += n;
        left -= n;
    }
    return 1;
}

#define SAME(a, b) (old.hash[a] == new.hash[b] && equal(a, b))

static void mark(struct side* s, int from, int to)
{
    for (; from < to; ++from) {
        s->changed[s->index[from]] = 1;
    }
}

static int cut_a, cut_b;        /* where middle() cuts */

/* One step further on a diagonal k of a part with n and m lines: the farthest x
 * that a line more of one side gives, or -1. */
static int farther(int* v, int k, int n, int m)
{
    int x = v[k + 1];           /* a line of the new side */
    int z = v[k - 1];           /* a line of the old one */

    if (x >= 0 && x - k > m) {
        x = -1;
    }
    if (z >= 0 && z < n && z + 1 > x) {
        x = z + 1;
    }
    return x;
}

/* Find a place on a shortest way through the lines a0 to a1 and b0 to b1, which
 * differ at both ends. Returns 0 when it takes too long. */
static int middle(int a0, int a1, int b0, int b1)
{
    int n = a1 - a0;
    int m = b1 - b0;
    int delta = n - m;
    int odd = delta & 1;
    int d, k, x, y, r;

    ahead[0] = 0;
    back[0] = 0;
    for (d = 1; d <= LIMIT; ++d) {
        ahead[d + 1] = ahead[-d - 1] = -1;
        back[d + 1] = back[-d - 1] = -1;
        if (d == 1) {           /* these were not set yet */
            ahead[1] = ahead[-1] = back[1] = back[-1] = -1;
        }
        for (k = -d; k <= d; k += 2) {
            x = farther(ahead, k, n, m);
            if (x >= 0) {
                y = x - k;
                while (x < n && y < m && SAME(a0 + x, b0 + y)) {
                    ++x;
                    ++y;
                }
                r = delta - k;
                if (odd && r > -d && r < d && back[r] >= 0 && x + back[r] >= n) {
                    cut_a = a0 + x;
                    cut_b = b0 + y;
                    return 1;
                }
            }
            ahead[k] = x;
        }
        for (k = -d; k <= d; k += 2) {
            x = farther(back, k, n, m);
            if (x >= 0) {
                y = x - k;
                while (x < n && y < m && SAME(a1 - 1 - x, b1 - 1 - y)) {
                    ++x;
                    ++y;
                }
                r = delta - k;
                if (!odd && r >= -d && r <= d && ahead[r] >= 0 && x + ahead[r] >= n) {
                    cut_a = a1 - x;
                    cut_b = b1 - y;
                    return 1;
                }
            }
            back[k] = x;
        }
    }
    return 0;
}

/* Mark the changes between the kept lines a0 to a1 and b0 to b1. */
static void part(int a0, int a1, int b0, int b1)
{
    int a, b;

    for (;;) {
        while (a0 < a1 && b0 < b1 && SAME(a0, b0)) {
            ++a0;
            ++b0;
        }
        while (a0 < a1 && b0 < b1 && SAME(a1 - 1, b1 - 1)) {
            --a1;
            --b1;
        }
        if (a0 == a1 || b0 == b1 || !middle(a0, a1, b0, b1)) {
            mark(&old, a0, a1);
            mark(&new, b0, b1);
            return;
        }
        a = cut_a;
        b = cut_b;
        part(a0, a, b0, b);
        a0 = a;
        b0 = b;
    }
}

/* Mark what changed between the two texts. */
static void compare(void)
{
    unsigned char* seen;

    split(&old);
    split(&new);
    ahead = room(4 * (LIMIT + 2) * sizeof(int));
    ahead += LIMIT + 1;
    back = ahead + 2 * (LIMIT + 2);
    seen = room(SEEN);
    memset(seen, 0, SEEN);
    see(&old, seen, 1);
    see(&new, seen, 2);
    keep(&old, seen, 2);
    keep(&new, seen, 1);
    part(0, old.kept, 0, new.kept);
}

/* Print the lines from + 1 to to as numbers, or the line before when there is
 * none. */
static void range(unsigned from, unsigned to)
{
    if (to > from + 1) {
        printf("%u,", from + 1);
    }
    printf("%u", to);
}

static void show(struct side* s, unsigned from, unsigned to, char* sign)
{
    unsigned at, left, n;

    for (; from < to; ++from) {
        printf(sign);
        at = s->line[from];
        left = s->line[from + 1] - at;
        while (left) {
            n = left > CHUNK ? CHUNK : left;
            mm_fetch(buf, s->bank, at, n);
            fwrite(buf, 1, n, stdout);
            at += n;
            left -= n;
        }
        if (s->open && from == s->lines - 1) {
            puts("\n\\ No newline at end of file");
        }
    }
}

/* Print the changes. Returns the exit status. */
static int report(int quiet)
{
    unsigned i = 0, j = 0, a, b;
    int differ = 0;

    while (i < old.lines || j < new.lines) {
        a = i;
        b = j;
        while (i < old.lines && old.changed[i]) {
            ++i;
        }
        while (j < new.lines && new.changed[j]) {
            ++j;
        }
        if (i == a && j == b) {
            ++i;
            ++j;
            continue;
        }
        differ = 1;
        if (quiet) {
            printf("Files %s and %s differ\n", old.name, new.name);
            break;
        }
        range(a, i);
        putchar(i == a ? 'a' : j == b ? 'd' : 'c');
        range(b, j);
        puts("");
        show(&old, a, i, "< ");
        if (i > a && j > b) {
            puts("---");
        }
        show(&new, b, j, "> ");
    }
    return differ;
}

int main(int argc, char* argv[])
{
    int quiet = argc > 1 && strcmp(argv[1], "-q") == 0;

    if (argc != 3 + quiet) {
        die("usage: diff [-q] old new", "");
    }
    begin();
    load(&old, argv[1 + quiet]);
    load(&new, argv[2 + quiet]);
    compare();
    return report(quiet);
}
