/* read.c: source lines, includes and macros (ADR 0096).
 *
 * progline returns the next logical line of the program: comment removed and
 * trimmed, blank lines skipped, .include spliced in, .macro definitions
 * swallowed and macro calls replaced by their body. The source is read a
 * block at a time, so a file of any size takes only BUFN bytes per level.
 *
 * Host behaviors kept on purpose (crates/assemble):
 *  - a ; inside "quotes" does not start a comment;
 *  - a character literal 'c' becomes its $hex code before anything else;
 *  - a macro must be defined before its first use and its body is not
 *    searched for further macro calls;
 *  - parameters are replaced as whole [A-Za-z0-9_] words. */

#define MAXMAC 16
#define MAXPAR 4
#define PARLEN 12
#define MTEXT 2400
#define ARGLEN 40

static FILE* srcf[MAXDEPTH];
static char srcpath[MAXDEPTH * MAXPATH];
static unsigned srcln[MAXDEPTH];
static unsigned char srcbuf[MAXDEPTH * BUFN];
static unsigned char srcpos[MAXDEPTH];
static unsigned char srcn[MAXDEPTH];
static unsigned char depth;
static char line[MAXLINE];

static char mname[MAXMAC * PARLEN];
static unsigned char mnpar[MAXMAC];
static char mpar[MAXMAC * MAXPAR * PARLEN];
static unsigned mbeg[MAXMAC];
static unsigned mend[MAXMAC];
static char mtext[MTEXT];
static unsigned mfill;
static unsigned char nmac;

static unsigned char xm;      /* macro being expanded, or 255 */
static unsigned xpos;         /* next body line of it in mtext */
static char xarg[MAXPAR * ARGLEN];

static unsigned char wtab[256]; /* isw of each character, in a table for the loops */

static int isw(char c)
{
    return (c >= '0' && c <= '9') || (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || c == '_';
}

static int isws(char c)
{
    return c == ' ' || c == '\t' || c == '\r';
}

static char up(char c)
{
    if (c >= 'a' && c <= 'z') {
        return (char)(c - 32);
    }
    return c;
}

/* startci tells whether s begins with word (compared without case) and the
 * next character of s is the end, a space or a tab. */
static int startci(register const char* s, register const char* word)
{
    while (*word != 0) {
        if (up(*s) != up(*word)) {
            return 0;
        }
        ++s;
        ++word;
    }
    return *s == 0 || *s == ' ' || *s == '\t';
}

/* dot tells whether line starts with the directive word, whose first letter is
 * c. */
static int dot(char c, const char* word)
{
    return line[0] == '.' && (line[1] | 32) == c && startci(line, word);
}

/* trim removes leading and trailing blanks from s in place and returns s. */
static char* trim(register char* s)
{
    register char* from;
    char* to;

    from = s;
    while (*from == ' ' || *from == '\t' || *from == '\r') {
        ++from;
    }
    if (from != s) {
        to = s;
        while (*from != 0) {
            *to++ = *from++;
        }
        *to = 0;
        from = to;
    } else {
        from = s + strlen(s);
    }
    while (from != s && isws(from[-1])) {
        --from;
        *from = 0;
    }
    return s;
}

static char* pathof(unsigned char d)
{
    return srcpath + d * MAXPATH;
}

/* The block of the source being read, so that a character costs no index into
 * the arrays. savesrc and loadsrc keep them in step with depth. */
static unsigned char* curbuf;
static unsigned char curpos;
static unsigned char curn;

static void savesrc(void)
{
    srcpos[depth - 1] = curpos;
    srcn[depth - 1] = curn;
}

static void loadsrc(void)
{
    curbuf = srcbuf + (depth - 1) * BUFN;
    curpos = srcpos[depth - 1];
    curn = srcn[depth - 1];
}

/* refill reads the next block and returns 0 at the end of the source. */
static unsigned char refill(void)
{
    curn = (unsigned char)fread(curbuf, 1, BUFN, srcf[depth - 1]);
    curpos = 0;
    return curn;
}

static int pend[2];
static unsigned char npend;

/* nextc returns the next source character, first any pushed back by rawline. */
static int nextc(void)
{
    if (npend > 0) {
        --npend;
        return pend[npend];
    }
    if (curpos == curn && refill() == 0) {
        return -1;
    }
    return curbuf[curpos++];
}

static unsigned char linen; /* the characters in line */

/* putc1 appends c to line, dying when the line is too long. */
static void putc1(char c)
{
    if (linen >= MAXLINE - 1) {
        errline = (unsigned)(srcln[depth - 1] + 1);
        errd = (unsigned char)(depth - 1);
        die("line too long", "");
    }
    line[linen] = c;
    ++linen;
}

/* wholeline is rawline for a line that is all in the block and has no
 * comment, quote or carriage return. It returns 0, and reads nothing, for
 * others. */
static unsigned char wholeline(void)
{
    static char* from;
    static char* end;
    static unsigned n;

    from = (char*)curbuf + curpos;
    end = memchr(from, '\n', curn - curpos);
    if (end == NULL) {
        return 0;
    }
    while (*from == ' ' || *from == '\t') {
        ++from;
    }
    n = (unsigned)(end - from);
    if (n >= MAXLINE) {
        return 0;
    }
    memcpy(line, from, n);
    line[n] = 0;
    if (strcspn(line, ";\"'\r") != n) {
        return 0;
    }
    curpos = (unsigned char)(end - (char*)curbuf) + 1;
    return 1;
}

/* rawline reads one line of the current source into line, without its
 * comment and the blanks before it. A character literal 'c' outside quotes
 * becomes its $hex code, as in the host. It returns 0 at the end of the
 * source. */
static int rawline(void)
{
    static unsigned char c;
    int c1;
    int c2;
    unsigned char inq;

    npend = 0;
    if (curpos == curn && refill() == 0) {
        return 0;
    }
    if (wholeline()) {
        ++srcln[depth - 1];
        errline = srcln[depth - 1];
        errd = (unsigned char)(depth - 1);
        return 1;
    }
    inq = 0;
    linen = 0;
    for (;;) {
        if (npend != 0) {
            c1 = nextc();
            if (c1 < 0) {
                break;
            }
            c = (unsigned char)c1;
        } else {
            if (curpos == curn && refill() == 0) {
                break;
            }
            c = curbuf[curpos];
            ++curpos;
        }
        if (c == '\n') {
            break;
        }
        if (c <= ' ') {
            if (c == '\r' || (linen == 0 && (c == ' ' || c == '\t'))) {
                continue;
            }
        } else if (c < 'A') {
            if (c == '"') {
                inq = (unsigned char)(inq ^ 1);
            } else if (c == ';' && !inq) {
                if (npend != 0) {
                    c1 = nextc();
                    if (c1 < 0 || c1 == '\n') {
                        break;
                    }
                }
                do {
                    if (curpos == curn && refill() == 0) {
                        break;
                    }
                    c = curbuf[curpos];
                    ++curpos;
                } while (c != '\n');
                break;
            } else if (c == 39 && !inq) {
                c1 = nextc();
                c2 = nextc();
                if (c2 == 39 && c1 >= 32 && c1 <= 126) {
                    putc1('$');
                    putc1("0123456789ABCDEF"[c1 >> 4]);
                    putc1("0123456789ABCDEF"[c1 & 15]);
                    continue;
                }
                pend[0] = c2;
                pend[1] = c1;
                npend = 2;
            }
        }
        if (linen >= MAXLINE - 1) {
            putc1(c); /* it reports the line */
        }
        line[linen] = c;
        ++linen;
    }
    line[linen] = 0;
    srcln[depth - 1] = (unsigned)(srcln[depth - 1] + 1);
    errline = srcln[depth - 1];
    errd = (unsigned char)(depth - 1);
    return 1;
}

static unsigned char skipping; /* the lines are left out (.need, ADR 0164) */

/* skiplines goes on to the next line that starts with a dot, or to the end of the
 * source. */
static void skiplines(void)
{
    char* p;

    for (;;) {
        if ((curpos == curn && refill() == 0) || curbuf[curpos] == '.') {
            return;
        }
        ++srcln[depth - 1];
        for (;;) {
            p = memchr(curbuf + curpos, '\n', curn - curpos);
            if (p != NULL) {
                curpos = (unsigned char)(p - (char*)curbuf) + 1;
                break;
            }
            if (refill() == 0) {
                return;
            }
        }
    }
}

static void pushsrc(const char* path, const char* inc)
{
    unsigned char d;

    d = depth;
    if (d != 0 && pass == 1) {
        note(path);
    }
    srcf[d] = fopen(path, "r");
    if (srcf[d] == NULL) {
        die("cannot include: ", inc);
    }
    strcpy(pathof(d), path);
    srcln[d] = 0;
    srcpos[d] = 0;
    srcn[d] = 0;
    if (d != 0) {
        savesrc();
    }
    depth = (unsigned char)(d + 1);
    loadsrc();
}

/* doinclude opens the file named inc: from the root when it starts with a
 * slash, else beside the file that names it. */
static void doinclude(const char* inc)
{
    char path[MAXPATH];
    unsigned char d;
    unsigned n;
    unsigned slash;
    char* cur;

    cur = pathof(depth - 1);
    n = 0;
    if (inc[0] != '/') {
        slash = 0;
        for (d = 0; cur[d] != 0; ++d) {
            if (cur[d] == '/') {
                slash = (unsigned)(d + 1);
            }
        }
        if (slash + strlen(inc) >= MAXPATH) {
            die("include path too long: ", inc);
        }
        memcpy(path, cur, slash);
        n = slash;
    } else if (strlen(inc) >= MAXPATH) {
        die("include path too long: ", inc);
    }
    strcpy(path + n, inc);
    for (d = 0; d < depth; ++d) {
        if (strcmp(pathof(d), path) == 0) {
            die("include cycle: ", inc);
        }
    }
    if (depth >= MAXDEPTH) {
        die("includes nested too deeply: ", inc);
    }
    pushsrc(path, inc);
}

/* isinclude tells whether line is .include "path" and, if so, cuts the path
 * out of it (at line + 0 when it returns 1). */
static int isinclude(void)
{
    char* p;
    char* q;

    if (!dot('i', ".include")) {
        return 0;
    }
    p = line + 8;
    if (!isws(*p)) {
        return 0;
    }
    while (isws(*p)) {
        ++p;
    }
    if (*p != '"') {
        return 0;
    }
    ++p;
    q = p;
    while (*q != 0 && *q != '"') {
        ++q;
    }
    if (*q != '"' || q == p || q[1] != 0) {
        return 0;
    }
    *q = 0;
    strcpy(line, p);
    return 1;
}

/* nextline returns the next trimmed, non-blank line of the program with
 * includes spliced in, or 0 at the end. */
static int nextline(void)
{
    for (;;) {
        if (skipping) {
            skiplines();
        }
        if (!rawline()) {
            skipping = 0;
            if (depth == 1) {
                return 0;
            }
            fclose(srcf[depth - 1]);
            --depth;
            loadsrc();
            continue;
        }
        trim(line);
        if (line[0] == 0 || (skipping && !dot('n', ".need") && !dot('e', ".endneed"))) {
            continue;
        }
        if (isinclude()) {
            doinclude(line);
            continue;
        }
        return 1;
    }
}

/* ---- macros */

static char* mnameof(unsigned char m)
{
    return mname + m * PARLEN;
}

static char* mparof(unsigned char m, unsigned char i)
{
    return mpar + (m * MAXPAR + i) * PARLEN;
}

static char* xargof(unsigned char i)
{
    return xarg + i * ARGLEN;
}

static void mputc(char c)
{
    if (mfill >= MTEXT) {
        die("macro text is full", "");
    }
    mtext[mfill] = c;
    ++mfill;
}

/* splitargs cuts s at its commas into at most max pieces of at most size
 * bytes each, trimmed, in dst. It returns how many pieces s has; missing
 * ones are empty. */
static unsigned char splitargs(char* s, char* dst, unsigned char max, unsigned char size)
{
    unsigned char n;
    unsigned char k;
    char* q;

    for (n = 0; n < max; ++n) {
        dst[n * size] = 0;
    }
    if (*s == 0) {
        return 0;
    }
    n = 0;
    for (;;) {
        q = s;
        while (*q != 0 && *q != ',') {
            ++q;
        }
        k = (unsigned char)(*q != 0);
        *q = 0;
        trim(s);
        if (n < max) {
            if (strlen(s) >= size) {
                die("macro argument too long: ", s);
            }
            strcpy(dst + n * size, s);
        }
        ++n;
        if (!k) {
            break;
        }
        s = q + 1;
    }
    return n;
}

/* definemacro reads a .macro header in line and the body after it. */
static void definemacro(void)
{
    char* p;
    char* name;
    unsigned char n;
    unsigned char i;

    p = line + 6;
    while (isws(*p)) {
        ++p;
    }
    name = p;
    while (isw(*p)) {
        ++p;
    }
    if (p == name) {
        die("macro needs a name: ", line);
    }
    if (nmac >= MAXMAC) {
        die("too many macros", "");
    }
    n = (unsigned char)(p - name);
    if (n >= PARLEN) {
        die("macro name too long: ", name);
    }
    memcpy(mnameof(nmac), name, n);
    mnameof(nmac)[n] = 0;
    i = splitargs(p, mpar + nmac * MAXPAR * PARLEN, MAXPAR, PARLEN);
    if (i > MAXPAR) {
        die("too many macro parameters: ", name);
    }
    mnpar[nmac] = i;
    mbeg[nmac] = mfill;
    for (;;) {
        if (!nextline()) {
            die("missing .endmacro", "");
        }
        if (startci(line, ".endmacro")) {
            break;
        }
        for (p = line; *p != 0; ++p) {
            mputc(*p);
        }
        mputc(0);
    }
    mend[nmac] = mfill;
    ++nmac;
}

/* findmacro returns the macro a line calls, or 255. A call is a macro's name
 * alone or followed by blanks and arguments. */
static unsigned char findmacro(void)
{
    unsigned char m;
    unsigned char n;

    for (n = 0; wtab[line[n]]; ++n) {
    }
    if (n == 0 || (line[n] != 0 && !isws(line[n]))) {
        return 255;
    }
    for (m = 0; m < nmac; ++m) {
        if (strlen(mnameof(m)) == n && memcmp(mnameof(m), line, n) == 0) {
            return m;
        }
    }
    return 255;
}

/* callmacro starts expanding the macro that line calls. */
static void callmacro(unsigned char m)
{
    char* p;
    unsigned char n;

    p = line;
    while (isw(*p)) {
        ++p;
    }
    while (isws(*p)) {
        ++p;
    }
    n = splitargs(p, xarg, MAXPAR, ARGLEN);
    if (n < mnpar[m]) {
        sprintf(line, "%s needs %u arguments, got %u", mnameof(m), mnpar[m], n);
        die("macro ", line);
    }
    xm = m;
    xpos = mbeg[m];
}

/* expandline puts the next body line of the macro being expanded into line,
 * with each parameter word replaced by its argument. */
static void expandline(void)
{
    unsigned n;
    unsigned char i;
    unsigned char w;
    unsigned char k;
    char word[MAXLINE];
    char c;

    n = 0;
    while (mtext[xpos] != 0) {
        c = mtext[xpos];
        if (isw(c)) {
            w = 0;
            while (isw(mtext[xpos])) {
                if (w >= MAXLINE - 1) {
                    die("line too long", "");
                }
                word[w] = mtext[xpos];
                ++w;
                ++xpos;
            }
            word[w] = 0;
            k = 255;
            for (i = 0; i < mnpar[xm]; ++i) {
                if (strcmp(mparof(xm, i), word) == 0) {
                    k = i;
                    break;
                }
            }
            if (k != 255) {
                if (n + strlen(xargof(k)) >= MAXLINE) {
                    die("line too long", "");
                }
                strcpy(line + n, xargof(k));
                n += strlen(xargof(k));
            } else {
                if (n + w >= MAXLINE) {
                    die("line too long", "");
                }
                strcpy(line + n, word);
                n += w;
            }
        } else {
            if (n >= MAXLINE - 1) {
                die("line too long", "");
            }
            line[n] = c;
            ++n;
            ++xpos;
        }
    }
    line[n] = 0;
    ++xpos;
    trim(line);
}

/* progline puts the next line of the program in line. It returns 0 at the end. */
static int progline(void)
{
    unsigned char m;

    for (;;) {
        if (xm != 255) {
            if (xpos < mend[xm]) {
                expandline();
                if (line[0] == 0) {
                    continue;
                }
                return 1;
            }
            xm = 255;
        }
        if (!nextline()) {
            return 0;
        }
        if (dot('m', ".macro") && isws(line[6])) {
            definemacro();
            continue;
        }
        if (nmac > 0) {
            m = findmacro();
            if (m != 255) {
                callmacro(m);
                continue;
            }
        }
        return 1;
    }
}
