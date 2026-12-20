/* lex.c: characters, tokens, comments, and #include (ADR 0086).
 *
 * The source is read in 128-byte blocks, never whole. #include <name.h>
 * reads /lib/mcc/name.h and remembers that /lib/mcc/name.asm is to be
 * included once in the output; #include "name.h" reads name.h from the
 * source's directory. */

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
#define MAXLIBS  8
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

static int getch(void)
{
    struct infile* in;
    int c;

    if (pushed >= 0) {
        c = pushed;
        pushed = -1;
        if (c == '\n') {
            ++ins[depth - 1].line;
        }
        return c;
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

/* directive reads a line that began with '#'. Only #include is known. */
static void directive(void)
{
    char word[12];
    char name[MAXNAME + 4];
    char path[MAXPATH + 12];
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
        if (c < 0 || c == '\n' || n >= MAXNAME + 1) {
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

static int escape(void)
{
    int c = getch();
    switch (c) {
    case 'n': return '\n';
    case 't': return '\t';
    case '\\': return '\\';
    case '\'': return '\'';
    case '"': return '"';
    case '0': return 0;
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

/* number reads a decimal or 0x number and its u and l suffixes. A value that
 * fits int is int, one that fits 16 bits is unsigned, else long (ADR 0089). */
static void number(int c)
{
    unsigned long v = 0;
    unsigned char hex = 0;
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
            ungetch(d);
        }
    }
    for (;;) {
        if (c >= '0' && c <= '9') {
            d = c - '0';
        } else if (hex && c >= 'a' && c <= 'f') {
            d = c - 'a' + 10;
        } else if (hex && c >= 'A' && c <= 'F') {
            d = c - 'A' + 10;
        } else {
            break;
        }
        v = hex ? (v << 4) | (unsigned long)d : v * 10 + (unsigned long)d;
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
    if (l || v > 0xFFFFUL) {
        toktype = (unsigned char)(u || v > 0x7FFFFFFFUL ? TY_ULONG : TY_LONG);
    } else if (u || v > 0x7FFFUL) {
        toktype = TY_UINT;
    } else {
        toktype = TY_INT;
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
