/* sym.c: functions, the parameters and locals of the function being
 * compiled, globals, enum constants, typedef names and goto labels (ADR 0086,
 * 0088, 0089). A name is visible from its declaration to the end of its
 * block; a local's slot is never reused. */

#define MAXFUNCS  210 /* counts are 8-bit, and 255 marks "none"; mcc must fit below the resident shell (ADR 0110) */
#define MAXVARS   32
#define MAXGLOBS  210
#define MAXENUMS  64
#define MAXTYPEDEFS 32
#define MAXLABELS 16
#define MAXPARAMS 9 /* fsig has room for 15 */

/* A function costs two bytes: fsig holds nparams in bits 0-3, variadic in bit 4
 * in bit 5 whether the function is in the segment being written (ADR 0130), in bit
 * 6 whether it stays in main memory (ADR 0131),
 * and frtype the return type in bits 0-6 with defined in bit 7. mcc must fit below
 * the resident shell (ADR 0110). */
#define FNPARAMS(i)   (fsig[i] & 15)
#define FVARIADIC(i)  ((fsig[i] >> 4) & 1)
#define FDEFINED(i)   (frtype[i] >> 7)
#define FNEAR(i)      (fsig[i] & 96) /* a plain JSR reaches it */
#define FRTYPE(i)     (frtype[i] & 127)

static unsigned char pty[MAXPARAMS]; /* the parameter types of the function being declared */
static unsigned char fsig[MAXFUNCS];
static unsigned char frtype[MAXFUNCS];
static unsigned newlabel(void);
static unsigned char nfuncs;

static unsigned char vparam[MAXVARS]; /* 1 for a parameter */
static unsigned vpos[MAXVARS];        /* a local's offset, or the bytes of parameters up to and including a parameter */
static unsigned char vtype[MAXVARS];
static unsigned char vglob[MAXVARS];  /* 1 + the global of a static local, else 0 */
static unsigned char nvars;
static unsigned char curparams;       /* parameters declared */
static unsigned curpbytes;            /* ... and their bytes on the soft stack */
static unsigned curlocals;            /* bytes of locals */
static unsigned char scopestart;      /* the first variable of the innermost block */
static char curfunc[MAXNAME];

static unsigned char gtype[MAXGLOBS];
static unsigned char gdef[(MAXGLOBS + 7) / 8]; /* a bit for each global that is defined */
static unsigned char nglobs;
static unsigned long datasize;        /* bytes of globals, to refuse a program that cannot fit */
static unsigned long bssoff;          /* bytes of zeroed globals, which follow the program */

static unsigned char nenums;

static unsigned char tdtype[MAXTYPEDEFS];
static unsigned char ntypedefs;

static unsigned llab[MAXLABELS];
static unsigned char ldef[MAXLABELS];
static unsigned char nlabs;

static int findfunc(const char* name)
{
    unsigned char i;
    for (i = 0; i < nfuncs; ++i) {
        if (strcmp(FNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

/* declfunc records a prototype or a definition and returns its index. The
 * parameter types are those of the current function's parameters. */
static int declfunc(const char* name, unsigned char variadic, unsigned char defining, unsigned char rtype)
{
    int i = findfunc(name);

    if (i < 0) {
        if (nfuncs == MAXFUNCS) {
            fail("too many functions");
        }
        if (rtype > 127) {
            fail("too many types"); /* frtype has 7 bits for it */
        }
        i = nfuncs++;
        SETFNAME(i, name);
        fsig[i] = (unsigned char)(curparams | (variadic ? 16 : 0) | (depth > 1 ? 64 : 0)); /* the library stays */
        frtype[i] = rtype;
        bankput(pty, NM_PTYS + i * MAXPARAMS, MAXPARAMS);
    } else if (FNPARAMS(i) != curparams || FVARIADIC(i) != variadic) {
        fail2("conflicting declaration of ", name);
    }
    if (defining) {
        if (FDEFINED(i)) {
            fail2("redefined: ", name);
        }
        frtype[i] |= 128;
    }
    return i;
}

static void resetvars(void)
{
    nvars = 0;
    curparams = 0;
    curpbytes = 0;
    curlocals = 0;
    scopestart = 0;
    nlabs = 0;
}

/* addvar declares a name in the innermost block and returns its index; an
 * empty name is a hidden slot. */
static unsigned char addvar(const char* name, unsigned char isparam, unsigned char type)
{
    unsigned char i;
    unsigned size;

    if (name[0] != 0) {
        for (i = scopestart; i < nvars; ++i) {
            if (strcmp(VNAME(i), name) == 0) {
                fail2("duplicate name: ", name);
            }
        }
    }
    if (nvars == MAXVARS) {
        fail("too many variables");
    }
    if (tkind[type] == KIND_VOID || (isagg(type) && !(tflag[type] & T_ISDONE))) {
        fail("a variable cannot have that type");
    }
    SETVNAME(nvars, name);
    vparam[nvars] = isparam;
    vtype[nvars] = type;
    vglob[nvars] = 0;
    if (isparam) {
        if (isagg(type)) {
            fail("unsupported: struct by value");
        }
        if (curparams == MAXPARAMS) {
            fail("too many parameters");
        }
        pty[curparams++] = type;
        curpbytes += pushsize(type);
        vpos[nvars] = curpbytes;
    } else {
        size = (tbytes[type] + 1) & ~1u;
        vpos[nvars] = curlocals;
        curlocals += size;
    }
    if (curlocals + 2 + curpbytes > 250) {
        fail("too many variables for one function");
    }
    return nvars++;
}

/* addalias declares a name for a global, as a static local does. */
static void addalias(const char* name, unsigned char g)
{
    unsigned char i;

    for (i = scopestart; i < nvars; ++i) {
        if (strcmp(VNAME(i), name) == 0) {
            fail2("duplicate name: ", name);
        }
    }
    if (nvars == MAXVARS) {
        fail("too many variables");
    }
    SETVNAME(nvars, name);
    vparam[nvars] = 0;
    vtype[nvars] = gtype[g];
    vglob[nvars] = (unsigned char)(g + 1);
    vpos[nvars] = 0;
    ++nvars;
}

static int findvar(const char* name)
{
    unsigned char i;
    if (name[0] == 0) {
        return -1;
    }
    for (i = nvars; i > 0; --i) {
        if (strcmp(VNAME(i - 1), name) == 0) {
            return i - 1;
        }
    }
    return -1;
}

/* varref writes an instruction whose operand is the frame offset of variable v
 * from MCFP. The locals sit at the bottom, then the saved MCFP, then the
 * arguments, the last one lowest; the locals' size is the constant FS_name,
 * defined after the body, so a local may be declared anywhere. */
static void varref(const char* op, unsigned char v)
{
    if (vparam[v]) {
        fprintf(outf, "  %s #FS_%s+%u\n", op, curfunc, 2 + curpbytes - vpos[v]);
    } else {
        fprintf(outf, "  %s #$%02X\n", op, vpos[v]);
    }
}

static int findglobal(const char* name)
{
    unsigned char i;
    for (i = 0; i < nglobs; ++i) {
        if (strcmp(GNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

/* addglobal records a global, or finds the one an extern declared. */
static unsigned char addglobal(const char* name, unsigned char type, unsigned char defining)
{
    int i = findglobal(name);

    if (i < 0) {
        if (nglobs == MAXGLOBS) {
            fail("too many globals");
        }
        i = nglobs++;
        SETGNAME(i, name);
        gdef[i >> 3] &= (unsigned char)~(1 << (i & 7));
        SETGOFF(i, 0);
    }
    gtype[i] = type;
    if (defining) {
        if (gdef[i >> 3] & (1 << (i & 7))) {
            fail2("redefined: ", name);
        }
        gdef[i >> 3] |= (unsigned char)(1 << (i & 7));
    }
    return (unsigned char)i;
}

static void addenum(const char* name, long value)
{
    unsigned char i;

    for (i = 0; i < nenums; ++i) {
        if (strcmp(ENAME(i), name) == 0) {
            fail2("redefined: ", name);
        }
    }
    if (nenums == MAXENUMS) {
        fail("too many enum constants");
    }
    SETENAME(nenums, name);
    SETEVALUE(nenums++, value);
}

static int findenum(const char* name)
{
    unsigned char i;
    for (i = 0; i < nenums; ++i) {
        if (strcmp(ENAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

static void addtypedef(const char* name, unsigned char type)
{
    unsigned char i;

    for (i = 0; i < ntypedefs; ++i) {
        if (strcmp(TDNAME(i), name) == 0) {
            fail2("redefined: ", name);
        }
    }
    if (ntypedefs == MAXTYPEDEFS) {
        fail("too many typedefs");
    }
    SETTDNAME(ntypedefs, name);
    tdtype[ntypedefs++] = type;
}

static int findtypedef(const char* name)
{
    unsigned char i;
    for (i = 0; i < ntypedefs; ++i) {
        if (strcmp(TDNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

/* findlabel returns the label number of a goto label, making one on first
 * mention. */
static unsigned char findlabel(const char* name)
{
    unsigned char i;

    for (i = 0; i < nlabs; ++i) {
        if (strcmp(LNAME(i), name) == 0) {
            return i;
        }
    }
    if (nlabs == MAXLABELS) {
        fail("too many labels");
    }
    SETLNAME(nlabs, name);
    llab[nlabs] = newlabel();
    ldef[nlabs] = 0;
    return nlabs++;
}
