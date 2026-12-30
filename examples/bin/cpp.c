/* cpp.c: the C preprocessor for mini-C (ADR 0093).
 *
 * Runs from the OS shell as `cpp hello.c > hello.i`, then `mcc hello.i`
 * compiles the result. It expands object-like and function-like macros
 * (with # and ##), evaluates #if, #ifdef, #ifndef, #elif, #else and #endif,
 * handles #undef, #line and #error, and inlines #include "name". A line
 * #include <name.h> passes through for mcc, and then /lib/mcc/name.def, if
 * there is one, is read for the header's macros (ADR 0123). So does the name of
 * assembly, #include "name.asm", as it is from the source (ADR 0177). Each file entered
 * or left is marked with a #line line, and every input line gives one output
 * line, so mcc's errors name the original file and line.
 *
 * With -d before the source it also lists the files it reads, for cc
 * (../src/cc/list.c).
 *
 * It is written in the mini-C subset, so mcc can compile it. Macro names and
 * texts live in aux banks 2 and 3, through the memory manager. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#define MAXFILES  4   /* the OS has four file handles */
#define MAXPATH   72
#define SYSDIR    "/lib/mcc/"
#define MAXNAME   32  /* longest macro name, with the NUL */
#define MACBANK   2   /* the first 256 macros; the others are in the next bank */
#define MACREC    256 /* bytes in the bank per macro */
#define MAXMAC    512
#define MAXTEXT   222 /* MACREC less the name and the two counts */
#define MAXPARAM  8
#define OBJECT    255 /* a macro with no parameter list */
#define MAXX      8   /* macros expanding inside one another */
#define XSIZE     256
#define POOLSIZE  2240 /* scratch for argument text; cpp built by mcc must fit below the resident shell (ADR 0110) */
#define IDMAX     64  /* longest name copied whole */
#define MAXCOND   16
#define LINESIZE  256
#define NOMAC     0xFFFFu /* a text that belongs to no macro */
#define C_STR     14  /* in a macro text: #, then a parameter */
#define C_PASTE   15  /* in a macro text: ## */

struct file {
    FILE* f;
    char name[MAXPATH];
    char dir[MAXPATH];
    unsigned char buf[128];
    unsigned char pos;
    unsigned char len;
    unsigned line;
};

static struct file fs[MAXFILES];
static unsigned char nfiles;
static struct file* top;     /* the last of them, which is read */
static int fpushed = -2;     /* a character given back to the file layer */

/* The input stack of macro texts. */
static unsigned char xbuf[MAXX][XSIZE];
static unsigned xlen[MAXX];
static unsigned xpos[MAXX];
static unsigned xmac[MAXX];
static unsigned char xend[MAXX];
static int xafter[MAXX];           /* the character read after the name: it follows the text */
static unsigned char xdepth;
static unsigned char stoplevel;   /* a level that rd does not pop, or 0 */
static int pushed = -1;            /* a character given back to rd */
static unsigned char bol = 1;
static unsigned char pendmark;
static unsigned owe;               /* newlines the output owes */

static unsigned char* cap;         /* a capture buffer, or 0 for standard output */
static unsigned caplen;
static unsigned capmax;

static unsigned char pool[POOLSIZE];
static unsigned ptop;

static unsigned char mhash[MAXMAC];
static unsigned nmac;

static unsigned char cs[MAXCOND];  /* 1 active, 2 a group was taken, 4 parent inactive, 8 else seen */
static unsigned char ckind[MAXCOND];
static unsigned char cn;

static unsigned char line[LINESIZE];
static char gname[MAXNAME];
static char gpn[MAXPARAM][MAXNAME];
static unsigned char gtext[MAXTEXT];
static unsigned char grec[MACREC];
static unsigned char gold[MACREC];
static unsigned dead;              /* depth of a short-circuited #if operand */
static unsigned char* ep;          /* the #if expression being read */
static unsigned dline;             /* the line a directive began on, for __LINE__ in it */
static unsigned char indir;        /* 1 while a directive is handled: errors and __LINE__ use dline */

#include "../src/cc/list.c"
#include "../src/cc/log.c"

static void fail2(const char* msg, const char* arg);
static void fail(const char* msg);
static void directive(void);
static void directive_line(void);
static unsigned char skipping(void);

/* ---- errors ---- */

static void fail2(const char* msg, const char* arg)
{
    FILE* e;
    char* name;
    unsigned ln;
    unsigned char i;

    name = "cpp";
    ln = 0;
    if (nfiles > 0) {
        name = fs[nfiles - 1].name;
        ln = indir ? dline : fs[nfiles - 1].line;
    }
    for (i = 0; i < nfiles; ++i) {
        fclose(fs[i].f);
    }
    nfiles = 0;
    logbreak();
    e = fopen("/dev/stderr", "w");
    if (e != NULL) {
        fprintf(e, "%s:%u: %s%s\n", name, ln, msg, arg);
        fclose(e);
    }
    exit(1);
}

static void fail(const char* msg)
{
    fail2(msg, "");
}

/* ---- the macro table ---- */

static unsigned char hashname(register const char* s)
{
    register unsigned char h;

    h = 0;
    while (*s != 0) {
        h = (unsigned char)(h * 31 + *s);
        ++s;
    }
    return h;
}

/* mread and mwrite copy len bytes at offset off of macro m's record. */
static void mread(void* to, unsigned m, unsigned off, unsigned len)
{
    if (mm_fetch(to, (unsigned char)(MACBANK + (m >> 8)), (m << 8) + off, len) != 0) {
        fail("cannot use the aux banks");
    }
}

static void mwrite(unsigned m)
{
    if (mm_stash(grec, (unsigned char)(MACBANK + (m >> 8)), m << 8, MACREC) != 0) {
        fail("cannot use the aux banks");
    }
}

static int mfind(const char* name)
{
    char rec[MAXNAME];
    unsigned char h;
    register unsigned char* p;
    register unsigned i;

    h = hashname(name);
    p = mhash;
    while ((p = memchr(p, h, nmac - (unsigned)(p - mhash))) != 0) {
        i = (unsigned)(p - mhash);
        mread(rec, i, 0, MAXNAME);
        if (strcmp(rec, name) == 0) {
            return (int)i;
        }
        ++p;
    }
    return -1;
}

/* mrec reads macro m's record: the parameter count and the text length. */
static void mhead(unsigned m, unsigned char* head)
{
    mread(head, m, MAXNAME, 2);
}

static void mremove(unsigned m)
{
    --nmac;
    if (m != nmac) {
        mread(grec, nmac, 0, MACREC);
        mwrite(m);
        mhash[m] = mhash[nmac];
    }
}

/* ---- reading ---- */

/* fch reads the next character of the current file: a backslash before a
 * newline joins the lines, and the end of a file is -1. */
static int fch(void)
{
    register struct file* in;
    register int c;

    if (fpushed != -2) {
        c = fpushed;
        fpushed = -2;
        return c;
    }
    in = top;
    for (;;) {
        if (in->pos >= in->len) {
            in->len = (unsigned char)fread(in->buf, 1, 128, in->f);
            in->pos = 0;
            if (in->len == 0) {
                return -1;
            }
        }
        c = in->buf[in->pos++];
        if (c == '\\') {
            if (in->pos >= in->len) {
                in->len = (unsigned char)fread(in->buf, 1, 128, in->f);
                in->pos = 0;
            }
            if (in->pos < in->len && in->buf[in->pos] == '\n') {
                ++in->pos;
                ++in->line;
                ++owe;
                continue;
            }
        }
        if (c == '\n') {
            ++in->line;
            LOGLINE(128);
        }
        return c;
    }
}

static void unfch(int c)
{
    fpushed = c;
    if (c == '\n') {
        --top->line;
    }
}

/* rd is the next character: the top macro text if there is one, else the
 * file. A space ends each macro text, and the text stays on the stack until
 * the character after it is read, so a name its last token spells is still
 * known to be expanding. -1 is the end of the main file, and -2 the end of
 * the text at stoplevel. */
static int rd(void)
{
    int c;
    unsigned char t;

    if (pushed >= 0) {
        c = pushed;
        pushed = -1;
        return c;
    }
    while (xdepth > 0) {
        t = (unsigned char)(xdepth - 1);
        if (xpos[t] < xlen[t]) {
            return xbuf[t][xpos[t]++];
        }
        if (!xend[t]) {
            xend[t] = 1;
            return ' ';
        }
        if (xafter[t] >= 0) {
            c = xafter[t];
            xafter[t] = -1;
            return c;
        }
        if (xdepth == stoplevel) {
            return -2;
        }
        --xdepth;
    }
    for (;;) {
        c = fch();
        if (c >= 0) {
            return c;
        }
        if (nfiles == 1) {
            return -1;
        }
        fclose(fs[nfiles - 1].f);
        --nfiles;
        --top;
        pendmark = 1;
        return '\n';
    }
}

static void unrd(int c)
{
    pushed = c;
}

/* ---- writing ---- */

static void outc(int c)
{
    if (cap != 0) {
        if (caplen >= capmax) {
            fail("macro text too long");
        }
        cap[caplen++] = (unsigned char)c;
        return;
    }
    putchar(c);
}

static void newline(void)
{
    outc('\n');
    while (owe > 0) {
        outc('\n');
        --owe;
    }
}

static void mark(void)
{
    struct file* in;

    in = &fs[nfiles - 1];
    printf("#line %u \"%s\"\n", in->line, in->name);
}

static void puts_cap(const char* s)
{
    while (*s != 0) {
        outc(*s);
        ++s;
    }
}

/* ---- a logical line, for directives ---- */

/* readline reads the rest of the line into buf, with comments turned into a
 * space and the newline left out. It stops at the end of the file too. */
static void readline(register unsigned char* buf, unsigned max, unsigned char lit)
{
    register unsigned n;
    register int c;
    int d;
    register int q;

    n = 0;
    q = 0;
    for (;;) {
        c = fch();
        if (c < 0 || c == '\n') {
            break;
        }
        if (q != 0) {
            if (c == '\\') {
                d = fch();
                if (n + 2 >= max) {
                    fail("directive too long");
                }
                buf[n++] = (unsigned char)c;
                if (d >= 0 && d != '\n') {
                    buf[n++] = (unsigned char)d;
                } else if (d == '\n') {
                    fail("missing terminating quote");
                }
                continue;
            }
            if (c == q) {
                q = 0;
            }
        } else if (c == '/') {
            d = fch();
            if (d == '*') {
                c = 0;
                for (;;) {
                    d = fch();
                    if (d < 0) {
                        fail("unterminated comment");
                    }
                    if (d == '\n') {
                        ++owe;
                    }
                    if (c == '*' && d == '/') {
                        break;
                    }
                    c = d;
                }
                c = ' ';
            } else {
                unfch(d);
            }
        } else if (lit && (c == '"' || c == '\'')) {
            q = c;
        }
        if (n + 1 >= max) {
            fail("directive too long");
        }
        buf[n++] = (unsigned char)c;
    }
    buf[n] = 0;
}

/* ---- scanning words in a directive line ---- */

static int isidc(register int c)
{
    return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c == '_' || c >= '0' && c <= '9';
}

static int isid0(register int c)
{
    return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c == '_';
}

static unsigned char* skipsp(unsigned char* p)
{
    while (*p == ' ' || *p == '\t') {
        ++p;
    }
    return p;
}

/* word copies an identifier at p into name and returns the rest. */
static unsigned char* word(register unsigned char* p, char* name, unsigned max)
{
    register unsigned n;

    n = 0;
    while (isidc(*p)) {
        if (n + 1 >= max) {
            fail("name too long");
        }
        name[n++] = (char)*p;
        ++p;
    }
    name[n] = 0;
    return p;
}

/* ---- macro definitions ---- */

static void define(register unsigned char* p)
{
    char name[MAXNAME];
    unsigned char np;
    register unsigned n;
    unsigned char k;
    register unsigned char c;
    unsigned char quote;
    char id[MAXNAME];
    register unsigned char* q;
    int m;

    p = skipsp(p);
    if (!isid0(*p)) {
        fail("expected a macro name");
    }
    p = word(p, name, MAXNAME);
    np = OBJECT;
    if (*p == '(') {
        np = 0;
        ++p;
        p = skipsp(p);
        while (*p != ')') {
            if (!isid0(*p)) {
                fail("bad macro parameter list");
            }
            if (np == MAXPARAM) {
                fail("too many macro parameters");
            }
            p = word(p, gpn[np], MAXNAME);
            ++np;
            p = skipsp(p);
            if (*p == ',') {
                ++p;
                p = skipsp(p);
            } else if (*p != ')') {
                fail("bad macro parameter list");
            }
        }
        ++p;
    }
    p = skipsp(p);
    n = 0;
    quote = 0;
    while (*p != 0) {
        c = *p;
        if (n + 3 >= MAXTEXT) {
            fail("macro text too long");
        }
        if (quote != 0) {
            gtext[n++] = c;
            if (c == '\\' && p[1] != 0) {
                ++p;
                gtext[n++] = *p;
            } else if (c == quote) {
                quote = 0;
            }
            ++p;
            continue;
        }
        if (c == '"' || c == '\'') {
            quote = c;
            gtext[n++] = c;
            ++p;
        } else if (c == ' ' || c == '\t') {
            p = skipsp(p);
            if (*p != 0 && n > 0 && gtext[n - 1] != ' ' && gtext[n - 1] != C_PASTE) {
                gtext[n++] = ' ';
            }
        } else if (c == '#' && p[1] == '#') {
            while (n > 0 && gtext[n - 1] == ' ') {
                --n;
            }
            if (n == 0 || *skipsp(p + 2) == 0) {
                fail("## at the edge of a macro text");
            }
            gtext[n++] = C_PASTE;
            p = skipsp(p + 2);
        } else if (c == '#' && np != OBJECT) {
            q = skipsp(p + 1);
            if (!isid0(*q)) {
                fail("# is not followed by a parameter");
            }
            q = word(q, id, MAXNAME);
            for (k = 0; k < np; ++k) {
                if (strcmp(gpn[k], id) == 0) {
                    break;
                }
            }
            if (k == np) {
                fail("# is not followed by a parameter");
            }
            gtext[n++] = C_STR;
            gtext[n++] = (unsigned char)(k + 1);
            p = q;
        } else if (isid0(c)) {
            q = word(p, id, MAXNAME);
            for (k = 0; k < np && np != OBJECT; ++k) {
                if (strcmp(gpn[k], id) == 0) {
                    break;
                }
            }
            if (np != OBJECT && k < np) {
                gtext[n++] = (unsigned char)(k + 1);
            } else {
                if (n + strlen(id) + 2 >= MAXTEXT) {
                    fail("macro text too long");
                }
                strcpy((char*)gtext + n, id);
                n += strlen(id);
            }
            p = q;
        } else if (c >= '0' && c <= '9') {
            /* a number, so that 1e5 or 0x1F is not read as a name after its digit */
            while (isidc(*p) || *p == '.') {
                if (n + 2 >= MAXTEXT) {
                    fail("macro text too long");
                }
                gtext[n++] = *p;
                ++p;
            }
        } else {
            gtext[n++] = c;
            ++p;
        }
    }
    while (n > 0 && gtext[n - 1] == ' ') {
        --n;
    }
    memset(grec, 0, MACREC);
    strcpy((char*)grec, name);
    grec[MAXNAME] = np;
    grec[MAXNAME + 1] = (unsigned char)n;
    memcpy(grec + MAXNAME + 2, gtext, n);
    m = mfind(name);
    if (m >= 0) {
        mread(gold, (unsigned)m, 0, MACREC);
        if (memcmp(gold, grec, MACREC) != 0) {
            fail2("redefined: ", name);
        }
        return;
    }
    if (nmac == MAXMAC) {
        fail("too many macros");
    }
    mwrite(nmac);
    mhash[nmac] = hashname(name);
    ++nmac;
}

/* ---- scanning and expansion ---- */

static void scan(unsigned char stop);
static unsigned expand_text(unsigned char* s, unsigned n);

/* push puts a text on the macro stack. */
static void pushtext(unsigned char* s, unsigned n, unsigned m)
{
    if (xdepth == MAXX) {
        fail("macros nest too deep");
    }
    memcpy(xbuf[xdepth], s, n);
    xlen[xdepth] = n;
    xpos[xdepth] = 0;
    xmac[xdepth] = m;
    xend[xdepth] = 0;
    xafter[xdepth] = pushed;
    pushed = -1;
    ++xdepth;
}

/* expand_text expands the macros in s, writing the result at pool + ptop,
 * and returns its length. The pool above the result is free again. */
static unsigned expand_text(unsigned char* s, unsigned n)
{
    unsigned char* savecap;
    unsigned savelen;
    unsigned savemax;
    unsigned char savestop;
    int savepushed;
    unsigned char start;
    unsigned len;

    if (n > XSIZE) {
        fail("macro argument too long");
    }
    savecap = cap;
    savelen = caplen;
    savemax = capmax;
    savestop = stoplevel;
    savepushed = pushed;
    pushed = -1;
    cap = pool + ptop;
    caplen = 0;
    capmax = POOLSIZE - ptop;
    start = xdepth;
    pushtext(s, n, NOMAC);
    stoplevel = xdepth;
    scan(xdepth);
    xdepth = start;
    len = caplen;
    stoplevel = savestop;
    pushed = savepushed;
    cap = savecap;
    caplen = savelen;
    capmax = savemax;
    return len;
}

/* argument collection: the text between the parentheses, split at commas that
 * are not nested. Each argument is stored in the pool; its offset and length
 * go to aoff and alen. The count is returned. */
static unsigned char collect(unsigned* aoff, unsigned* alen)
{
    unsigned char n;
    unsigned char level;
    int c;
    int q;
    unsigned start;
    unsigned at;

    n = 0;
    level = 0;
    q = 0;
    start = ptop;
    at = ptop;
    for (;;) {
        c = rd();
        if (c < 0) {
            fail("unterminated macro call");
        }
        if (c == '\n') {
            c = ' ';
            ++owe;
        }
        if (q != 0) {
            if (c == '\\') {
                pool[at++] = (unsigned char)c;
                c = rd();
                if (c < 0) {
                    fail("unterminated macro call");
                }
            } else if (c == q) {
                q = 0;
            }
        } else if (c == '"' || c == '\'') {
            q = c;
        } else if (c == '/') {
            q = rd();
            if (q == '*') {
                c = 0;
                for (;;) {
                    q = rd();
                    if (q < 0) {
                        fail("unterminated comment");
                    }
                    if (q == '\n') {
                        ++owe;
                    }
                    if (c == '*' && q == '/') {
                        break;
                    }
                    c = q;
                }
                c = ' ';
            } else {
                unrd(q);
            }
            q = 0;
        } else if (c == '(') {
            ++level;
        } else if (c == ')') {
            if (level == 0) {
                break;
            }
            --level;
        } else if (c == ',' && level == 0) {
            if (n + 1 >= MAXPARAM) {
                fail("too many macro arguments");
            }
            aoff[n] = start;
            alen[n] = at - start;
            ++n;
            start = at;
            continue;
        }
        if (at + 2 >= POOLSIZE) {
            fail("macro arguments too long");
        }
        pool[at++] = (unsigned char)c;
    }
    aoff[n] = start;
    alen[n] = at - start;
    ++n;
    ptop = at;
    return n;
}

/* trim removes blanks from both ends of the argument text at off. */
static void trim(unsigned* off, unsigned* len)
{
    while (*len > 0 && (pool[*off] == ' ' || pool[*off] == '\t')) {
        ++*off;
        --*len;
    }
    while (*len > 0 && (pool[*off + *len - 1] == ' ' || pool[*off + *len - 1] == '\t')) {
        --*len;
    }
}

/* callmacro expands the function-like macro m, whose name was just read and
 * whose ( has been read. */
static void callmacro(unsigned m, const char* name)
{
    unsigned aoff[MAXPARAM];
    unsigned alen[MAXPARAM];
    unsigned eoff[MAXPARAM];
    unsigned elen[MAXPARAM];
    unsigned char head[2];
    unsigned char* text;
    unsigned char* out;
    unsigned char n;
    unsigned char np;
    unsigned char k;
    unsigned char i;
    unsigned char c;
    unsigned o;
    unsigned save;
    unsigned char raw;
    unsigned char quote;
    unsigned at;
    unsigned len;
    unsigned j;

    save = ptop;
    if (cap != 0) {
        ptop += caplen; /* keep what the text around this call gave so far */
    }
    mhead(m, head);
    if (ptop + head[1] + XSIZE + 64 > POOLSIZE) {
        fail("macros nest too deep");
    }
    text = pool + ptop;
    ptop += head[1];
    out = pool + ptop;
    ptop += XSIZE;
    np = head[0];
    if (head[1] > 0) {
        mread(text, m, MAXNAME + 2, head[1]);
    }
    n = collect(aoff, alen);
    if (np == 0 && n == 1) {
        alen[0] = 0;
        n = 0;
    }
    if (n != np) {
        fail2("wrong number of arguments to macro ", name);
    }
    for (k = 0; k < np; ++k) {
        trim(&aoff[k], &alen[k]);
        eoff[k] = 0xFFFF;
    }
    o = 0;
    for (i = 0; i < head[1]; ++i) {
        c = text[i];
        if (c == C_STR) {
            ++i;
            k = (unsigned char)(text[i] - 1);
            if (o + 2 >= XSIZE) {
                fail("macro expansion too long");
            }
            out[o++] = '"';
            quote = 0;
            for (j = 0; j < alen[k]; ++j) {
                c = pool[aoff[k] + j];
                if (quote == 0 && (c == '"' || c == '\'')) {
                    quote = c;
                    if (c == '"') {
                        if (o + 1 >= XSIZE) {
                            fail("macro expansion too long");
                        }
                        out[o++] = '\\';
                    }
                } else if (quote != 0) {
                    if (c == '"' || c == '\\') {
                        if (o + 1 >= XSIZE) {
                            fail("macro expansion too long");
                        }
                        out[o++] = '\\';
                    }
                    if (c == quote && (j == 0 || pool[aoff[k] + j - 1] != '\\')) {
                        quote = 0;
                    }
                }
                if (o + 2 >= XSIZE) {
                    fail("macro expansion too long");
                }
                out[o++] = c;
            }
            out[o++] = '"';
        } else if (c >= 1 && c <= MAXPARAM) {
            k = (unsigned char)(c - 1);
            raw = 0;
            if (i > 0 && text[i - 1] == C_PASTE) {
                raw = 1;
            }
            if (i + 1 < head[1] && text[i + 1] == C_PASTE) {
                raw = 1;
            }
            if (raw) {
                at = aoff[k];
                len = alen[k];
            } else {
                if (eoff[k] == 0xFFFF) {
                    eoff[k] = ptop;
                    elen[k] = expand_text(pool + aoff[k], alen[k]);
                    ptop += elen[k];
                    trim(&eoff[k], &elen[k]);
                }
                at = eoff[k];
                len = elen[k];
            }
            if (o + len + 1 >= XSIZE) {
                fail("macro expansion too long");
            }
            memcpy(out + o, pool + at, len);
            o += len;
            if (i > 0 && text[i - 1] == C_PASTE && (i + 1 >= head[1] || text[i + 1] != C_PASTE)) {
                out[o++] = ' '; /* a pasted token ends here */
            }
        } else if (c == C_PASTE) {
            ;
        } else {
            if (o + 2 >= XSIZE) {
                fail("macro expansion too long");
            }
            out[o++] = c;
        }
    }
    ptop = save;
    pushtext(out, o, m);
}

/* expanding reports whether macro m is being expanded now. */
static unsigned char expanding(unsigned m)
{
    unsigned char i;

    for (i = 0; i < xdepth; ++i) {
        if (xmac[i] == m) {
            return 1;
        }
    }
    return 0;
}

/* pushmac puts the text of the object-like macro m on the macro stack. */
static void pushmac(unsigned m, unsigned char len)
{
    if (xdepth == MAXX) {
        fail("macros nest too deep");
    }
    if (len > 0) {
        mread(xbuf[xdepth], m, MAXNAME + 2, len);
    }
    xlen[xdepth] = len;
    xpos[xdepth] = 0;
    xmac[xdepth] = m;
    xend[xdepth] = 0;
    xafter[xdepth] = pushed;
    pushed = -1;
    ++xdepth;
}

/* ident handles a name read at the start of a token. */
static void ident(int first)
{
    char name[IDMAX];
    register unsigned n;
    register int c;
    int m;
    unsigned char head[2];
    unsigned char skipped;
    char num[8];

    name[0] = (char)first;
    n = 1;
    for (;;) {
        c = rd();
        if (!isidc(c)) {
            break;
        }
        if (n == IDMAX - 1) {
            /* too long to be a macro: copy the rest as it comes */
            name[n] = 0;
            puts_cap(name);
            outc(c);
            for (;;) {
                c = rd();
                if (!isidc(c)) {
                    break;
                }
                outc(c);
            }
            unrd(c);
            return;
        }
        name[n++] = (char)c;
    }
    name[n] = 0;
    unrd(c);
    if (strcmp(name, "__LINE__") == 0) {
        sprintf(num, "%u", indir ? dline : fs[nfiles - 1].line);
        puts_cap(num);
        return;
    }
    if (strcmp(name, "__FILE__") == 0) {
        outc('"');
        puts_cap(fs[nfiles - 1].name);
        outc('"');
        return;
    }
    if (strcmp(name, "__STDC__") == 0) {
        outc('1');
        return;
    }
    m = -1;
    if (n < MAXNAME) {
        m = mfind(name);
    }
    if (m < 0 || expanding((unsigned)m)) {
        puts_cap(name);
        return;
    }
    mhead((unsigned)m, head);
    if (head[0] == OBJECT) {
        pushmac((unsigned)m, head[1]);
        return;
    }
    /* a function-like macro is a call only when a ( follows */
    skipped = 0;
    for (;;) {
        c = rd();
        if (c == ' ' || c == '\t') {
            skipped = 1;
        } else if (c == '\n') {
            skipped = 1;
            ++owe;
        } else {
            break;
        }
    }
    if (c != '(') {
        puts_cap(name);
        if (skipped) {
            outc(' ');
        }
        unrd(c);
        return;
    }
    callmacro((unsigned)m, name);
}

/* number copies a preprocessing number, which may hold e+ and the like. */
static void number(int first)
{
    register int c;
    register int prev;

    outc(first);
    prev = first;
    for (;;) {
        c = rd();
        if (isidc(c) || c == '.' || (c == '+' || c == '-') && (prev == 'e' || prev == 'E' || prev == 'p' || prev == 'P')) {
            outc(c);
            prev = c;
        } else {
            break;
        }
    }
    unrd(c);
}

/* literal copies a string or character constant. */
static void literal(int quote)
{
    int c;

    outc(quote);
    for (;;) {
        c = rd();
        if (c < 0 || c == '\n') {
            fail("missing terminating quote");
        }
        outc(c);
        if (c == '\\') {
            c = rd();
            if (c < 0) {
                fail("missing terminating quote");
            }
            outc(c);
        } else if (c == quote) {
            return;
        }
    }
}

/* skipcomment is called after /*; the comment becomes one space. */
static void skipcomment(void)
{
    register int c;
    register int d;

    d = 0;
    for (;;) {
        c = rd();
        if (c < 0) {
            fail("unterminated comment");
        }
        if (c == '\n') {
            if (cap == 0) {
                ++owe;
            }
        }
        if (d == '*' && c == '/') {
            break;
        }
        d = c;
    }
    outc(' ');
}

/* scan copies text to the output, expanding macros, until the end of the
 * main file, or, when stop is not 0, until the text at that level is used up. */
static void directive(void)
{
    dline = fs[nfiles - 1].line;
    indir = 1;
    directive_line();
    indir = 0;
}

static void scan(unsigned char stop)
{
    int c;
    int d;

    for (;;) {
        if (pendmark) {
            pendmark = 0;
            if (cap == 0) {
                if (!bol) {
                    newline();
                }
                mark();
                bol = 1;
            }
        }
        c = rd();
        if (c < 0) {
            return;
        }
        if (c == '\n') {
            if (cap != 0) {
                outc(' ');
            } else {
                newline();
            }
            if (xdepth == 0) {
                bol = 1;
            }
            continue;
        }
        if (bol && stop == 0 && xdepth == 0) {
            if (c == ' ' || c == '\t') {
                if (!skipping()) {
                    outc(c);
                }
                continue;
            }
            if (c == '#') {
                directive();
                bol = 1;
                continue;
            }
            if (skipping()) {
                unfch(c);
                readline(line, LINESIZE, 0);
                newline();
                continue;
            }
        }
        if (stop == 0) {
            bol = 0;
        }
        if (isid0(c)) {
            ident(c);
        } else if (c >= '0' && c <= '9') {
            number(c);
        } else if (c == '.') {
            d = rd();
            unrd(d);
            if (d >= '0' && d <= '9') {
                number(c);
            } else {
                outc(c);
            }
        } else if (c == '"' || c == '\'') {
            literal(c);
        } else if (c == '/') {
            d = rd();
            if (d == '*') {
                skipcomment();
            } else {
                unrd(d);
                outc(c);
            }
        } else {
            outc(c);
        }
    }
}

/* ---- #if ---- */

static long ev(unsigned char minp);

static void badif(void)
{
    fail("bad #if expression");
}

static void skipe(void)
{
    while (*ep == ' ' || *ep == '\t') {
        ++ep;
    }
}

static long charval(void)
{
    long v;
    int c;

    ++ep;
    c = *ep;
    if (c == 0 || c == '\'') {
        badif();
    }
    ++ep;
    v = c;
    if (c == '\\') {
        c = *ep;
        ++ep;
        v = c;
        if (c == 'n') {
            v = 10;
        } else if (c == 't') {
            v = 9;
        } else if (c == 'r') {
            v = 13;
        } else if (c == 'a') {
            v = 7;
        } else if (c == 'b') {
            v = 8;
        } else if (c == 'f') {
            v = 12;
        } else if (c == 'v') {
            v = 11;
        } else if (c >= '0' && c <= '7') {
            v = c - '0';
            while (*ep >= '0' && *ep <= '7') {
                v = v * 8 + *ep - '0';
                ++ep;
            }
        } else if (c == 'x') {
            v = 0;
            while (isidc(*ep)) {
                c = *ep;
                if (c >= '0' && c <= '9') {
                    v = v * 16 + c - '0';
                } else if (c >= 'a' && c <= 'f') {
                    v = v * 16 + c - 'a' + 10;
                } else if (c >= 'A' && c <= 'F') {
                    v = v * 16 + c - 'A' + 10;
                } else {
                    badif();
                }
                ++ep;
            }
        }
    }
    if (*ep != '\'') {
        badif();
    }
    ++ep;
    return v;
}

static long numval(void)
{
    long v;
    int c;
    int base;

    v = 0;
    base = 10;
    if (*ep == '0') {
        base = 8;
        if (ep[1] == 'x' || ep[1] == 'X') {
            base = 16;
            ep += 2;
        }
    }
    for (;;) {
        c = *ep;
        if (c >= '0' && c <= '9') {
            c = c - '0';
        } else if (c >= 'a' && c <= 'f') {
            c = c - 'a' + 10;
        } else if (c >= 'A' && c <= 'F') {
            c = c - 'A' + 10;
        } else {
            break;
        }
        if (c >= base) {
            break;
        }
        v = v * base + c;
        ++ep;
    }
    while (*ep == 'u' || *ep == 'U' || *ep == 'l' || *ep == 'L') {
        ++ep;
    }
    if (isidc(*ep)) {
        badif();
    }
    return v;
}

static long unary(void)
{
    long v;

    skipe();
    if (*ep == '(') {
        ++ep;
        v = ev(0);
        skipe();
        if (*ep != ')') {
            badif();
        }
        ++ep;
        return v;
    }
    if (*ep == '!') {
        ++ep;
        return unary() == 0;
    }
    if (*ep == '~') {
        ++ep;
        return ~unary();
    }
    if (*ep == '-') {
        ++ep;
        return -unary();
    }
    if (*ep == '+') {
        ++ep;
        return unary();
    }
    if (*ep >= '0' && *ep <= '9') {
        return numval();
    }
    if (*ep == '\'') {
        return charval();
    }
    if (isid0(*ep)) {
        while (isidc(*ep)) {
            ++ep;
        }
        return 0;
    }
    badif();
    return 0;
}

/* binop reads an operator at ep and returns its precedence, or 0; op gets
 * its code and len its length. */
static unsigned char binop(unsigned char* op, unsigned char* len)
{
    unsigned char a;
    unsigned char b;

    skipe();
    a = ep[0];
    b = a == 0 ? 0 : ep[1];
    *len = 1;
    *op = a;
    if (a == '|' && b == '|') {
        *len = 2;
        *op = 'o';
        return 1;
    }
    if (a == '&' && b == '&') {
        *len = 2;
        *op = 'a';
        return 2;
    }
    if (a == '|') {
        return 3;
    }
    if (a == '^') {
        return 4;
    }
    if (a == '&') {
        return 5;
    }
    if (a == '=' && b == '=') {
        *len = 2;
        *op = 'e';
        return 6;
    }
    if (a == '!' && b == '=') {
        *len = 2;
        *op = 'n';
        return 6;
    }
    if (a == '<' && b == '<') {
        *len = 2;
        *op = 'l';
        return 8;
    }
    if (a == '>' && b == '>') {
        *len = 2;
        *op = 'r';
        return 8;
    }
    if (a == '<' && b == '=') {
        *len = 2;
        *op = 'L';
        return 7;
    }
    if (a == '>' && b == '=') {
        *len = 2;
        *op = 'G';
        return 7;
    }
    if (a == '<' || a == '>') {
        return 7;
    }
    if (a == '+' || a == '-') {
        return 9;
    }
    if (a == '*' || a == '/' || a == '%') {
        return 10;
    }
    return 0;
}

static long apply(unsigned char op, long l, long r)
{
    if (op == '|') {
        return l | r;
    }
    if (op == '^') {
        return l ^ r;
    }
    if (op == '&') {
        return l & r;
    }
    if (op == 'e') {
        return l == r;
    }
    if (op == 'n') {
        return l != r;
    }
    if (op == '<') {
        return l < r;
    }
    if (op == '>') {
        return l > r;
    }
    if (op == 'L') {
        return l <= r;
    }
    if (op == 'G') {
        return l >= r;
    }
    if (op == 'l') {
        return l << r;
    }
    if (op == 'r') {
        return l >> r;
    }
    if (op == '+') {
        return l + r;
    }
    if (op == '-') {
        return l - r;
    }
    if (op == '*') {
        return l * r;
    }
    if (r == 0) {
        if (dead == 0) {
            fail("division by zero in #if");
        }
        return 0;
    }
    if (op == '/') {
        return l / r;
    }
    return l % r;
}

/* ev reads an expression whose binary operators bind at least as tightly as
 * minp; minp 0 also takes ?: . */
static long ev(unsigned char minp)
{
    long l;
    long r;
    long t;
    unsigned char op;
    unsigned char len;
    unsigned char p;

    l = unary();
    for (;;) {
        p = binop(&op, &len);
        if (p == 0 || p < minp || p == 0) {
            break;
        }
        ep += len;
        if (op == 'a') {
            if (l == 0) {
                ++dead;
            }
            r = ev((unsigned char)(p + 1));
            if (l == 0) {
                --dead;
            }
            l = l != 0 && r != 0;
        } else if (op == 'o') {
            if (l != 0) {
                ++dead;
            }
            r = ev((unsigned char)(p + 1));
            if (l != 0) {
                --dead;
            }
            l = l != 0 || r != 0;
        } else {
            r = ev((unsigned char)(p + 1));
            l = apply(op, l, r);
        }
    }
    if (minp == 0) {
        skipe();
        if (*ep == '?') {
            ++ep;
            if (l == 0) {
                ++dead;
            }
            t = ev(0);
            if (l == 0) {
                --dead;
            }
            skipe();
            if (*ep != ':') {
                badif();
            }
            ++ep;
            if (l != 0) {
                ++dead;
            }
            r = ev(0);
            if (l != 0) {
                --dead;
            }
            l = l != 0 ? t : r;
        }
    }
    return l;
}

/* evalif evaluates the text of an #if or #elif line. */
static unsigned char evalif(unsigned char* p)
{
    unsigned char* t;
    unsigned char* e;
    unsigned char* s;
    char name[MAXNAME];
    unsigned char paren;
    unsigned n;
    unsigned len;
    unsigned save;
    long v;
    int c;
    unsigned char quote;

    save = ptop;
    t = pool + ptop;
    n = 0;
    quote = 0;
    /* defined NAME and defined ( NAME ) become 1 or 0 before the macros go */
    while (*p != 0) {
        if (n + 8 >= POOLSIZE - ptop) {
            fail("#if line too long");
        }
        c = *p;
        if (quote != 0) {
            t[n++] = (unsigned char)c;
            if (c == '\\' && p[1] != 0) {
                ++p;
                t[n++] = *p;
            } else if (c == quote) {
                quote = 0;
            }
            ++p;
        } else if (c == '"' || c == '\'') {
            quote = (unsigned char)c;
            t[n++] = (unsigned char)c;
            ++p;
        } else if (isid0(c)) {
            e = word(p, name, MAXNAME);
            if (strcmp(name, "defined") == 0) {
                s = skipsp(e);
                paren = 0;
                if (*s == '(') {
                    paren = 1;
                    s = skipsp(s + 1);
                }
                if (!isid0(*s)) {
                    fail("defined needs a name");
                }
                s = word(s, name, MAXNAME);
                if (paren) {
                    s = skipsp(s);
                    if (*s != ')') {
                        fail("defined ( needs a )");
                    }
                    ++s;
                }
                t[n++] = mfind(name) >= 0 ? '1' : '0';
                p = s;
            } else {
                len = (unsigned)(e - p);
                memcpy(t + n, p, len);
                n += len;
                p = e;
            }
        } else if (c >= '0' && c <= '9') {
            while (isidc(*p)) {
                t[n++] = *p;
                ++p;
            }
        } else {
            t[n++] = (unsigned char)c;
            ++p;
        }
    }
    ptop += n;
    len = expand_text(t, n);
    pool[ptop + len] = 0;
    ep = pool + ptop;
    dead = 0;
    v = ev(0);
    skipe();
    if (*ep != 0) {
        badif();
    }
    ptop = save;
    return v != 0;
}

/* ---- directives ---- */

static unsigned char skipping(void)
{
    return cn > 0 && (cs[cn - 1] & 1) == 0;
}

/* directive_line handles a directive; directive wraps it so that an error or
 * __LINE__ names the line the directive began on, not the one after it. */
static void directive_line(void)
{
    char dname[16];
    unsigned char* p;
    unsigned char* q;
    unsigned long v;
    unsigned char yes;
    unsigned char act;
    struct file* in;
    char path[MAXPATH];
    FILE* f;
    unsigned char i;
    unsigned char slash;
    unsigned char endq;
    unsigned char stamp[4];
    unsigned save;
    int m;

    readline(line, LINESIZE, 1);
    p = skipsp(line);
    if (*p == 0) {
        newline();
        return;
    }
    if (!isid0(*p)) {
        if (skipping()) {
            newline();
            return;
        }
        fail("bad directive");
    }
    p = word(p, dname, 16);
    p = skipsp(p);
    if (strcmp(dname, "ifdef") == 0 || strcmp(dname, "ifndef") == 0 || strcmp(dname, "if") == 0) {
        if (cn == MAXCOND) {
            fail("conditionals nest too deep");
        }
        ckind[cn] = (unsigned char)dname[2];
        if (skipping()) {
            cs[cn++] = 4;
        } else {
            if (dname[2] == 0) {
                yes = evalif(p);
            } else {
                if (!isid0(*p)) {
                    fail("expected a name");
                }
                word(p, gname, MAXNAME);
                yes = mfind(gname) >= 0;
                if (dname[2] == 'n') {
                    yes = !yes;
                }
            }
            cs[cn++] = yes ? 3 : 0;
        }
        newline();
        return;
    }
    if (strcmp(dname, "elif") == 0 || strcmp(dname, "else") == 0 || strcmp(dname, "endif") == 0) {
        if (cn == 0) {
            fail2("unmatched #", dname);
        }
        act = cs[cn - 1];
        if (dname[1] == 'n') {
            --cn;
        } else if (dname[2] == 's') {
            if (act & 8) {
                fail("#else after #else");
            }
            if ((act & 4) == 0) {
                if (act & 2) {
                    act = (unsigned char)((act | 8) & ~1);
                } else {
                    act = 11;
                }
            } else {
                act = (unsigned char)(act | 8);
            }
            cs[cn - 1] = act;
        } else {
            if (act & 8) {
                fail("#elif after #else");
            }
            if ((act & 4) == 0) {
                if (act & 2) {
                    act = (unsigned char)(act & ~1);
                } else {
                    yes = evalif(p);
                    act = yes ? 3 : 0;
                }
                cs[cn - 1] = act;
            }
        }
        newline();
        return;
    }
    if (skipping()) {
        newline();
        return;
    }
    if (strcmp(dname, "define") == 0) {
        define(p);
        newline();
    } else if (strcmp(dname, "undef") == 0) {
        if (!isid0(*p)) {
            fail("expected a name");
        }
        word(p, gname, MAXNAME);
        m = mfind(gname);
        if (m >= 0) {
            mremove((unsigned)m);
        }
        newline();
    } else if (strcmp(dname, "include") == 0) {
        if (*p == '<') {
            printf("#include %s\n", (char*)p);
            while (owe > 0) {
                putchar('\n');
                --owe;
            }
            endq = '>';
        } else if (*p == '"') {
            endq = '"';
        } else {
            fail("expected \"name\" or <name>");
        }
        ++p;
        q = p;
        while (*q != 0 && *q != endq) {
            ++q;
        }
        if (*q != endq) {
            fail("missing terminating quote");
        }
        *q = 0;
        in = &fs[nfiles - 1];
        i = (unsigned char)strlen((char*)p);
        if (i + strlen(in->dir) + sizeof(SYSDIR) + 2 >= MAXPATH) {
            fail("include path too long");
        }
        strcpy(path, endq == '>' ? SYSDIR : *p == '/' ? "" : in->dir);
        strcat(path, (char*)p);
        note(path);
        if (endq == '"' && i > 4 && strcmp((char*)p + i - 4, ".asm") == 0) {
            if (six_stat(path, stamp) != 0) {
                fail2("cannot open ", (char*)p);
            }
            i = (unsigned char)strlen(fs[0].dir);
            printf("#include \"%s\"\n", memcmp(path, fs[0].dir, i) == 0 ? path + i : path);
            while (owe > 0) {
                putchar('\n');
                --owe;
            }
            return;
        }
        if (endq == '>') {
            strcpy(path + strlen(path) - 1, "asm");
            if (six_stat(path, stamp) == 0) {
                note(path); /* mcc has it included */
            }
            strcpy(path + strlen(path) - 3, "def");
            if (six_stat(path, stamp) != 0) {
                return; /* a header with no macros */
            }
            note(path);
            p = (unsigned char*)path;
        } else {
            newline();
        }
        if (nfiles == MAXFILES) {
            fail("includes nest too deep");
        }
        f = fopen(path, "r");
        if (f == NULL) {
            fail2("cannot open ", (char*)p);
        }
        in = &fs[nfiles];
        in->f = f;
        strcpy(in->name, (char*)p);
        strcpy(in->dir, path);
        slash = 0;
        for (i = 0; in->dir[i] != 0; ++i) {
            if (in->dir[i] == '/') {
                slash = (unsigned char)(i + 1);
            }
        }
        in->dir[slash] = 0;
        in->pos = 0;
        in->len = 0;
        in->line = 1;
        ++nfiles;
        ++top;
        mark();
        bol = 1;
    } else if (strcmp(dname, "line") == 0) {
        save = ptop;
        v = strlen((char*)p);
        if (ptop + 2 * v + 8 > POOLSIZE) {
            fail("#line too long");
        }
        memcpy(pool + ptop, p, v);
        ptop += v;
        v = expand_text(pool + save, v);
        pool[ptop + v] = 0;
        p = skipsp(pool + ptop);
        v = 0;
        if (*p < '0' || *p > '9') {
            fail("#line needs a number");
        }
        while (*p >= '0' && *p <= '9') {
            v = v * 10 + *p - '0';
            ++p;
        }
        p = skipsp(p);
        in = &fs[nfiles - 1];
        if (*p == '"') {
            ++p;
            q = p;
            while (*q != 0 && *q != '"') {
                ++q;
            }
            *q = 0;
            if (q - p >= MAXPATH) {
                fail("#line name too long");
            }
            strcpy(in->name, (char*)p);
        }
        ptop = save;
        in->line = (unsigned)v;
        owe = 0;
        mark();
    } else if (strcmp(dname, "error") == 0) {
        fail2("#error ", (char*)p);
    } else if (strcmp(dname, "pragma") == 0) {
        word(p, dname, 16);
        if (strcmp(dname, "paged") == 0 || strcmp(dname, "resident") == 0) {
            printf("#pragma %s", dname);        /* these are for mcc (ADR 0131) */
        }
        newline();
    } else {
        fail2("unknown directive: #", dname);
    }
}

int main(int argc, char* argv[])
{
    char* src;
    unsigned char i;
    unsigned char slash;
    struct file* in;

    unsigned char list = 0;

    for (i = 1; i + 1 < argc; ++i) {
        if (strcmp(argv[i], "-d") == 0) {
            list = 1;
        } else if (strcmp(argv[i], "-p") == 0) {
            ++i;
            logplace = argv[i];
        } else {
            break;
        }
    }
    if (i + 1 != argc) {
        puts("usage: cpp [-d] [-p place] file.c");
        return 1;
    }
    src = argv[i];
    if (strlen(src) >= MAXPATH) {
        puts("cpp: the path is too long");
        return 1;
    }
    in = &fs[0];
    in->f = fopen(src, "r");
    if (in->f == NULL) {
        printf("cpp: cannot open %s\n", src);
        return 1;
    }
    if (list) {
        startlist(src, 2);
    }
    logstart("cpp", src);
    slash = 0;
    for (i = 0; src[i] != 0; ++i) {
        if (src[i] == '/') {
            slash = (unsigned char)(i + 1);
        }
    }
    strcpy(in->name, src + slash);
    memcpy(in->dir, src, slash);
    in->dir[slash] = 0;
    in->pos = 0;
    in->len = 0;
    in->line = 1;
    nfiles = 1;
    top = fs;
    mark();
    scan(0);
    if (cn > 0) {
        i = ckind[cn - 1];
        fail2("unterminated #", i == 'd' ? "ifdef" : i == 'n' ? "ifndef" : "if");
    }
    fclose(in->f);
    note(".");
    logend(loglines, "lines");
    return 0;
}
