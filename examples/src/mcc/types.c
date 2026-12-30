/* types.c: the type table (ADR 0089). A type is a handle (a byte) into it:
 * the integers, void, and the pointers, arrays, structs and unions made on
 * demand. A value of a type of up to 2 bytes lives in MCAC; a long also uses
 * MCHI. */

/* What is written or said in many places. mcc keeps each literal by itself, and
 * has room for 8 KiB. */
static const char tLDA[] = "LDA";
static const char tSTA[] = "STA";
static const char tLDY[] = "LDY";
static const char inADAX[] = "JSR MCADAX";
static const char inKB[] = "JSR MCKB";
static const char inKW[] = "JSR MCKW";
static const char inLDA[] = "LDA MCAC";
static const char redefined[] = "redefined: ";
static const char notconst[] = "not a constant";

#define MAXTYPES 160
#define MAXMEM   96

#define KIND_INT  0
#define KIND_VOID 1
#define KIND_PTR  2
#define KIND_ARR  3
#define KIND_AGG  4 /* struct or union */
#define KIND_FUNC 5

#define TY_INT   0
#define TY_CHAR  1
#define TY_VOID  2
#define TY_UINT  3
#define TY_SCHAR 4
#define TY_LONG  5
#define TY_ULONG 6
#define TY_FIXED 7

static unsigned char tkind[MAXTYPES];
static unsigned char tflag[MAXTYPES];   /* 1 for a signed integer; for an aggregate, T_ISUNION and T_ISDONE */
#define T_ISUNION 2
#define T_ISDONE  4                     /* it has been defined */
static unsigned tbytes[MAXTYPES];
static unsigned char ttarget[MAXTYPES]; /* a pointer's or array's element, or what a function returns */
static unsigned char ntypes;

static unsigned char mtype[MAXMEM];
static unsigned char mowner[MAXMEM]; /* the aggregate a member belongs to */
static unsigned char nmem;
static unsigned char typescope; /* the first type of the innermost block */

/* How a function is called: the number of parameters in bits 0-3, and whether
 * more may follow (...) or nothing is said about them (). Then their types. */
#define SIG_MORE 16
#define SIG_NONE 32
#define MAXPARAMS 9 /* there is room for 15 in the number */
#define SIGSIZE  (1 + MAXPARAMS)

static void defint(unsigned char t, unsigned char kind, unsigned bytes, unsigned char sgn)
{
    tkind[t] = kind;
    tbytes[t] = bytes;
    tflag[t] = sgn;
}

static unsigned char newtype(unsigned char kind, unsigned bytes)
{
    if (ntypes == MAXTYPES) {
        fail("too many types");
    }
    tkind[ntypes] = kind;
    tbytes[ntypes] = bytes;
    tflag[ntypes] = 0;
    ttarget[ntypes] = 0;
    SETTTAG(ntypes, "");
    return ntypes++;
}

static unsigned char mkptr(unsigned char t)
{
    unsigned char i;

    for (i = TY_FIXED; i < ntypes; ++i) {
        if (tkind[i] == KIND_PTR && ttarget[i] == t) {
            return i;
        }
    }
    i = newtype(KIND_PTR, 2);
    ttarget[i] = t;
    return i;
}

/* isdata is false for void, a function, and a struct that is not defined yet. */
static unsigned char isdata(unsigned char t)
{
    return (unsigned char)(tkind[t] != KIND_VOID && tkind[t] != KIND_FUNC
                           && (tkind[t] != KIND_AGG || (tflag[t] & T_ISDONE) != 0));
}

/* mkfunc is the type of the functions that return t and are called as sig says. */
static unsigned char mkfunc(unsigned char t, const unsigned char* sig)
{
    unsigned char i;
    unsigned char j;
    unsigned char old[SIGSIZE];

    for (i = TY_FIXED; i < ntypes; ++i) {
        if (tkind[i] == KIND_FUNC && ttarget[i] == t) {
            bankget(old, NM_FTYS + i * SIGSIZE, SIGSIZE);
            for (j = 0; j <= (sig[0] & 15) && old[j] == sig[j]; ++j) {
            }
            if (j > (sig[0] & 15)) {
                return i;
            }
        }
    }
    i = newtype(KIND_FUNC, 0);
    ttarget[i] = t;
    bankput(sig, NM_FTYS + i * SIGSIZE, SIGSIZE);
    return i;
}

static unsigned char mkarr(unsigned char t, unsigned n)
{
    unsigned char i;
    unsigned long total;

    if (!isdata(t)) {
        fail("array of an incomplete type");
    }
    total = (unsigned long)n * tbytes[t];
    if (total > 0xFFFFUL) {
        fail("array too large");
    }
    for (i = TY_FIXED; i < ntypes; ++i) {
        if (tkind[i] == KIND_ARR && ttarget[i] == t && tbytes[i] == (unsigned)total && TCOUNT(i) == n) {
            return i;
        }
    }
    i = newtype(KIND_ARR, (unsigned)total);
    ttarget[i] = t;
    SETTCOUNT(i, n);
    return i;
}

static unsigned char isint(unsigned char t) { return tkind[t] == KIND_INT; }
static unsigned char isptr(unsigned char t) { return tkind[t] == KIND_PTR; }
static unsigned char isarr(unsigned char t) { return tkind[t] == KIND_ARR; }
static unsigned char isagg(unsigned char t) { return tkind[t] == KIND_AGG; }
static unsigned char isfunc(unsigned char t) { return tkind[t] == KIND_FUNC; }
static unsigned char islong(unsigned char t) { return tkind[t] == KIND_INT && tbytes[t] == 4; }
/* A value of an unsigned integer type, or of a pointer, compares unsigned. */
static unsigned char isuns(unsigned char t) { return tkind[t] != KIND_INT || !tflag[t]; }

/* pushsize is how many bytes a value of type t takes on the soft stack. */
static unsigned char pushsize(unsigned char t)
{
    if (tkind[t] == KIND_AGG) {
        if (tbytes[t] == 0 || tbytes[t] > 240) {
            fail("struct of a size that cannot go by value");
        }
        return (unsigned char)tbytes[t];
    }
    return (unsigned char)(islong(t) ? 4 : 2);
}

/* promote is the type a char takes in arithmetic. */
static unsigned char promote(unsigned char t)
{
    if (tkind[t] != KIND_INT) {
        return TY_UINT;
    }
    return (unsigned char)(tbytes[t] < 2 ? TY_INT : t);
}

/* usual is the type both sides of an arithmetic operator convert to. */
static unsigned char usual(unsigned char a, unsigned char b)
{
    a = promote(a);
    b = promote(b);
    if (a == TY_ULONG || b == TY_ULONG) {
        return TY_ULONG;
    }
    if (a == TY_LONG || b == TY_LONG) {
        return TY_LONG;
    }
    if (a == TY_UINT || b == TY_UINT) {
        return TY_UINT;
    }
    return TY_INT;
}

/* pointee is the size of what a pointer type points to. */
static unsigned pointee(unsigned char t)
{
    unsigned char e;

    if (!isptr(t)) {
        fail("not a pointer");
    }
    e = ttarget[t];
    if (!isdata(e)) {
        fail("not a pointer to a complete type");
    }
    return tbytes[e];
}

/* findtag looks for a tag from the newest type down to the type first. */
static int findtag(const char* name, unsigned char isunion, unsigned char first)
{
    unsigned char i;

    for (i = ntypes; i > first; ) {
        --i;
        if (tkind[i] == KIND_AGG && (tflag[i] & T_ISUNION) == (isunion ? T_ISUNION : 0) && name[0] != 0 && strcmp(TTAG(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

static unsigned char newagg(const char* name, unsigned char isunion)
{
    unsigned char t = newtype(KIND_AGG, 0);

    tflag[t] = isunion ? T_ISUNION : 0;
    SETTTAG(t, name);
    noteagg(t);
    return t;
}

/* addmember appends a member; members of one aggregate are added in a row. */
static void addmember(unsigned char t, const char* name, unsigned char mt)
{
    unsigned char i;

    if (!isdata(mt)) {
        fail("member of an incomplete type");
    }
    for (i = 0; i < nmem; ++i) {
        if (mowner[i] == t && name[0] != 0 && strcmp(MNAME(i), name) == 0) {
            fail2("duplicate member: ", name);
        }
    }
    if (nmem == MAXMEM) {
        fail("too many members");
    }
    SETMNAME(nmem, name);
    mtype[nmem] = mt;
    mowner[nmem] = t;
    if (tflag[t] & T_ISUNION) {
        SETMOFF(nmem, 0);
        if (tbytes[mt] > tbytes[t]) {
            tbytes[t] = tbytes[mt];
        }
    } else {
        SETMOFF(nmem, tbytes[t]);
        if ((unsigned long)tbytes[t] + tbytes[mt] > 0xFFFFUL) {
            fail("struct too large");
        }
        tbytes[t] += tbytes[mt];
    }
    ++nmem;
}

static int findmember(unsigned char t, const char* name)
{
    unsigned char i;

    for (i = 0; i < nmem; ++i) {
        if (mowner[i] == t && strcmp(MNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}
