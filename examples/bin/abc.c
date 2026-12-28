/* abc.c: abc notation to tables of notes for tune.h (ADR 0178).
 *
 *   abc tune.abc > tune.h      C
 *   abc -s tune.abc > tune.i   asm source
 *
 * docs/tune-h.md says which part of abc it knows. A length is counted in 960ths
 * of a whole note, so that triplets and quintuplets come out even, until the
 * tune ends. Then the longest unit is found that all lengths are a multiple of.
 */

#include <stdio.h>
#include <string.h>

#define WHOLE   960u
#define PARTS   3
#define MOST    1200            /* notes of a part, repeats written out */
#define NAMELEN 22
#define JIFFIES 3600            /* ticks in a minute */
#define NONE    0xFFFFu

/* A part of the tune, and where its reader is. */
struct part {
    char id[8];                 /* of its V: field */
    unsigned count;
    unsigned from;              /* where the repeat starts */
    unsigned ending;            /* where the first ending starts, or NONE */
    unsigned unit;              /* L: */
    signed char key[7];         /* sharps of C D E F G A B in the key */
    unsigned char tie;          /* the last note goes on */
    unsigned char left;         /* notes left in a tuplet */
    unsigned char times, over;  /* whose lengths are times / over */
    unsigned char dots;         /* broken rhythm: > or <, how often */
    char broken;
};
static struct part parts[PARTS];
static struct part* p;
static unsigned char pitch[PARTS][MOST];
static unsigned length[PARTS][MOST];
static unsigned char* pitches;          /* those of p */
static unsigned* lengths;
static unsigned char used;              /* parts of the tune */

/* The accidentals of a bar, by the step above C1. */
#define STEPS 56
#define UNSET 100
static signed char bar[STEPS];

static char* path;
static unsigned line;
static char text[256];
static char* s;                 /* where the line is read */
static char title[NAMELEN + 1];
static unsigned meter;          /* length of a bar */
static unsigned char triple;    /* 6/8, 9/8 or 12/8 */
static unsigned default_unit;
static unsigned beat, speed;    /* Q: */
static unsigned char body, bad, source;
static unsigned tunes;

static void fail(char* what)
{
    if (!bad) {
        fprintf(stderr, "%s:%u: %s\n", path, line, what);
    }
    bad = 1;
}

static void unexpected(char c)
{
    static char message[] = "unexpected ' '";

    message[12] = c;
    fail(message);
}

static unsigned char digit(void)
{
    return *s >= '0' && *s <= '9';
}

static unsigned number(void)
{
    unsigned n = 0;

    while (digit()) {
        n = n * 10 + (*s++ - '0');
        if (n > 999) {
            fail("the number is too large");
        }
    }
    return n;
}

static void blanks(void)
{
    while (*s == ' ' || *s == '\t') {
        ++s;
    }
}

/* n / d of len, which has to come out even. */
static unsigned part_of(unsigned len, unsigned n, unsigned d)
{
    unsigned long all;

    if (d == 0) {
        fail("a length of 1/0");
        return len;
    }
    all = (unsigned long)len * n;
    if (all % d) {
        fail("the note is too short");
    }
    all /= d;
    if (all > 65535u) {
        fail("the note is too long");
    }
    return (unsigned)all;
}

/* A fraction such as 1/8 as a length. */
static unsigned fraction(void)
{
    unsigned n, d = 1;

    n = number();
    if (*s == '/') {
        ++s;
        d = number();
    }
    return part_of(WHOLE, n, d);
}

/* The length behind a note: 3, /, //, 3/2, /4. */
static unsigned scaled(unsigned len)
{
    unsigned n = 1, d = 1;

    if (digit()) {
        n = number();
    }
    while (*s == '/') {
        ++s;
        if (digit()) {
            d *= number();
        } else {
            d *= 2;
        }
    }
    return n == 1 && d == 1 ? len : part_of(len, n, d);
}

/* ---- the parts ---- */

static void choose(unsigned char n)
{
    p = &parts[n];
    pitches = pitch[n];
    lengths = length[n];
}

static void clear_bar(void)
{
    memset(bar, UNSET, STEPS);
}

static void start_part(unsigned char n)
{
    struct part* first = &parts[0];

    choose(n);
    p->count = p->from = 0;
    p->ending = NONE;
    p->tie = p->left = p->dots = 0;
    if (n) {
        p->unit = first->unit;
        memcpy(p->key, first->key, 7);
    }
    used = n + 1;
}

static void put(unsigned char note, unsigned len)
{
    unsigned n = p->count;

    if (n == MOST) {
        fail("too many notes");
        return;
    }
    pitches[n] = note;
    lengths[n] = len;
    ++p->count;
}

/* Play the notes from here to there again. */
static void again(unsigned from, unsigned to)
{
    for (; from < to && !bad; ++from) {
        put(pitches[from], lengths[from]);
    }
}

/* ---- fields ---- */

/* The semitone of C D E F G A B, and the sharps of its major key plus 1. */
static const unsigned char semitone[7] = { 0, 2, 4, 5, 7, 9, 11 };
static const unsigned char major[7] = { 1, 3, 5, 0, 2, 4, 6 };
static const unsigned char sharps[7] = { 3, 0, 4, 1, 5, 2, 6 };         /* F C G D A E B */

/* 0 to 6 for C to B. */
static unsigned char step_of(char c)
{
    return c < 'C' ? c - 'A' + 5 : c - 'C';
}

static char modes[] = "majionmixdoraeominphrloclyd";
static const signed char mode_sharps[] = { 0, 0, -1, -2, -3, -3, -4, -5, 1 };

static void key_field(void)
{
    int n;
    unsigned char i, k;
    char mode[4];

    blanks();
    memset(p->key, 0, 7);
    if (*s < 'A' || *s > 'G') {
        return;                 /* none */
    }
    n = major[step_of(*s++)] - 1;
    if (*s == '#') {
        n += 7;
        ++s;
    } else if (*s == 'b') {
        n -= 7;
        ++s;
    }
    blanks();
    for (i = 0; i < 3; ++i) {
        mode[i] = 0;
        if (*s > ' ' && *s != ']') {
            mode[i] = *s++ | 0x20;
        }
    }
    mode[3] = 0;
    if (mode[0] == 'm' && mode[1] == 0) {
        n -= 3;
    } else if (mode[2]) {
        for (i = 0; i < 9; ++i) {
            if (!memcmp(modes + 3 * i, mode, 3)) {
                n += mode_sharps[i];
                break;
            }
        }
        /* What else is there may be clef=bass, which changes nothing here. */
    }
    for (i = 0; i < 7; ++i) {
        k = sharps[n >= 0 ? i : 6 - i];
        if (n > i) {
            p->key[k] = 1;
        } else if (-n > i) {
            p->key[k] = -1;
        }
    }
    if (n > 7) {
        for (i = 0; i < n - 7; ++i) {
            p->key[sharps[i]] = 2;
        }
    }
}

static void meter_field(void)
{
    unsigned n;

    blanks();
    triple = 0;
    if (*s == 'C') {
        meter = WHOLE;
    } else if (digit()) {
        n = number();
        if (*s != '/') {
            fail("not a meter");
            return;
        }
        ++s;
        meter = part_of(WHOLE, n, number());
        triple = n == 6 || n == 9 || n == 12;
    }
    if (!default_unit && !body) {
        parts[0].unit = meter * 4u < WHOLE * 3u ? WHOLE / 16 : WHOLE / 8;
    }
}

/* 1/4=120, or 120 for so many units. */
static void tempo_field(void)
{
    char* equal = strchr(s, '=');

    beat = 0;
    if (*s == '"') {
        s = strchr(s + 1, '"');
        if (!s) {
            fail("no end of the text");
            s = text;
            return;
        }
        ++s;
        blanks();
    }
    if (equal) {
        for (; *s != '='; blanks()) {   /* several notes make one beat */
            if (!digit()) {
                fail("not a tempo");
                return;
            }
            beat += fraction();
            blanks();
        }
        ++s;
        blanks();
    }
    speed = number();
    if (!speed) {
        fail("not a tempo");
    }
}

/* The name of the table: the title in small letters, and _ for all else. */
static void title_field(void)
{
    unsigned char n;
    char c;

    if (title[0]) {
        return;                 /* a second title */
    }
    blanks();
    for (n = 0; n < NAMELEN && *s; ++s) {
        c = *s;
        if (c >= 'A' && c <= 'Z') {
            c |= 0x20;
        }
        if ((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9' && n)) {
            title[n++] = c;
        } else if (n && title[n - 1] != '_') {
            title[n++] = '_';
        }
    }
    while (n && title[n - 1] == '_') {
        --n;
    }
    title[n] = 0;
}

/* V: goes on with a part, or starts it. */
static void voice_field(void)
{
    char id[8];
    unsigned char n;

    blanks();
    for (n = 0; *s > ' ' && *s != ']'; ++s) {
        if (n < 7) {
            id[n++] = *s;
        }
    }
    id[n] = 0;
    for (n = 0; n < used; ++n) {
        if (!parts[n].id[0] && !parts[n].count) {
            break;              /* the first part had no name so far */
        }
        if (!strcmp(parts[n].id, id)) {
            choose(n);
            clear_bar();
            return;
        }
    }
    if (n == PARTS) {
        fail("more than 3 voices");
        return;
    }
    if (n == used) {
        start_part(n);
    }
    choose(n);
    strcpy(p->id, id);
    clear_bar();
}

static void field(char name)
{
    switch (name) {
    case 'T':
        title_field();
        break;
    case 'M':
        meter_field();
        break;
    case 'L':
        blanks();
        default_unit = 1;
        p->unit = fraction();
        break;
    case 'Q':
        blanks();
        tempo_field();
        break;
    case 'K':
        key_field();
        clear_bar();
        body = 1;
        break;
    case 'V':
        voice_field();
        break;
    }
}

/* ---- notes ---- */

/* Read one note or rest, without its length. Returns 0 to 127. */
static unsigned char read_note(void)
{
    int sharp = UNSET, octave = 3, note;
    unsigned char step, at, last;

    if (*s == 'z' || *s == 'x') {
        ++s;
        return 0;
    }
    if (*s == '^' || *s == '_' || *s == '=') {
        sharp = 0;
        for (; *s == '^'; ++s) {
            ++sharp;
        }
        for (; *s == '_'; ++s) {
            --sharp;
        }
        if (*s == '=') {
            ++s;
        }
    }
    if ((*s & 0xDF) < 'A' || (*s & 0xDF) > 'G') {
        unexpected(*s);
        return 0;
    }
    step = step_of(*s & 0xDF);
    if (*s >= 'a') {
        ++octave;
    }
    ++s;
    for (; *s == '\'' || *s == ','; ++s) {
        octave += *s == ',' ? -1 : 1;
    }
    if (octave < 0 || octave > 7) {
        fail("the note is too high or too low");
        return 0;
    }
    at = octave * 7 + step;
    note = octave * 12 + semitone[step] + 1;
    if (sharp != UNSET) {
        bar[at] = sharp;
    } else if (bar[at] != UNSET) {
        sharp = bar[at];
    } else {
        sharp = p->key[step];
        if (p->tie && p->count) {       /* its accidental goes over the bar */
            last = pitches[p->count - 1];
            if (last + 2 >= note && last <= note + 2) {
                sharp = last - note;
            }
        }
    }
    note += sharp;
    if (note < 1) {
        fail("the note is too high or too low");
    }
    return note;
}

/* Add a note, with what waits for it. */
static void add(unsigned char note, unsigned len)
{
    unsigned n, less;

    if (p->left) {
        --p->left;
        len = part_of(len, p->times, p->over);
    }
    if (p->dots) {              /* the one before and this one share the time */
        for (less = len; p->dots; --p->dots) {
            less = part_of(less, 1, 2);
        }
        n = p->count - 1;
        if (p->broken == '>') {
            lengths[n] += lengths[n] - part_of(less, lengths[n], len);
            len = less;
        } else {
            lengths[n] = part_of(less, lengths[n], len);
            len += len - less;
        }
    }
    if (p->tie) {
        p->tie = 0;
        n = p->count - 1;
        if (pitches[n] == note) {
            lengths[n] += len;
            return;
        }
    }
    if (note || len) {
        put(note, len);
    }
}

/* (3 or (5:4:6, behind the parenthesis. */
static void tuplet(void)
{
    unsigned char n, in, count;

    n = number();
    in = n == 3 || n == 6 ? 2 : n == 2 || n == 4 || n == 8 ? 3 : triple ? 3 : 2;
    count = n;
    if (*s == ':') {
        ++s;
        if (digit()) {
            in = number();
        }
        if (*s == ':') {
            ++s;
            if (digit()) {
                count = number();
            }
        }
    }
    p->times = in;
    p->over = n;
    p->left = count;
}

/* | and what is around it. */
static void bar_line(void)
{
    unsigned char ends = 0, starts = 0;

    clear_bar();
    for (;; ++s) {
        if (*s == ':') {
            if (s[1] == '|' || s[1] == ':') {
                ends = 1;
            } else {
                starts = 1;
            }
        } else if (*s != '|' && *s != ']') {
            break;
        }
    }
    if (ends && s[-1] == ':' && s[-2] == ':') {
        starts = 1;             /* :: */
    }
    if (ends) {
        again(p->from, p->ending == NONE ? p->count : p->ending);
    }
    blanks();
    if (*s == '[' && s[1] >= '0' && s[1] <= '9') {
        ++s;
    }
    if (digit()) {
        if (number() == 1) {
            p->ending = p->count;
        } else {
            p->ending = NONE;   /* the last time */
            p->from = p->count;
        }
        while (digit() || *s == ',' || *s == '-') {
            ++s;
        }
    } else if (starts || ends) {
        p->ending = NONE;
        p->from = p->count;
    }
}

/* Go behind the next c. */
static void skip(char c)
{
    char* end = strchr(s + 1, c);

    if (!end) {
        unexpected(*s);
        end = s + strlen(s) - 1;
    }
    s = end + 1;
}

/* A chord counts as its first note. */
static void chord(void)
{
    unsigned char note = 0, first = 1, n;
    unsigned len = p->unit;

    ++s;
    while (*s != ']' && !bad) {
        n = read_note();
        if (first) {
            note = n;
            len = scaled(p->unit);
            first = 0;
        } else {
            scaled(p->unit);
        }
        if (*s == '-') {
            ++s;
        }
    }
    ++s;
    add(note, scaled(len));
}

static void music(void)
{
    unsigned char c, note;

    while ((c = *s) != 0 && !bad) {
        if (c == '%') {
            return;
        }
        if (c == '"' || c == '!') {
            skip(c);
        } else if (c == '{') {
            skip('}');
        } else if (c == '|' || c == ':') {
            bar_line();
        } else if (c == '[') {
            if (s[1] == '|') {
                ++s;
            } else if (s[1] >= '0' && s[1] <= '9') {
                bar_line();
            } else if (s[2] == ':') {
                c = s[1];
                s += 3;
                field(c);
                while (*s && *s != ']') {
                    ++s;
                }
                if (*s) {
                    ++s;
                }
            } else {
                chord();
            }
        } else if (c == '(') {
            ++s;
            if (digit()) {
                tuplet();
            }
        } else if (c == '-') {
            ++s;
            p->tie = p->count != 0;
        } else if (c == '>' || c == '<') {
            ++s;
            if (!p->count) {
                unexpected(c);
            }
            p->broken = c;
            ++p->dots;
        } else if (c == 'Z') {
            ++s;
            add(0, scaled(meter));
        } else if (strchr(" \t).~`\\*yuvHIJKLMNOPQRSTUVW", c)) {
            ++s;                /* a slur, or how to play the note */
        } else {
            note = read_note();
            if (!bad) {
                add(note, scaled(p->unit));
            }
        }
    }
}

/* ---- what comes out ---- */

static unsigned common(unsigned a, unsigned b)
{
    unsigned c;

    while (b) {
        c = a % b;
        a = b;
        b = c;
    }
    return a;
}

static void table(unsigned char n, unsigned unit)
{
    unsigned i, len;

    choose(n);
    printf(source ? "%s" : "static const unsigned char %s", title);
    if (used > 1) {
        printf("_%d", n + 1);
    }
    puts(source ? ":" : "[] = {");
    for (i = 0; i < p->count; ++i) {
        if (i % 12 == 0) {
            printf(source ? "  .byte " : "    ");
        }
        len = lengths[i] / unit;
        if (len > 255) {
            fail("a note has more than 255 units");
            return;
        }
        printf(source ? "%d,%d" : "%d,%d,", pitches[i], len);
        if (i % 12 == 11 || i + 1 == p->count) {
            putchar('\n');
        } else {
            printf(source ? ", " : " ");
        }
    }
    puts(source ? "  .byte 0,0" : "    0,0\n};");
}

/* Print the tune, if there is one. */
static void finish(void)
{
    unsigned i, unit = 0, tempo;
    unsigned long total, first;
    unsigned char n;

    if (bad || !body || !parts[0].count) {
        return;
    }
    for (n = 0; n < used; ++n) {
        choose(n);
        total = 0;
        for (i = 0; i < p->count; ++i) {
            unit = common(lengths[i], unit);
            total += lengths[i];
        }
        if (n == 0) {
            first = total;
        } else if (total != first) {
            fprintf(stderr, "%s:%u: warning: the voices of %s differ in length\n", path, line, title);
        }
    }
    if (!beat) {
        beat = parts[0].unit;
    }
    total = (unsigned long)speed * beat;
    tempo = (unsigned)(((unsigned long)unit * JIFFIES + total / 2) / total);
    if (tempo == 0) {
        fail("the tune is too fast");
        return;
    }
    if (!title[0]) {
        strcpy(title, "tune");
    }
    if (tempo > 255) {
        fail("the tune is too slow");
        return;
    }
    if (tunes++) {
        putchar('\n');
    }
    printf(source ? "%s_tempo = %d\n" : "#define %s_tempo %d\n", title, tempo);
    for (n = 0; n < used && !bad; ++n) {
        table(n, unit);
    }
}

static void begin(void)
{
    title[0] = 0;
    body = 0;
    default_unit = 0;
    meter = WHOLE;
    triple = 0;
    beat = WHOLE / 4;
    speed = 120;
    start_part(0);
    p->id[0] = 0;
    p->unit = WHOLE / 8;
    memset(p->key, 0, 7);
}

int main(int argc, char* argv[])
{
    FILE* f;
    unsigned n;

    if (argc == 3 && !strcmp(argv[1], "-s")) {
        source = 1;
        --argc;
        ++argv;
    }
    if (argc != 2) {
        fputs("usage: abc [-s] file\n", stderr);
        return 2;
    }
    path = argv[1];
    f = fopen(path, "r");
    if (!f) {
        fprintf(stderr, "abc: cannot open %s\n", path);
        return 1;
    }
    begin();
    printf(source ? "; Made from %s by abc.\n" : "/* Made from %s by abc. */\n", path);
    while (!bad && fgets(text, 255, f)) {
        ++line;
        n = strlen(text);
        if (n && text[n - 1] == '\n') {
            text[--n] = 0;
        } else if (n == 254) {
            fail("the line is too long");
        }
        if (n && text[n - 1] == '\r') {
            text[--n] = 0;
        }
        s = text;
        if (text[0] && text[1] == ':' && text[0] != '|' && text[0] != ':') {
            if (text[0] == 'X') {
                finish();
                begin();
            } else {
                s += 2;
                field(text[0]);
            }
        } else if (body) {
            music();
        }
    }
    finish();
    fclose(f);
    return bad;
}
