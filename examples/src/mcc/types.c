/* types.c: the type table (ADR 0089). A type is a handle (a byte) into it:
 * the integers, void, and the pointers, arrays, structs and unions made on
 * demand. A value of a type of up to 2 bytes lives in MCAC; a long also uses
 * MCHI. */

#define MAXTYPES 48
#define MAXMEM   40

#define KIND_INT  0
#define KIND_VOID 1
#define KIND_PTR  2
#define KIND_ARR  3
#define KIND_AGG  4 /* struct or union */

#define TY_INT   0
#define TY_CHAR  1
#define TY_VOID  2
#define TY_UINT  3
#define TY_SCHAR 4
#define TY_LONG  5
#define TY_ULONG 6
#define TY_FIXED 7

static unsigned char tkind[MAXTYPES];
static unsigned char tsigned[MAXTYPES];
static unsigned tbytes[MAXTYPES];
static unsigned char ttarget[MAXTYPES]; /* a pointer's or array's element */
static unsigned tcount[MAXTYPES];       /* an array's length */
static unsigned char tunion[MAXTYPES];
static unsigned char tdone[MAXTYPES];   /* an aggregate that has been defined */
static char ttag[MAXTYPES][MAXNAME];
static unsigned char ntypes;

static char mname[MAXMEM][MAXNAME];
static unsigned char mtype[MAXMEM];
static unsigned char mowner[MAXMEM]; /* the aggregate a member belongs to */
static unsigned moff[MAXMEM];
static unsigned char nmem;

static void defint(unsigned char t, unsigned char kind, unsigned bytes, unsigned char sgn)
{
    tkind[t] = kind;
    tbytes[t] = bytes;
    tsigned[t] = sgn;
}

static void inittypes(void)
{
    defint(TY_INT, KIND_INT, 2, 1);
    defint(TY_CHAR, KIND_INT, 1, 0);
    defint(TY_VOID, KIND_VOID, 0, 0);
    defint(TY_UINT, KIND_INT, 2, 0);
    defint(TY_SCHAR, KIND_INT, 1, 1);
    defint(TY_LONG, KIND_INT, 4, 1);
    defint(TY_ULONG, KIND_INT, 4, 0);
    ntypes = TY_FIXED;
}

static unsigned char newtype(unsigned char kind, unsigned bytes)
{
    if (ntypes == MAXTYPES) {
        fail("too many types");
    }
    tkind[ntypes] = kind;
    tbytes[ntypes] = bytes;
    tsigned[ntypes] = 0;
    ttarget[ntypes] = 0;
    tcount[ntypes] = 0;
    tunion[ntypes] = 0;
    tdone[ntypes] = 1;
    ttag[ntypes][0] = 0;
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

static unsigned char mkarr(unsigned char t, unsigned n)
{
    unsigned char i;
    unsigned long total;

    if (tkind[t] == KIND_VOID || (tkind[t] == KIND_AGG && !tdone[t])) {
        fail("array of an incomplete type");
    }
    total = (unsigned long)n * tbytes[t];
    if (total > 0xFFFFUL) {
        fail("array too large");
    }
    for (i = TY_FIXED; i < ntypes; ++i) {
        if (tkind[i] == KIND_ARR && ttarget[i] == t && tcount[i] == n) {
            return i;
        }
    }
    i = newtype(KIND_ARR, (unsigned)total);
    ttarget[i] = t;
    tcount[i] = n;
    return i;
}

static unsigned char isint(unsigned char t) { return tkind[t] == KIND_INT; }
static unsigned char isptr(unsigned char t) { return tkind[t] == KIND_PTR; }
static unsigned char isarr(unsigned char t) { return tkind[t] == KIND_ARR; }
static unsigned char isagg(unsigned char t) { return tkind[t] == KIND_AGG; }
static unsigned char islong(unsigned char t) { return tkind[t] == KIND_INT && tbytes[t] == 4; }
/* A value of an unsigned integer type, or of a pointer, compares unsigned. */
static unsigned char isuns(unsigned char t) { return tkind[t] != KIND_INT || !tsigned[t]; }

/* pushsize is how many bytes a value of type t takes on the soft stack. */
static unsigned char pushsize(unsigned char t)
{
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
    if (tkind[e] == KIND_VOID || (isagg(e) && !tdone[e])) {
        fail("not a pointer to a complete type");
    }
    return tbytes[e];
}

static int findtag(const char* name, unsigned char isunion)
{
    unsigned char i;

    for (i = TY_FIXED; i < ntypes; ++i) {
        if (tkind[i] == KIND_AGG && tunion[i] == isunion && strcmp(ttag[i], name) == 0 && name[0] != 0) {
            return i;
        }
    }
    return -1;
}

static unsigned char newagg(const char* name, unsigned char isunion)
{
    unsigned char t = newtype(KIND_AGG, 0);

    tunion[t] = isunion;
    tdone[t] = 0;
    strcpy(ttag[t], name);
    return t;
}

/* addmember appends a member; members of one aggregate are added in a row. */
static void addmember(unsigned char t, const char* name, unsigned char mt)
{
    unsigned char i;

    if (tkind[mt] == KIND_VOID || (isagg(mt) && !tdone[mt])) {
        fail("member of an incomplete type");
    }
    for (i = 0; i < nmem; ++i) {
        if (mowner[i] == t && name[0] != 0 && strcmp(mname[i], name) == 0) {
            fail2("duplicate member: ", name);
        }
    }
    if (nmem == MAXMEM) {
        fail("too many members");
    }
    strcpy(mname[nmem], name);
    mtype[nmem] = mt;
    mowner[nmem] = t;
    if (tunion[t]) {
        moff[nmem] = 0;
        if (tbytes[mt] > tbytes[t]) {
            tbytes[t] = tbytes[mt];
        }
    } else {
        moff[nmem] = tbytes[t];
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
        if (mowner[i] == t && strcmp(mname[i], name) == 0) {
            return i;
        }
    }
    return -1;
}
