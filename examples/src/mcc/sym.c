/* sym.c: functions, the parameters and locals of the function being
 * compiled, globals, enum constants, typedef names and goto labels (ADR 0086,
 * 0088, 0089). A name is visible from its declaration to the end of its
 * block; a local's slot is never reused. */

#define MAXFUNCS  254 /* counts are 8-bit, and 255 marks "none" */
#define MAXVARS   32
#define MAXGLOBS  254
#define MAXENUMS  64
#define MAXTYPEDEFS 32
#define MAXLABELS 16

/* A function has two bytes under the ROM (names.c, ADR 0158). FSIG holds nparams
 * in bits 0-3 and variadic in bit 4. FRTYPES holds the return type in bits 0-6, with
 * defined in bit 7. */
#define FSIG(i)       hibyte(HI_FSIG + (i))
#define SETFSIG(i, v) SETHIBYTE(HI_FSIG + (i), (v))
#define FRTYPES(i)    hibyte(HI_FRTYPE + (i))
#define SETFRTYPES(i, v) SETHIBYTE(HI_FRTYPE + (i), (v))
#define FNPARAMS(i)   (FSIG(i) & 15)
#define FVARIADIC(i)  ((FSIG(i) >> 4) & 1)
#define FDEFINED(i)   (FRTYPES(i) >> 7)
#define FRTYPE(i)     (FRTYPES(i) & 127)
#define GTYPE(i)      hibyte(HI_GTYPE + (i))
#define SETGTYPE(i, v) SETHIBYTE(HI_GTYPE + (i), (v))
#define GDEFINED(i)   hibyte(HI_GDEF + (i))
#define G_ZERO 1 /* defined without an initializer */
#define G_INIT 2 /* defined with one */
#define G_USED 4
#define SETGDEFINED(i, v) SETHIBYTE(HI_GDEF + (i), (v))

static unsigned char pty[SIGSIZE]; /* how the function being declared is called; [0] is set last */
static unsigned char nfuncs;
static unsigned char fhash[MAXFUNCS];

static unsigned char vhash[MAXVARS];
static unsigned char vused[MAXVARS];
static unsigned vline[MAXVARS];
static unsigned char vparam[MAXVARS]; /* 1 for a parameter */
static unsigned char vtype[MAXVARS];
static unsigned char vglob[MAXVARS];  /* 1 + the global of a static local, else 0 */
static unsigned char vreg[MAXVARS];   /* 1 for one that is declared register */
static unsigned char wantreg;         /* the next variable is to be one */
static unsigned char nvars;
static unsigned char curparams;       /* parameters declared */
static unsigned char scopestart;      /* the first variable of the innermost block */
static char curfunc[MAXNAME];

static unsigned char nglobs;
static unsigned char ghash[MAXGLOBS];
static unsigned long datasize;        /* bytes of globals, to refuse a program that cannot fit */
static unsigned long bssoff;          /* bytes of zeroed globals, which follow the program */

static unsigned char nenums;
static unsigned char enumscope;       /* the first one of the innermost block */

static unsigned char tdtype[MAXTYPEDEFS];
static unsigned char ntypedefs;
static unsigned char tdscope;

static unsigned llab[MAXLABELS];
static unsigned char ldef[MAXLABELS];
static unsigned char nlabs;

static int findfunc(const char* name)
{
    unsigned char i;
    unsigned char h = hash(name);

    for (i = 0; i < nfuncs; ++i) {
        if (fhash[i] == h && strcmp(FNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

/* declfunc records a prototype or a definition and returns its index. A () says
 * nothing about a function that is known, and may be told more later. */
static int declfunc(const char* name, const unsigned char* sig, unsigned char defining, unsigned char rtype)
{
    int i = findfunc(name);
    unsigned char old = 0;
    unsigned char how = (unsigned char)(sig[0] & 31);

    if (i < 0) {
        if (nfuncs == MAXFUNCS) {
            fail("too many functions");
        }
        i = nfuncs++;
        fhash[i] = hash(name);
        SETFNAME(i, name);
        SETFRTYPES(i, 0);
        wb(IR_FUNC);
        wb((unsigned char)i);
        wtext(name);
        wb((unsigned char)(depth > 1));
    } else {
        old = FSIG(i);
        if (!defining && (sig[0] & SIG_NONE)) {
            return i;
        }
        if ((old & 31) != how && ((old & 31) != 0 || FDEFINED(i))) {
            fail2("conflicting declaration of ", name);
        }
    }
    if (rtype > 127) {
        fail("too many types"); /* FRTYPES has 7 bits for it */
    }
    if (!FDEFINED(i)) {
        SETFSIG(i, how);
        SETFRTYPES(i, (unsigned char)(rtype | (defining ? 128 : 0)));
        hiput(sig + 1, HI_PTYS + i * MAXPARAMS, MAXPARAMS);
    } else if (defining) {
        fail2(redefined, name);
    }
    return i;
}

static int findvar(const char* name);

/* newvar takes a slot for a name of the innermost block. */
static void newvar(const char* name)
{
    if (name[0] != 0 && findvar(name) >= scopestart) {
        fail2("duplicate name: ", name);
    }
    if (nvars == MAXVARS) {
        fail("too many variables");
    }
    SETVNAME(nvars, name);
    vhash[nvars] = hash(name);
    vused[nvars] = 0;
    vline[nvars] = errline;
}

/* unused warns of the locals from the index first that no expression names. */
static void unused(unsigned char first)
{
    char* name;

    for (; first < nvars; ++first) {
        if (!vused[first] && vparam[first] != 1) {
            name = VNAME(first);
            if (name[0] != 0) {
                warn(vline[first], "unused variable: ", name);
            }
        }
    }
}

/* wvar writes the record of a variable. */
static void wvar(unsigned char op, unsigned char v)
{
    wb(op);
    wb(v);
    wtype(vtype[v]);
    wb(vreg[v]);
    notetype(VNAME(v), vtype[v]);
    wb(0);
}

/* addvar declares a name in the innermost block and returns its index; an
 * empty name is a hidden slot. The parameters are written when the body comes. */
static unsigned char addvar(const char* name, unsigned char isparam, unsigned char type)
{
    newvar(name);
    if (!isdata(type)) {
        fail("a variable cannot have that type");
    }
    vparam[nvars] = isparam;
    vtype[nvars] = type;
    vglob[nvars] = 0;
    vreg[nvars] = wantreg;
    wantreg = 0;
    if (isparam) {
        if (curparams == MAXPARAMS) {
            fail("too many parameters");
        }
        pty[++curparams] = type;
    } else {
        wvar(IR_LOCAL, nvars);
    }
    return nvars++;
}

/* addalias declares a name for a global, as a static local does. */
static void addalias(const char* name, unsigned char g)
{
    newvar(name);
    vparam[nvars] = 0;
    vtype[nvars] = GTYPE(g);
    vreg[nvars] = 0;
    vglob[nvars] = (unsigned char)(g + 1);
    note('v', nvars, name, vtype[nvars], g);
    ++nvars;
}

static int findvar(const char* name)
{
    unsigned char i;
    unsigned char h = hash(name);

    for (i = nvars; i > 0; ) {
        --i;
        if (vhash[i] == h && strcmp(VNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

static int findglobal(const char* name)
{
    unsigned char i;
    unsigned char h = hash(name);

    for (i = 0; i < nglobs; ++i) {
        if (ghash[i] == h && strcmp(GNAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

/* addglobal records a global, or finds the one that is declared. how is 0 for
 * extern, else G_ZERO or G_INIT. It may be defined again, once with a value. */
static unsigned char addglobal(const char* name, unsigned char type, unsigned char how)
{
    int i = findglobal(name);

    if (i < 0) {
        if (nglobs == MAXGLOBS) {
            fail("too many globals");
        }
        i = nglobs++;
        ghash[i] = hash(name);
        SETGNAME(i, name);
        wb(IR_GLOBAL);
        wb((unsigned char)i);
        wtext(name);
        SETGDEFINED(i, 0);
        SETGOFF(i, 0);
        SETGTYPE(i, type);
    } else if (GTYPE(i) != type) {
        fail2("conflicting declaration of ", name);
    }
    if (GDEFINED(i) & how & G_INIT) {
        fail2(redefined, name);
    }
    if (how == G_INIT) {
        SETGOFF(i, 0); /* its place among the zeroed ones stays empty */
    } else if (how == G_ZERO && !(GDEFINED(i) & (G_ZERO | G_INIT))) {
#if ALIGNMENT > 1
        bssoff = (bssoff + 1) & ~1ul;
#endif
        SETGOFF(i, (unsigned)bssoff + 1);
        bssoff += tbytes[type];
        datasize += tbytes[type];
    }
    SETGDEFINED(i, GDEFINED(i) | how);
    return (unsigned char)i;
}

static void addenum(const char* name, long value)
{
    unsigned char i;

    for (i = enumscope; i < nenums; ++i) {
        if (strcmp(ENAME(i), name) == 0) {
            fail2(redefined, name);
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
    for (i = nenums; i > 0; ) {
        --i;
        if (strcmp(ENAME(i), name) == 0) {
            return i;
        }
    }
    return -1;
}

static void addtypedef(const char* name, unsigned char type)
{
    unsigned char i;

    for (i = tdscope; i < ntypedefs; ++i) {
        if (strcmp(TDNAME(i), name) == 0) {
            fail2(redefined, name);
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
    for (i = ntypedefs; i > 0; ) {
        --i;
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
