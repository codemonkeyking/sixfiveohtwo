/* enc.c: values, operands and the encoding of one line (ADR 0096).
 *
 * The rules are the host assembler's (crates/assemble), copied
 * so that both write the same bytes. The quirks that matter:
 *  - Pass 1 sizes an instruction with a name or number that is known so far:
 *    an operand is zero page only when its value is below 256 right then, so a
 *    forward label is always absolute. A name that was once used like that
 *    is absolute everywhere, so that both passes agree (ADR 0171).
 *  - A value is `<` or `>` and a number or name and `+number`, with no other
 *    arithmetic and no spaces; a name is looked up with its exact spelling.
 *  - `name = value` is a constant, whose value must be known at that line. The
 *    name may be anything but an instruction (ADR 0124).
 *  - ASL, LSR, ROL and ROR need the operand A for the accumulator; `A` is
 *    only recognized in capitals.
 *  - A label may be followed by an instruction on the same line, but not by a
 *    directive.
 *  - .text takes the bytes between its quotes as they are, with no escapes.
 *  - The first .org or `* =` is the origin of the image; without one the
 *    program starts at $0A00 (ADR 0067).
 * Both refuse the same lines with the same words (ADR 0169): an operand that
 * does not fit its byte, a mode the mnemonic lacks, or a write below an address
 * already written.
 * features/asm.feature covers them: "Every addressing mode, forward labels and
 * low and high bytes" (modes, zero page sizing, <, >, +offset, A, .text with a
 * semicolon), "Macros and includes" (macros, relative and root includes),
 * "Zero fill, a later origin and a name with no origin", the error outline,
 * and the outlines that compare each example and mini-C sample with the host.
 * GO is for the host alone, because no image can hold it. */

#define M_IMP 0
#define M_ACC 1
#define M_IMM 2
#define M_ZP 3
#define M_ZPX 4
#define M_ZPY 5
#define M_ABS 6
#define M_ABSX 7
#define M_ABSY 8
#define M_INDX 9
#define M_INDY 10
#define M_REL 11
#define M_IND 12
#define M_ADDR 13
#define M_X 14
#define M_Y 15

static char* expr;
static char opnd[MAXLINE];
static char vbuf[MAXLINE];

static int isletter(char c)
{
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');
}

static int hexv(char c)
{
    if (c >= '0' && c <= '9') {
        return c - '0';
    }
    if (c >= 'A' && c <= 'F') {
        return c - 'A' + 10;
    }
    if (c >= 'a' && c <= 'f') {
        return c - 'a' + 10;
    }
    return -1;
}

/* number reads all of s as $hex or decimal digits. It returns 1 and sets *v,
 * or returns 0 when s is anything else. More than 16 bits are an error. */
static int number(register const char* s, long* v)
{
    const char* all;
    long n;
    register int d;

    all = s;
    n = 0;
    if (s[0] == '$') {
        ++s;
        if (*s == 0) {
            return 0;
        }
        while (*s != 0) {
            d = hexv(*s);
            if (d < 0) {
                return 0;
            }
            if (n <= 0xFFFFL) {
                n = n * 16 + d;
            }
            ++s;
        }
    } else {
        if (*s == 0) {
            return 0;
        }
        while (*s != 0) {
            if (*s < '0' || *s > '9') {
                return 0;
            }
            if (n <= 0xFFFFL) {
                n = n * 10 + (*s - '0');
            }
            ++s;
        }
    }
    if (n > 0xFFFFL) {
        die("value does not fit 16 bits: ", all);
    }
    *v = n;
    return 1;
}

static unsigned char vflags; /* of the name in the last value, or 0 */
static unsigned char addressed; /* the value is the address of an instruction */

/* value evaluates text. It returns 1 and sets *v, or returns 0 when the name
 * in it is not defined (yet). */
static int value(const char* text, unsigned* v)
{
    register char* raw;
    register char* plus;
    unsigned char mask;
    long base;
    long extra;
    unsigned x;

    if (strlen(text) >= MAXLINE) {
        die("expression too long", "");
    }
    strcpy(vbuf, text);
    raw = trim(vbuf);
    mask = 0;
    if (raw[0] == '<') {
        mask = 1;
        ++raw;
    } else if (raw[0] == '>') {
        mask = 2;
        ++raw;
    }
    extra = 0;
    plus = strchr(raw, '+');
    if (plus != NULL && plus != raw) {
        if (!number(plus + 1, &extra)) {
            die("invalid offset: ", raw);
        }
        *plus = 0;
    }
    vflags = 0;
    if (!number(raw, &base)) {
        if (!symget(raw, &x)) {
            if (pass == 1 && *raw != 0 && strlen(raw) <= MAXSYM) {
                mask = addressed;
                if (isletter(*raw) || *raw == '_') {
                    mask |= WANTED;
                }
                if ((ebuf[6] & mask) != mask) {
                    symput(raw, 0, mask);
                }
            }
            return 0;
        }
        vflags = ebuf[6];
        base = x;
    }
    x = (unsigned)((base + extra) & 0xFFFF);
    if (mask == 1) {
        x = x & 0xFF;
    } else if (mask == 2) {
        x = (x >> 8) & 0xFF;
    }
    *v = x;
    return 1;
}

/* wants notes the name in a value that pass 1 has no use for yet. */
static void wants(const char* text)
{
    unsigned v;

    if (*text > '9') { /* also < and > */
        value(text, &v);
    }
}

static unsigned mustvalue(const char* text)
{
    unsigned v;

    if (!value(text, &v)) {
        if (*text == 0) {
            die("missing value", "");
        }
        die("undefined label: ", text);
    }
    return v;
}

static unsigned bytevalue(const char* text)
{
    unsigned v;

    v = mustvalue(text);
    if (v > 255) {
        die("value does not fit a byte: ", text);
    }
    return v;
}

/* Overlay segments (ADR 0091): what follows `.overlay n` is assembled for the
 * window and kept apart, and `.overlay` alone, or an origin, goes back to main
 * memory. In pass 2 each segment collects in a file of its own, beside the
 * image, because main memory has no room for them. finish adds them to it. */
#define OVBASE  0x7800
#define OVEND   0xB800
#define SEGS    32            /* 0-5 have a slot in aux memory, the others stay
                               * in the image file (ADR 0130) */
#define NOSEG   255

static unsigned char seg = NOSEG;
#define SEEN    1
#define MADE    2
static unsigned char segs;       /* how many segments there are */
static unsigned char segis[SEGS]; /* SEEN: there is one; MADE: its file was begun */
static unsigned mainpc;
static unsigned segpc[SEGS];
static FILE* segf;

/* segname names the file of segment n in tmppath: prog.t06 for prog.tmp. */
static void segname(unsigned char n)
{
    char* p;

    p = tmppath + strlen(tmppath) - 2;
    if (n == NOSEG) {
        p[0] = 'm';
        p[1] = 'p';
    } else {
        p[0] = (char)('0' + n / 10);
        p[1] = (char)('0' + n % 10);
    }
}

/* leaveseg goes back to main memory. */
static void leaveseg(void)
{
    if (seg != NOSEG) {
        segpc[seg] = pc;
        pc = mainpc;
        seg = NOSEG;
        if (segf != NULL) {
            fclose(segf);
            segf = NULL;
        }
    }
}

static void enterseg(unsigned n)
{
    if (n >= SEGS) {
        die("an overlay is 0 to 31: ", line);
    }
    mainpc = pc;
    seg = (unsigned char)n;
    if (segis[n] == 0) {
        segis[n] = SEEN;
        ++segs;
    }
    pc = segpc[n];
    if (pass == 2) {
        segname(seg);
        segf = fopen(tmppath, (segis[n] & MADE) ? "a" : "w");
        segis[n] |= MADE;
        segname(NOSEG);
        if (segf == NULL) {
            die("cannot write an overlay's file", "");
        }
    }
}

/* put writes one byte of the image at pc, filling a gap with zero bytes. */
static void put(unsigned char b)
{
    if (pass == 2 && seg != NOSEG) {
        if (pc >= OVEND) {
            die("the overlay exceeds the window", "");
        }
        fputc(b, segf);
        ++pc;
        return;
    }
    if (pass == 2) {
        if (outpc > 0xFFFFL) {
            die("the program passes $FFFF", "");
        }
        if ((long)pc < outpc) {
            die("origin moves backwards", "");
        }
        while (outpc < (long)pc) {
            fputc(0, outf);
            ++outpc;
        }
        fputc(b, outf);
        ++outpc;
    }
    ++pc;
}

static unsigned char column(unsigned char row, unsigned char col)
{
    return optab[row * NCOLS + col];
}

/* findmnem returns the row of the three letters at s, or 255. The names are in
 * order, so each letter has its first row in mfirst. */
static unsigned char mfirst[27];

static void initmnem(void)
{
    unsigned char r;
    unsigned char c;

    r = 0;
    for (c = 0; c < 27; ++c) {
        while (r < NMNEM && mnames[r * 3] < 'A' + c) {
            ++r;
        }
        mfirst[c] = r;
    }
}

static unsigned char findmnem(register const char* s)
{
    static unsigned char a, b, c, end;
    static const char* t;

    a = s[0] & 0xDF; /* as a capital, when it is a letter */
    if (a < 'A' || a > 'Z') {
        return 255;
    }
    b = s[1] & 0xDF;
    c = s[2] & 0xDF;
    a -= 'A';
    end = mfirst[a + 1];
    a = mfirst[a];
    t = mnames + a * 3 + 1;
    while (a != end) {
        if (*t == b && t[1] == c) {
            return a;
        }
        t += 3;
        ++a;
    }
    return 255;
}

static unsigned char grows; /* the instruction is JEQ or another that grows */

/* findinst is findmnem for these too: JEQ has the row of BEQ. */
static unsigned char findinst(char* s)
{
    unsigned char row;
    char c;

    grows = 0;
    row = findmnem(s);
    if (row != 255 || (s[0] & 0xDF) != 'J') {
        return row;
    }
    c = s[0];
    s[0] = 'B';
    row = findmnem(s);
    s[0] = c;
    if (row == 255 || column(row, M_REL) == ABSENT) {
        return 255;
    }
    grows = 1;
    return row;
}

/* classify finds the addressing mode of the operand t, which has no blanks,
 * and sets expr to the part that is a value. It cuts t in place. */
static unsigned char classify(register char* t)
{
    register unsigned n;

    n = strlen(t);
    expr = t;
    if (n == 0) {
        return M_IMP;
    }
    if (n == 1 && t[0] == 'A') {
        return M_ACC;
    }
    if (t[0] == '#') {
        expr = t + 1;
        return M_IMM;
    }
    if (t[0] == '(') {
        if (n >= 5 && t[n - 3] == ')' && t[n - 2] == ',' && up(t[n - 1]) == 'Y') {
            t[n - 3] = 0;
            expr = t + 1;
            return M_INDY;
        }
        if (n >= 5 && t[n - 3] == ',' && up(t[n - 2]) == 'X' && t[n - 1] == ')') {
            t[n - 3] = 0;
            expr = t + 1;
            return M_INDX;
        }
        if (n >= 3 && t[n - 1] == ')') {
            t[n - 1] = 0;
            expr = t + 1;
            return M_IND;
        }
    }
    if (n >= 3 && t[n - 2] == ',' && up(t[n - 1]) == 'X') {
        t[n - 2] = 0;
        return M_X;
    }
    if (n >= 3 && t[n - 2] == ',' && up(t[n - 1]) == 'Y') {
        t[n - 2] = 0;
        return M_Y;
    }
    return M_ADDR;
}

/* peek is the value pass 1 uses to size an operand: a number, else a known
 * name, else -1 for "not known yet". */
static long peek(const char* e)
{
    long n;
    unsigned v;

    vflags = 0;
    if (number(e, &n)) {
        return n;
    }
    addressed = LONGONE;
    if (!value(e, &v)) {
        n = -1;
    } else {
        n = v;
    }
    addressed = 0;
    return n;
}

static int iszp(long v)
{
    return v >= 0 && v <= 255;
}

/* dogrow assembles a branch that grows, to the target in opnd. */
static void dogrow(unsigned char op)
{
    unsigned v;
    unsigned char known;

    if (pass == 1) {
        known = (unsigned char)value(opnd, &v);
        if (!known && ((!isletter(opnd[0]) && opnd[0] != '_') || strlen(opnd) > MAXSYM || strchr(opnd, '+') != NULL)) {
            known = MOVES;
        }
        sizebranch(known, v, vflags);
        return;
    }
    v = mustvalue(opnd);
    if (longs[ngrow >> 3] & (1 << (ngrow & 7))) {
        put(op ^ 0x20);
        put(3);
        put(0x4C);
        put((unsigned char)v);
        put((unsigned char)(v >> 8));
    } else {
        v -= pc + 2;
        put(op);
        put((unsigned char)v);
    }
    ++ngrow;
}

/* doinst assembles one instruction; s is its text (mnemonic first). */
static void doinst(register char* s)
{
    unsigned char row;
    unsigned char mode;
    unsigned char op;
    unsigned char zop;
    unsigned v;
    long off;
    static char* from;
    static char* to;
    static char c;

    row = findinst(s);
    if (row == 255 || (s[3] != 0 && !isws(s[3]))) {
        if (isletter(s[0]) && isletter(s[1]) && isletter(s[2]) && (s[3] == 0 || isws(s[3]))) {
            s[3] = 0;
        }
        die("unknown mnemonic: ", s);
    }
    /* No operand is longer than its line. */
    from = s + 3;
    to = opnd;
    while (*from != 0) {
        c = *from++;
        if (c != ' ' && c != '\t') {
            *to++ = c;
        }
    }
    *to = 0;
    s[3] = 0;
    mode = classify(opnd);
    if (column(row, M_REL) != ABSENT) {
        if (mode != M_ADDR && mode != M_IMP && mode != M_ACC) {
            die("unknown mnemonic: ", s);
        }
        if (grows) {
            dogrow(column(row, M_REL));
            return;
        }
        if (pass == 1) {
            put(0);
            put(0);
            return;
        }
        if (*expr == 0) {
            expr = opnd;
        }
        v = mustvalue(expr);
        off = (long)v - (long)(unsigned)(pc + 2);
        if (off < -128 || off > 127) {
            die("branch out of range: ", opnd);
        }
        put(column(row, M_REL));
        put((unsigned char)off);
        return;
    }
    if (mode == M_IMP || mode == M_ACC) {
        op = column(row, mode);
        if (op == ABSENT) {
            die("unknown mnemonic: ", s);
        }
        put(op);
        return;
    }
    if (mode == M_IMM || mode == M_INDX || mode == M_INDY) {
        op = column(row, mode);
        if (op == ABSENT) {
            die("unknown mnemonic: ", s);
        }
        put(op);
        if (pass == 1) {
            wants(expr);
            put(0);
        } else {
            put((unsigned char)bytevalue(expr));
        }
        return;
    }
    if (mode == M_IND) {
        if (s[0] != 'J' && s[0] != 'j') {
            die("unknown mnemonic: ", s);
        }
        if (up(s[1]) != 'M' || up(s[2]) != 'P') {
            die("unknown mnemonic: ", s);
        }
        v = 0;
        if (pass == 1) {
            wants(expr);
        } else {
            v = mustvalue(expr);
        }
        put(0x6C);
        put((unsigned char)v);
        put((unsigned char)(v >> 8));
        return;
    }
    /* addr, x and y: zero page when the value is known to fit */
    if (mode == M_X) {
        zop = column(row, M_ZPX);
        op = column(row, M_ABSX);
    } else if (mode == M_Y) {
        zop = column(row, M_ZPY);
        op = column(row, M_ABSY);
    } else {
        zop = column(row, M_ZP);
        op = column(row, M_ABS);
    }
    if (pass == 1) {
        off = peek(expr);
        if (zop != ABSENT && iszp(off) && (vflags & LONGONE) == 0) {
            put(0);
            put(0);
        } else {
            put(0);
            put(0);
            put(0);
        }
        return;
    }
    v = mustvalue(expr);
    if (zop != ABSENT && v <= 255) {
        if ((vflags & LONGONE) == 0) {
            put(zop);
            put((unsigned char)v);
            return;
        }
        if (op == ABSENT) {
            if (*expr == '<' || *expr == '>') {
                ++expr;
            }
            expr[strcspn(expr, "+")] = 0;
            die("must be defined above: ", expr);
        }
    }
    if (op == ABSENT) {
        die("unknown mnemonic: ", s);
    }
    put(op);
    put((unsigned char)v);
    put((unsigned char)(v >> 8));
}

/* orgexpr returns the value text of an origin line (`* = v` or `.org v`), or
 * NULL when line is not one. */
static char* orgexpr(char* s)
{
    char* p;

    if (s[0] == '*') {
        p = s + 1;
        while (isws(*p)) {
            ++p;
        }
        if (*p != '=') {
            return NULL;
        }
        ++p;
        while (isws(*p)) {
            ++p;
        }
        return *p != 0 ? p : NULL;
    }
    if (s[0] == '.' && startci(s, ".org") && s[4] != 0) {
        p = s + 4;
        while (isws(*p)) {
            ++p;
        }
        return *p != 0 ? p : NULL;
    }
    return NULL;
}

/* equsplit finds `name = value` in s. It cuts the name off, returns the value
 * text, and sets *name. It returns NULL for any other line. */
static unsigned wordn; /* the length of the word at the start of s */
static char wordc;     /* and what was behind it before the cut */

static char* equsplit(char* s, char** name)
{
    register char* p;
    unsigned n;

    p = s;
    while (wtab[*p]) {
        ++p;
    }
    n = (unsigned)(p - s);
    wordn = n;
    if (n == 0) {
        return NULL;
    }
    while (*p == ' ' || *p == '\t') {
        ++p;
    }
    if (*p != '=') {
        return NULL;
    }
    ++p;
    while (isws(*p)) {
        ++p;
    }
    if (*p == 0) {
        return NULL;
    }
    if (n == 3 && findinst(s) != 255) {
        die("a name cannot be an instruction: ", s);
    }
    *name = s;
    wordc = s[n];
    s[n] = 0;
    return p;
}

static void dobytes(char* args)
{
    char* q;
    unsigned char more;
    int high;
    int low;

    for (;;) {
        /* $hh, as most values are, needs no more than this */
        while (args[0] == '$' && (args[3] == ',' || args[3] == 0)) {
            high = hexv(args[1]);
            if (high < 0) {
                break;
            }
            low = hexv(args[2]);
            if (low < 0) {
                break;
            }
            put((unsigned char)(high << 4 | low));
            if (args[3] == 0) {
                return;
            }
            args += 4;
            while (isws(*args)) {
                ++args;
            }
        }
        q = args;
        while (*q != 0 && *q != ',') {
            ++q;
        }
        more = (unsigned char)(*q != 0);
        *q = 0;
        trim(args);
        if (pass == 1) {
            wants(args);
            ++pc;
        } else {
            put((unsigned char)bytevalue(args));
        }
        if (!more) {
            break;
        }
        args = q + 1;
    }
}

static void dotext(char* s)
{
    unsigned n;
    unsigned i;

    trim(s);
    n = strlen(s);
    if (n < 2 || s[0] != '"' || s[n - 1] != '"') {
        die("invalid text: ", s);
    }
    for (i = 1; i + 1 < n; ++i) {
        put((unsigned char)s[i]);
    }
}

/* What pass 1 has decided about each .need, for pass 2. */
#define MAXNEED 512
static unsigned char kept[MAXNEED / 8];
static unsigned nneed;

/* need reads the names after .need. The lines that follow, up to the next one
 * or .endneed, are left out unless one of the names is used and not defined
 * (ADR 0164). */
static void need(char* s)
{
    unsigned char bit;
    unsigned char keep = 0;
    unsigned v;
    char more;
    char* e;

    if (nneed == MAXNEED) {
        die("too many .need lines", "");
    }
    for (e = s; wtab[*e] || isws(*e); ++e) {
    }
    while (isws(*s)) {
        ++s;
    }
    if (*s == 0 || *e != 0) {
        die("invalid .need: ", line);
    }
    bit = (unsigned char)(1 << (nneed & 7));
    if (pass == 1) {
        for (;;) {
            while (isws(*s)) {
                ++s;
            }
            if (*s == 0) {
                break;
            }
            e = s;
            while (wtab[*e]) {
                ++e;
            }
            more = *e;
            *e = 0;
            if (!symget(s, &v) && (ebuf[6] & WANTED)) {
                keep = 1;
                break;
            }
            if (more == 0 || e == s) {
                break;
            }
            s = e + 1;
        }
        if (keep) {
            kept[nneed >> 3] |= bit;
        }
    } else {
        keep = kept[nneed >> 3] & bit;
    }
    ++nneed;
    skipping = !keep;
}

/* doline assembles one line of the program in either pass. */
static void doline(void)
{
    char* e;
    char* name;
    unsigned v;
    unsigned n;
    char* p;

    if (dot('n', ".need")) {
        need(line + 5);
        return;
    }
    if (dot('e', ".endneed")) {
        if (line[8] != 0) {
            die("invalid .endneed: ", line);
        }
        skipping = 0;
        return;
    }
    if (dot('o', ".overlay")) {
        settle(1);
        leaveseg();
        p = line + 8;
        while (isws(*p)) {
            ++p;
        }
        if (*p != 0) {
            v = 0;
            for (e = p; *e != 0; ++e) {
                if (*e < '0' || *e > '9') {
                    die("invalid overlay: ", line);
                }
                if (v < SEGS) {
                    v = v * 10 + (*e - '0');
                }
            }
            enterseg(v);
        }
        return;
    }
    if ((line[0] & 0xDF) == 'G' && startci(line, "GO")) {
        die("unsupported: ", "GO");
    }
    e = orgexpr(line);
    if (e != NULL) {
        if (!value(e, &v)) {
            die("invalid origin: ", line);
        }
        if (!sawOrg) {
            sawOrg = 1;
            origin = v;
        }
        settle(1);
        leaveseg();
        pc = v;
        return;
    }
    e = equsplit(line, &name);
    if (e != NULL) {
        if (pass == 1) {
            if (!value(e, &v)) {
                name[wordn] = wordc;
                die("invalid constant: ", name);
            }
            if (wend != waits && vflags) {
                settle(1); /* the name may have moved */
                value(e, &v);
            }
            symput(name, v, KNOWN);
        }
        return;
    }
    /* a label: the name before a colon */
    n = wordn;
    p = line;
    if (n > 0 && line[n] == ':') {
        line[n] = 0;
        if (pass == 1) {
            symput(line, pc, KNOWN);
            labelled();
        }
        p = line + n + 1;
        while (isws(*p)) {
            ++p;
        }
        if (*p == 0) {
            return;
        }
        doinst(p);
        return;
    }
    if (line[0] != '.') {
        doinst(line);
        return;
    }
    if (dot('b', ".byte") && isws(line[5])) {
        p = line + 5;
        while (isws(*p)) {
            ++p;
        }
        dobytes(p);
        return;
    }
    if (dot('t', ".text") && isws(line[5])) {
        dotext(line + 5);
        return;
    }
    doinst(line);
}
