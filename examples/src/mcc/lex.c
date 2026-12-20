/* lex.c: characters, tokens, comments, #include and #define (ADR 0086, 0090).
 *
 * The source is read in 128-byte blocks, never whole. #include <name.h>
 * reads /lib/mcc/name.h and remembers that /lib/mcc/name.asm is to be
 * included once in the output; #include "name.h" reads name.h from the
 * source's directory. An object-like #define keeps its text in aux bank 2;
 * using the name pushes that text onto a small stack that getch reads before
 * the file, so a macro may name other macros but never itself. */

#define T_EOF    0
#define T_NUM    256
#define T_STR    257
#define T_ID     258
#define T_INT    259
#define T_CHAR   260
#define T_VOID   261
#define T_RETURN 262
#define T_ELL    263
#define T_UNSUP  264
#define T_IF     265
#define T_ELSE   266
#define T_EQ     267
#define T_NE     268
#define T_LE     269
#define T_GE     270
#define T_ANDAND 271
#define T_OROR   272
#define T_SHL    273
#define T_SHR    274
#define T_INC    275
#define T_DEC    276
#define T_PLUSEQ 277 /* += -= *= /= %= &= |= ^= are 277..284, in that order */
#define T_SHLEQ  285
#define T_SHREQ  286
#define T_WHILE  287
#define T_DO     288
#define T_FOR    289
#define T_BREAK  290
#define T_CONTINUE 291
#define T_SWITCH 292
#define T_CASE   293
#define T_DEFAULT 294
#define T_SIZEOF 295
#define T_UNSIGNED 296
#define T_SIGNED 297
#define T_SHORT  298
#define T_LONG   299
#define T_STRUCT 300
#define T_UNION  301
#define T_ENUM   302
#define T_TYPEDEF 303
#define T_STATIC 304
#define T_EXTERN 305
#define T_QUAL   306 /* const, volatile, register, auto: accepted and ignored */
#define T_GOTO   307
#define T_ARROW  308

#define IBLOCK   128
#define MAXDEPTH 2
#define MAXLIBS  6
#define LIBDIR   "/lib/mcc/"

struct infile {
    FILE* f;
    char name[MAXPATH];
    unsigned char buf[IBLOCK];
    unsigned char pos;
    unsigned char len;
    unsigned line;
};

static struct infile ins[MAXDEPTH];
static unsigned char depth;
static int pushed = -1;
static unsigned char bol = 1;
static unsigned char sawend;
static char srcdir[MAXPATH];

#define MAXMACROS 112
#define MACBANK   2
#define MACTEXT   120 /* the longest macro text */
#define MAXMEXP   6   /* macros expanding inside one another */
#define MACBUF    16

static unsigned doff[MAXMACROS];      /* the text's offset in bank 2 */
static unsigned char dlen[MAXMACROS];
static unsigned char ndefs;
static unsigned dtop = MACORG;        /* the next free bank 2 offset for macro text */

static unsigned char xmac[MAXMEXP];   /* the macro each level expands */
static unsigned xoff[MAXMEXP];        /* the next text byte in bank 2 */
static unsigned char xleft[MAXMEXP];  /* text bytes not yet fetched */
static unsigned char xbuf[MAXMEXP][MACBUF];
static unsigned char xpos[MAXMEXP];
static unsigned char xn[MAXMEXP];
static unsigned char xended[MAXMEXP]; /* the space after the text was given */
static int xafter[MAXMEXP];           /* the character read after the name, or -1 */
static unsigned char mdepth;

static char libs[MAXLIBS][MAXNAME];
static unsigned char nlibs;
static unsigned nstr;

static int tok;
static unsigned tokval;
static unsigned long tokl;       /* a number's whole value */
static unsigned char toktype;    /* a number's type: a TY_ handle (types.c) */
static unsigned tokoff;          /* a string's offset in the pool, and its length with the NUL */
static unsigned toklen;
static char tokname[MAXNAME];
static unsigned errline = 1;

static const char* const unsup[] = {
    "float", "double", 0
};

static const char* const kwname[] = {
    "int", "char", "void", "return", "if", "else", "while", "do", "for",
    "break", "continue", "switch", "case", "default", "sizeof", "unsigned",
    "signed", "short", "long", "struct", "union", "enum", "typedef", "static",
    "extern", "const", "volatile", "register", "auto", "goto", 0
};

static const int kwtok[] = {
    T_INT, T_CHAR, T_VOID, T_RETURN, T_IF, T_ELSE, T_WHILE, T_DO, T_FOR,
    T_BREAK, T_CONTINUE, T_SWITCH, T_CASE, T_DEFAULT, T_SIZEOF, T_UNSIGNED,
    T_SIGNED, T_SHORT, T_LONG, T_STRUCT, T_UNION, T_ENUM, T_TYPEDEF, T_STATIC,
    T_EXTERN, T_QUAL, T_QUAL, T_QUAL, T_QUAL, T_GOTO
};

/* The compound assignment operators, in the order of T_PLUSEQ. */
static const char cops[] = "+-*/%&|^";

static void next(void);

static int getch(void)
{
    struct infile* in;
    int c;
    unsigned char i;
    unsigned char n;

    if (pushed >= 0) {
        c = pushed;
        pushed = -1;
        if (c == '\n') {
            ++ins[depth - 1].line;
        }
        return c;
    }
    /* Macro text first. A space ends each expansion, and the level stays on
     * the stack until the character after it is read, so the name a macro's
     * last token spells is still known to be expanding. */
    while (mdepth > 0) {
        i = (unsigned char)(mdepth - 1);
        if (xpos[i] < xn[i]) {
            return xbuf[i][xpos[i]++];
        }
        if (xleft[i] > 0) {
            n = xleft[i] > MACBUF ? MACBUF : xleft[i];
            if (mm_fetch(xbuf[i], MACBANK, xoff[i], n) != 0) {
                fail("cannot use aux bank 2");
            }
            xoff[i] += n;
            xleft[i] = (unsigned char)(xleft[i] - n);
            xn[i] = n;
            xpos[i] = 0;
            continue;
        }
        if (!xended[i]) {
            xended[i] = 1;
            return ' ';
        }
        if (xafter[i] >= 0) {
            c = xafter[i];
            xafter[i] = -1;
            if (c == '\n') {
                ++ins[depth - 1].line;
            }
            return c;
        }
        --mdepth;
    }
    in = &ins[depth - 1];
    if (in->pos >= in->len) {
        if (sawend) {
            return -1;
        }
        in->len = (unsigned char)fread(in->buf, 1, IBLOCK, in->f);
        in->pos = 0;
        if (in->len == 0) {
            fclose(in->f);
            if (depth == 1) {
                sawend = 1;
                return -1;
            }
            --depth;
            return ' ';
        }
    }
    c = in->buf[in->pos++];
    if (c == '\n') {
        ++in->line;
    }
    return c;
}

static void ungetch(int c)
{
    if (c == '\n') {
        --ins[depth - 1].line;
    }
    pushed = c;
}

static void add_lib(const char* base)
{
    unsigned char i;
    for (i = 0; i < nlibs; ++i) {
        if (strcmp(libs[i], base) == 0) {
            return;
        }
    }
    if (nlibs == MAXLIBS) {
        fail("too many libraries");
    }
    strcpy(libs[nlibs++], base);
}

static int findmacro(const char* name)
{
    unsigned char i;

    for (i = 0; i < ndefs; ++i) {
        if (strcmp(DNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

static int isidch(int c)
{
    return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_';
}

/* macroname reads the name after #define or #undef into name and returns the
 * character after it. */
static int macroname(char* name)
{
    unsigned char n = 0;
    int c;

    do {
        c = getch();
    } while (c == ' ' || c == '\t');
    if (!isidch(c) || (c >= '0' && c <= '9')) {
        fail("bad macro name");
    }
    while (isidch(c)) {
        if (n >= MAXNAME - 1) {
            fail("name too long");
        }
        name[n++] = (char)c;
        c = getch();
    }
    name[n] = 0;
    return c;
}

/* define reads the rest of a #define line: the text, with comments made
 * spaces and the spaces around it dropped. */
static unsigned char mtext[MACTEXT]; /* a macro's text while it is read */

static void define(void)
{
    char name[MAXNAME];
    unsigned char chunk[16];
    unsigned char n = 0;
    unsigned char len;
    unsigned char j;
    unsigned k;
    int c;
    int q;
    int m;

    c = macroname(name);
    if (c == '(') {
        fail("unsupported: function-like macro");
    }
    for (;;) {
        if (c < 0 || c == '\n') {
            break;
        }
        if (c == '/') {
            q = getch();
            if (q == '*') {
                for (;;) {
                    c = getch();
                    if (c < 0) {
                        fail("unterminated comment");
                    }
                    if (c == '*') {
                        c = getch();
                        if (c == '/') {
                            break;
                        }
                        ungetch(c);
                    }
                }
                c = ' ';
            } else {
                ungetch(q);
            }
        }
        if ((c == ' ' || c == '\t') && (n == 0 || mtext[n - 1] == ' ')) {
            c = getch();
            continue;
        }
        if (n >= MACTEXT - 1) {
            fail("macro text too long");
        }
        mtext[n++] = (unsigned char)(c == '\t' ? ' ' : c);
        if (c == '"' || c == '\'') {
            q = c;
            for (;;) {
                c = getch();
                if (c < 0 || c == '\n') {
                    fail("unterminated literal");
                }
                if (n >= MACTEXT - 1) {
                    fail("macro text too long");
                }
                mtext[n++] = (unsigned char)c;
                if (c == '\\') {
                    c = getch();
                    mtext[n++] = (unsigned char)c;
                } else if (c == q) {
                    break;
                }
            }
        }
        c = getch();
    }
    while (n > 0 && mtext[n - 1] == ' ') {
        --n;
    }
    bol = 1;
    m = findmacro(name);
    if (m >= 0) {
        if (dlen[m] != n) {
            fail2("redefined: ", name);
        }
        for (k = 0; k < n; k += 16) {
            len = n - k < 16 ? n - k : 16;
            if (mm_fetch(chunk, MACBANK, doff[m] + k, len) != 0) {
                fail("cannot use aux bank 2");
            }
            for (j = 0; j < len; ++j) {
                if (chunk[j] != mtext[k + j]) {
                    fail2("redefined: ", name);
                }
            }
        }
        return;
    }
    if (ndefs == MAXMACROS) {
        fail("too many macros");
    }
    if (dtop + n > NM_TEXT) {
        fail("macro text does not fit in bank 2");
    }
    if (n > 0 && mm_stash(mtext, MACBANK, dtop, n) != 0) {
        fail("cannot use aux bank 2");
    }
    SETDNAME(ndefs, name);
    doff[ndefs] = dtop;
    dlen[ndefs] = n;
    ++ndefs;
    dtop += n;
}

static void undef(void)
{
    char name[MAXNAME];
    int c;
    int m;

    c = macroname(name);
    while (c >= 0 && c != '\n') {
        c = getch();
    }
    bol = 1;
    m = findmacro(name);
    if (m >= 0) {
        --ndefs;
        SETDNAME(m, DNAME(ndefs));
        doff[m] = doff[ndefs];
        dlen[m] = dlen[ndefs];
    }
}

/* expand starts reading macro m's text, unless m is already expanding, and
 * returns whether it did. */
static int expand(int m)
{
    unsigned char i;

    for (i = 0; i < mdepth; ++i) {
        if (xmac[i] == m) {
            return 0;
        }
    }
    if (mdepth == MAXMEXP) {
        fail("macros nested too deep");
    }
    xmac[mdepth] = (unsigned char)m;
    xoff[mdepth] = doff[m];
    xleft[mdepth] = dlen[m];
    xpos[mdepth] = 0;
    xn[mdepth] = 0;
    xended[mdepth] = 0;
    xafter[mdepth] = pushed; /* the lookahead that ended the name comes after the text */
    pushed = -1;
    ++mdepth;
    return 1;
}

/* directive reads a line that began with '#': #include, #define or #undef. */
static void directive(void)
{
    char word[12];
    char name[MAXPATH];
    char path[2 * MAXPATH];
    unsigned char n;
    int c;
    int close;
    struct infile* in;

    errline = ins[depth - 1].line;
    do {
        c = getch();
    } while (c == ' ' || c == '\t');
    n = 0;
    while (c >= 'a' && c <= 'z' && n < sizeof(word) - 1) {
        word[n++] = (char)c;
        c = getch();
    }
    word[n] = 0;
    if (strcmp(word, "define") == 0) {
        ungetch(c);
        define();
        return;
    }
    if (strcmp(word, "undef") == 0) {
        ungetch(c);
        undef();
        return;
    }
    if (strcmp(word, "include") != 0) {
        fail2("unsupported: #", word);
    }
    while (c == ' ' || c == '\t') {
        c = getch();
    }
    if (c == '<') {
        close = '>';
    } else if (c == '"') {
        close = '"';
    } else {
        fail("bad #include");
    }
    n = 0;
    for (;;) {
        c = getch();
        if (c == close) {
            break;
        }
        if (c < 0 || c == '\n' || n >= MAXPATH - 1) {
            fail("bad #include");
        }
        name[n++] = (char)c;
    }
    name[n] = 0;
    do {
        c = getch();
    } while (c >= 0 && c != '\n');
    bol = 1;
    if (depth >= MAXDEPTH) {
        fail("#include nested too deep");
    }
    if (close == '>') {
        strcpy(path, LIBDIR);
        strcat(path, name);
    } else {
        strcpy(path, srcdir);
        strcat(path, name);
    }
    in = &ins[depth];
    in->f = fopen(path, "r");
    if (in->f == NULL) {
        path[0] = (char)(close == '>' ? '<' : '"');
        strcpy(path + 1, name);
        path[n + 1] = (char)close;
        path[n + 2] = 0;
        fail2("cannot open ", path);
    }
    strcpy(in->name, name);
    in->pos = 0;
    in->len = 0;
    in->line = 1;
    ++depth;
    if (close == '>') {
        if (n < 3 || name[n - 2] != '.' || name[n - 1] != 'h') {
            fail2("not a header: ", name);
        }
        name[n - 2] = 0;
        add_lib(name);
    }
}

static int hexval(int c)
{
    if (c >= '0' && c <= '9') {
        return c - '0';
    }
    if (c >= 'a' && c <= 'f') {
        return c - 'a' + 10;
    }
    if (c >= 'A' && c <= 'F') {
        return c - 'A' + 10;
    }
    return -1;
}

/* escape reads what follows a backslash: the C89 escapes, \ooo and \xhh. */
static int escape(void)
{
    int c = getch();
    int v = 0;
    unsigned char n = 0;

    switch (c) {
    case 'n': return '\n';
    case 't': return '\t';
    case 'r': return '\r';
    case 'a': return 7;
    case 'b': return 8;
    case 'f': return 12;
    case 'v': return 11;
    case '\\':
    case '\'':
    case '"':
    case '?':
        return c;
    }
    if (c >= '0' && c <= '7') {
        while (n < 3 && c >= '0' && c <= '7') {
            v = v * 8 + (c - '0');
            ++n;
            c = getch();
        }
        ungetch(c);
        return v & 0xFF;
    }
    if (c == 'x') {
        c = getch();
        while (hexval(c) >= 0) {
            v = ((v << 4) | hexval(c)) & 0xFF;
            ++n;
            c = getch();
        }
        ungetch(c);
        if (n == 0) {
            fail("bad escape");
        }
        return v;
    }
    fail("unknown escape");
    return 0;
}

static void ident(int c)
{
    unsigned char n = 0;
    unsigned char i;

    while ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_') {
        if (n >= MAXNAME - 1) {
            fail("name too long");
        }
        tokname[n++] = (char)c;
        c = getch();
    }
    ungetch(c);
    tokname[n] = 0;
    i = (unsigned char)findmacro(tokname);
    if (i != 0xFF && expand(i)) {
        next();
        return;
    }
    tok = T_ID;
    for (i = 0; kwname[i] != 0; ++i) {
        if (strcmp(tokname, kwname[i]) == 0) {
            tok = kwtok[i];
            return;
        }
    }
    for (i = 0; unsup[i] != 0; ++i) {
        if (strcmp(tokname, unsup[i]) == 0) {
            tok = T_UNSUP;
            break;
        }
    }
}

/* number reads a decimal, octal (leading 0) or 0x number and its u and l
 * suffixes, typed as C89 says: a decimal one is the first of int, long and
 * unsigned long that holds it; an octal or hex one may also be unsigned, and
 * a suffix limits the choice (ADR 0090). */
static void number(int c)
{
    unsigned long v = 0;
    unsigned char hex = 0;
    unsigned char oct = 0;
    int d;
    unsigned char u = 0;
    unsigned char l = 0;

    tok = T_NUM;
    if (c == '0') {
        d = getch();
        if (d == 'x' || d == 'X') {
            hex = 1;
            c = getch();
        } else {
            oct = 1;
            c = d;
        }
    }
    for (;;) {
        if (c >= '0' && c <= (oct ? '7' : '9')) {
            d = c - '0';
        } else if (hex && c >= 'a' && c <= 'f') {
            d = c - 'a' + 10;
        } else if (hex && c >= 'A' && c <= 'F') {
            d = c - 'A' + 10;
        } else {
            break;
        }
        v = hex ? (v << 4) | (unsigned long)d : oct ? (v << 3) | (unsigned long)d : v * 10 + (unsigned long)d;
        c = getch();
    }
    while (c == 'u' || c == 'U' || c == 'l' || c == 'L') {
        if (c == 'u' || c == 'U') {
            u = 1;
        } else {
            l = 1;
        }
        c = getch();
    }
    ungetch(c);
    tokl = v;
    tokval = (unsigned)v;
    if (!l && !u && v <= 0x7FFFUL) {
        toktype = TY_INT;
    } else if (!l && (u || hex || oct) && v <= 0xFFFFUL) {
        toktype = TY_UINT;
    } else if (!u && v <= 0x7FFFFFFFUL) {
        toktype = TY_LONG;
    } else {
        toktype = TY_ULONG;
    }
}

static void string(void)
{
    int c;

    tok = T_STR;
    tokval = nstr++;
    tokoff = (unsigned)poollen;
    for (;;) {
        c = getch();
        if (c == '"') {
            break;
        }
        if (c < 0 || c == '\n') {
            fail("unterminated string");
        }
        if (c == '\\') {
            c = escape();
        }
        pool_put((unsigned char)c);
    }
    pool_put(0);
    toklen = (unsigned)poollen - tokoff;
}

/* next reads the next token into tok, tokval and tokname. */
static void next(void)
{
    int c;
    int d;

    for (;;) {
        c = getch();
        if (c == '\n') {
            bol = 1;
            continue;
        }
        if (c == ' ' || c == '\t' || c == '\r') {
            continue;
        }
        if (c == '#' && bol) {
            directive();
            continue;
        }
        bol = 0;
        if (c == '/') {
            d = getch();
            if (d == '*') {
                errline = ins[depth - 1].line;
                for (;;) {
                    c = getch();
                    if (c < 0) {
                        fail("unterminated comment");
                    }
                    if (c == '*') {
                        d = getch();
                        if (d == '/') {
                            break;
                        }
                        ungetch(d);
                    }
                }
                continue;
            }
            ungetch(d);
        }
        break;
    }
    errline = ins[depth - 1].line;
    if (c < 0) {
        tok = T_EOF;
    } else if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_') {
        ident(c);
    } else if (c >= '0' && c <= '9') {
        number(c);
    } else if (c == '"') {
        string();
    } else if (c == '\'') {
        tok = T_NUM;
        d = getch();
        if (d == '\\') {
            d = escape();
        }
        tokval = (unsigned)d;
        tokl = (unsigned long)d;
        toktype = TY_INT;
        if (getch() != '\'') {
            fail("bad character literal");
        }
    } else if (c == '.') {
        d = getch();
        if (d == '.') {
            if (getch() != '.') {
                fail("unexpected '..'");
            }
            tok = T_ELL;
        } else {
            ungetch(d);
            tok = '.';
        }
    } else {
        tok = c;
        d = getch();
        if (d == '=' && (c == '=' || c == '!' || c == '<' || c == '>')) {
            tok = c == '=' ? T_EQ : c == '!' ? T_NE : c == '<' ? T_LE : T_GE;
        } else if (d == '=' && strchr(cops, c) != 0) {
            tok = T_PLUSEQ + (int)(strchr(cops, c) - cops);
        } else if (d == c && (c == '&' || c == '|' || c == '<' || c == '>')) {
            tok = c == '&' ? T_ANDAND : c == '|' ? T_OROR : c == '<' ? T_SHL : T_SHR;
            if (c == '<' || c == '>') {
                d = getch();
                if (d == '=') {
                    tok = c == '<' ? T_SHLEQ : T_SHREQ;
                } else {
                    ungetch(d);
                }
            }
        } else if (d == c && (c == '+' || c == '-')) {
            tok = c == '+' ? T_INC : T_DEC;
        } else if (c == '-' && d == '>') {
            tok = T_ARROW;
        } else {
            ungetch(d);
        }
    }
}
