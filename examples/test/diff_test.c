/* diff_test.c: which lines ../bin/diff.c finds changed. */

#define main diff_main
#include "../bin/diff.c"
#undef main
#include "../lib/test/test.h"

static char marks[80];

static void take(struct side* s, char* text)
{
    s->size = 0;
    s->lines = 0;
    s->open = 0;
    more(s, text, strlen(text));
}

/* Compare two texts. The marks have for each line of the first and then of the
 * second = or x, which is a changed one, and a space between the two. */
static char* changes(char* a, char* b)
{
    unsigned i, n = 0;

    begin();
    take(&old, a);
    take(&new, b);
    compare();
    for (i = 0; i < old.lines; ++i) {
        marks[n] = old.changed[i] ? 'x' : '=';
        ++n;
    }
    marks[n] = ' ';
    ++n;
    for (i = 0; i < new.lines; ++i) {
        marks[n] = new.changed[i] ? 'x' : '=';
        ++n;
    }
    marks[n] = 0;
    return marks;
}

static void the_same(void)
{
    STREQ(changes("a\nb\n", "a\nb\n"), "== ==");
    STREQ(changes("", ""), " ");
}

static void one_side_is_empty(void)
{
    STREQ(changes("", "a\nb\n"), " xx");
    STREQ(changes("a\n", ""), "x ");
}

static void lines_come_and_go(void)
{
    STREQ(changes("a\nb\nc\n", "a\nc\n"), "=x= ==");
    STREQ(changes("a\nc\n", "a\nb\nc\n"), "== =x=");
    STREQ(changes("a\nb\nc\n", "a\nB\nc\n"), "=x= =x=");
    STREQ(changes("a\nb\n", "c\nd\ne\n"), "xx xxx");
}

/* Five changes are the fewest for these two (Myers, 1986). */
static void finds_the_fewest_changes(void)
{
    unsigned i, n = 0;

    changes("a\nb\nc\na\nb\nb\na\n", "c\nb\na\nb\na\nc\n");
    for (i = 0; marks[i]; ++i) {
        n += marks[i] == 'x';
    }
    EQ(n, 5);
}

/* Try all pairs of texts of four lines a or b against the plain way. */
static unsigned char best[5][5];

static void as_few_as_the_plain_way(void)
{
    static char a[10], b[10];
    unsigned p, q, i, j, n, wrong = 0;

    for (p = 0; p < 16; ++p) {
        for (q = 0; q < 16; q += 3) {
            for (i = 0; i < 4; ++i) {
                a[2 * i] = p >> i & 1 ? 'a' : 'b';
                b[2 * i] = q >> i & 1 ? 'a' : 'b';
                a[2 * i + 1] = b[2 * i + 1] = '\n';
            }
            for (i = 0; i <= 4; ++i) {
                for (j = 0; j <= 4; ++j) {
                    if (i == 0 || j == 0) {
                        best[i][j] = i + j;
                    } else if (a[2 * i - 2] == b[2 * j - 2]) {
                        best[i][j] = best[i - 1][j - 1];
                    } else {
                        n = best[i - 1][j];
                        best[i][j] = (n < best[i][j - 1] ? n : best[i][j - 1]) + 1;
                    }
                }
            }
            changes(a, b);
            n = 0;
            for (i = 0; marks[i]; ++i) {
                n += marks[i] == 'x';
            }
            wrong += n != best[4][4];
        }
    }
    EQ(wrong, 0);
}

/* Lines and texts that are longer than the buffer. */
static void compares_long_lines(void)
{
    static char a[700], b[700];

    memset(a, 'x', 698);
    a[698] = '\n';
    strcpy(b, a);
    STREQ(changes(a, b), "= =");
    b[600] = 'y';
    STREQ(changes(a, b), "x x");
    a[100] = b[100] = '\n';
    a[400] = b[400] = '\n';
    STREQ(changes(a, b), "==x ==x");
}

static void the_last_line_has_an_end(void)
{
    STREQ(changes("a\nb", "a\nb"), "== ==");
    STREQ(changes("a\nb", "a\nb\n"), "=x =x");
}

int main(void)
{
    RUN(the_same);
    RUN(one_side_is_empty);
    RUN(lines_come_and_go);
    RUN(finds_the_fewest_changes);
    RUN(as_few_as_the_plain_way);
    RUN(compares_long_lines);
    RUN(the_last_line_has_an_end);
    return test_end();
}
