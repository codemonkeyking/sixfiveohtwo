/* make.c: rebuild what changed (ADR 0095).
 *
 * Runs from the OS shell as `make [-f file] [target]`. It reads rules from
 * Makefile (or the file after -f):
 *
 *     target: prerequisites
 *     <tab>command
 *
 * A target is stale when it is missing or a prerequisite is newer. make cannot
 * run programs itself (exec loads over the caller), so it queues the commands
 * of every stale rule with go65_queue and returns; the shell runs them in order
 * and stops at the first one that fails. A rule `%.i: %.c` matches any name
 * ending in .i; in commands $@ is the target and $< the first prerequisite.
 * A rule with no commands takes them from a matching pattern rule. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <go65sys.h>

#define MAXRULES 12
#define MAXPRE 3
#define MAXCMDS 3
#define NAMELEN 20
#define CMDLEN 64
#define QLEN 80
#define MAXQ 12
#define MAXTEXT 1500
#define MAXDEPTH 6

static char text[MAXTEXT + 1];
static char tnames[MAXRULES * NAMELEN];
static char tpre[MAXRULES * MAXPRE * NAMELEN];
static char tcmd[MAXRULES * MAXCMDS * CMDLEN];
static unsigned char npre[MAXRULES];
static unsigned char ncmd[MAXRULES];
static unsigned char nrules;
static unsigned char npat;
static char queued[MAXQ * QLEN];
static unsigned char nq;
static char* file;

static void die(const char* msg, const char* arg)
{
    printf("make: %s%s\n", msg, arg);
    exit(1);
}

static char* tname(unsigned char r)
{
    return tnames + r * NAMELEN;
}

static char* pre(unsigned char r, unsigned char i)
{
    return tpre + (r * MAXPRE + i) * NAMELEN;
}

static char* cmd(unsigned char r, unsigned char i)
{
    return tcmd + (r * MAXCMDS + i) * CMDLEN;
}

static int ispat(const char* s)
{
    return s[0] == '%';
}

static void copyname(char* dst, const char* src)
{
    unsigned char i;

    i = 0;
    while (src[i] != 0 && src[i] != ' ' && src[i] != '\t' && src[i] != ':' && i < NAMELEN - 1) {
        dst[i] = src[i];
        ++i;
    }
    if (i == 0 || (src[i] != 0 && src[i] != ' ' && src[i] != '\t' && src[i] != ':')) {
        die("name too long or missing: ", src);
    }
    dst[i] = 0;
}

/* parse reads the rules from text. A line is a rule, a tab-indented command,
 * a comment or blank. */
static void parse(void)
{
    char* p;
    char* eol;
    unsigned ln;
    unsigned char r;
    unsigned char i;
    char* q;

    p = text;
    ln = 0;
    r = 255;
    while (*p != 0) {
        eol = p;
        while (*eol != 0 && *eol != '\n') {
            ++eol;
        }
        ++ln;
        if (*eol != 0) {
            *eol = 0;
            ++eol;
        }
        if (*p == '\t') {
            if (r == 255) {
                printf("%s:%u: command before any rule\n", file, ln);
                exit(1);
            }
            while (*p == '\t' || *p == ' ') {
                ++p;
            }
            if (*p != 0 && *p != '#') {
                if (ncmd[r] >= MAXCMDS || strlen(p) >= CMDLEN) {
                    printf("%s:%u: command too long or too many\n", file, ln);
                    exit(1);
                }
                strcpy(cmd(r, ncmd[r]), p);
                ncmd[r] += 1;
            }
        } else if (*p != 0 && *p != '#') {
            q = strchr(p, ':');
            if (q == NULL || nrules >= MAXRULES) {
                printf("%s:%u: expected target: prerequisites\n", file, ln);
                exit(1);
            }
            r = nrules;
            ++nrules;
            copyname(tname(r), p);
            p = q + 1;
            while (*p != 0) {
                while (*p == ' ' || *p == '\t') {
                    ++p;
                }
                if (*p == 0 || *p == '#') {
                    break;
                }
                if (npre[r] >= MAXPRE) {
                    printf("%s:%u: too many prerequisites\n", file, ln);
                    exit(1);
                }
                copyname(pre(r, npre[r]), p);
                npre[r] += 1;
                while (*p != 0 && *p != ' ' && *p != '\t') {
                    ++p;
                }
            }
        }
        p = eol;
    }
}

/* match: does name fit pattern t ("%suffix")? It leaves the stem length in
 * *stem. */
static int match(const char* t, const char* name, unsigned char* stem)
{
    unsigned char n;
    unsigned char s;

    n = strlen(name);
    s = strlen(t) - 1;
    if (n <= s || strcmp(name + n - s, t + 1) != 0) {
        return 0;
    }
    *stem = n - s;
    return 1;
}

/* fillpat writes pattern p with its % replaced by the stem of name. */
static void fillpat(char* out, const char* p, const char* name, unsigned char stem)
{
    unsigned char i;

    i = 0;
    while (*p != 0) {
        if (*p == '%') {
            memcpy(out + i, name, stem);
            i += stem;
        } else {
            out[i] = *p;
            ++i;
        }
        ++p;
    }
    out[i] = 0;
}

static int exists(const char* name)
{
    unsigned char t[4];

    return go65_stat(name, t) == 0;
}

static int newer(const unsigned char* a, const unsigned char* b)
{
    signed char i;

    for (i = 3; i >= 0; --i) {
        if (a[i] != b[i]) {
            return a[i] > b[i];
        }
    }
    return 0;
}

static int findexplicit(const char* name)
{
    unsigned char r;

    for (r = 0; r < nrules; ++r) {
        if (!ispat(tname(r)) && strcmp(tname(r), name) == 0) {
            return r;
        }
    }
    return -1;
}

/* findpat returns the pattern rule that can make name: its stem is in *stem
 * and its prerequisite, with the stem filled in, in out. */
static int findpat(const char* name, unsigned char* stem, char* out, unsigned char depth);

static int canbuild(const char* name, unsigned char depth)
{
    unsigned char stem;
    char out[NAMELEN + 8];

    if (exists(name) || findexplicit(name) >= 0) {
        return 1;
    }
    return depth < MAXDEPTH && findpat(name, &stem, out, depth) >= 0;
}

static int findpat(const char* name, unsigned char* stem, char* out, unsigned char depth)
{
    unsigned char r;

    for (r = 0; r < nrules; ++r) {
        if (ispat(tname(r)) && npre[r] > 0 && match(tname(r), name, stem)) {
            fillpat(out, pre(r, 0), name, *stem);
            if (canbuild(out, depth + 1)) {
                return r;
            }
        }
    }
    return -1;
}

/* subst expands $@ and $< in src into the next slot of the queue. */
static void emit(const char* src, const char* target, const char* first)
{
    char* out;
    unsigned char i;
    const char* v;

    if (nq >= MAXQ) {
        die("too many commands", "");
    }
    out = queued + nq * QLEN;
    i = 0;
    while (*src != 0) {
        v = NULL;
        if (*src == '$' && src[1] == '@') {
            v = target;
        } else if (*src == '$' && src[1] == '<') {
            v = first;
        }
        if (v != NULL) {
            if (i + strlen(v) >= QLEN) {
                die("command too long: ", src);
            }
            strcpy(out + i, v);
            i += strlen(v);
            src += 2;
        } else {
            if (i + 1 >= QLEN) {
                die("command too long: ", src);
            }
            out[i] = *src;
            ++i;
            ++src;
        }
    }
    out[i] = 0;
    ++nq;
}

/* build brings name up to date. It returns 1 when it queued commands for it,
 * 0 when it is current. */
static int build(const char* name, unsigned char depth)
{
    int r;
    int pr;
    unsigned char stem;
    unsigned char i;
    unsigned char stale;
    unsigned char have;
    unsigned char tn[4];
    unsigned char tp[4];
    char pname[NAMELEN + 8];
    char first[NAMELEN + 8];

    if (depth > MAXDEPTH) {
        die("rules nest too deep at ", name);
    }
    have = go65_stat(name, tn) == 0;
    r = findexplicit(name);
    pr = findpat(name, &stem, pname, depth);
    if (r < 0 && pr < 0) {
        if (!have) {
            die("*** No rule to make target ", name);
        }
        return 0;
    }
    stale = !have;
    first[0] = 0;
    if (r >= 0) {
        for (i = 0; i < npre[r]; ++i) {
            if (first[0] == 0) {
                strcpy(first, pre(r, i));
            }
            if (build(pre(r, i), depth + 1)) {
                stale = 1;
            } else if (have && go65_stat(pre(r, i), tp) == 0 && newer(tp, tn)) {
                stale = 1;
            }
        }
    }
    if (pr >= 0 && (r < 0 || ncmd[r] == 0)) {
        if (first[0] == 0) {
            strcpy(first, pname);
        }
        if (build(pname, depth + 1)) {
            stale = 1;
        } else if (have && go65_stat(pname, tp) == 0 && newer(tp, tn)) {
            stale = 1;
        }
    }
    if (!stale) {
        return 0;
    }
    if (r >= 0 && ncmd[r] > 0) {
        for (i = 0; i < ncmd[r]; ++i) {
            emit(cmd(r, i), name, first);
        }
    } else if (pr >= 0) {
        for (i = 0; i < ncmd[pr]; ++i) {
            emit(cmd(pr, i), name, first);
        }
    }
    return 1;
}

int main(int argc, char* argv[])
{
    FILE* f;
    unsigned n;
    unsigned char i;
    char* target;

    file = "Makefile";
    target = NULL;
    for (i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-f") == 0 && i + 1 < argc) {
            ++i;
            file = argv[i];
        } else {
            target = argv[i];
        }
    }
    f = fopen(file, "r");
    if (f == NULL) {
        die("cannot open ", file);
    }
    n = fread(text, 1, MAXTEXT + 1, f);
    fclose(f);
    if (n > MAXTEXT) {
        die("Makefile too long: ", file);
    }
    text[n] = 0;
    parse();
    if (target == NULL) {
        for (i = 0; i < nrules; ++i) {
            if (!ispat(tname(i))) {
                target = tname(i);
                break;
            }
        }
    }
    if (target == NULL) {
        die("no targets in ", file);
    }
    if (!build(target, 0)) {
        printf("make: '%s' is up to date.\n", target);
        return 0;
    }
    for (i = 0; i < nq; ++i) {
        if (go65_queue(queued + i * QLEN) != 0) {
            die("shell queue full", "");
        }
    }
    return 0;
}
