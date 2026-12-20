/* sym.c: functions, the parameters and locals of the function being
 * compiled, globals, enum constants, typedef names and goto labels (ADR 0086,
 * 0088, 0089). A name is visible from its declaration to the end of its
 * block; a local's slot is never reused. */

#define MAXFUNCS  40
#define MAXVARS   32
#define MAXGLOBS  40
#define MAXENUMS  32
#define MAXTYPEDEFS 16
#define MAXLABELS 16
#define MAXPARAMS 8

struct func {
    char name[MAXNAME];
    unsigned char nparams;
    unsigned char variadic;
    unsigned char defined;
    unsigned char rtype;
    unsigned char ptypes[MAXPARAMS];
};

static unsigned char pty[MAXPARAMS]; /* the parameter types of the function being declared */
static struct func funcs[MAXFUNCS];
static unsigned newlabel(void);
static unsigned char nfuncs;

static char vname[MAXVARS][MAXNAME];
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

static char gname[MAXGLOBS][2 * MAXNAME];
static unsigned char gtype[MAXGLOBS];
static unsigned char gdefined[MAXGLOBS];
static unsigned goff[MAXGLOBS];       /* 1 + the offset after MCEND of a zeroed global, else 0 */
static unsigned char nglobs;
static unsigned long datasize;        /* bytes of globals, to refuse a program that cannot fit */
static unsigned long bssoff;          /* bytes of zeroed globals, which follow the program */

static char ename[MAXENUMS][MAXNAME];
static long evalue[MAXENUMS];
static unsigned char nenums;

static char tdname[MAXTYPEDEFS][MAXNAME];
static unsigned char tdtype[MAXTYPEDEFS];
static unsigned char ntypedefs;

static char lname[MAXLABELS][MAXNAME];
static unsigned llab[MAXLABELS];
static unsigned char ldef[MAXLABELS];
static unsigned char nlabs;

static int findfunc(const char* name)
{
    unsigned char i;
    for (i = 0; i < nfuncs; ++i) {
        if (strcmp(funcs[i].name, name) == 0) {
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
    unsigned char p;

    if (i < 0) {
        if (nfuncs == MAXFUNCS) {
            fail("too many functions");
        }
        i = nfuncs++;
        strcpy(funcs[i].name, name);
        funcs[i].nparams = curparams;
        funcs[i].variadic = variadic;
        funcs[i].defined = 0;
        funcs[i].rtype = rtype;
        for (p = 0; p < curparams; ++p) {
            funcs[i].ptypes[p] = pty[p];
        }
    } else if (funcs[i].nparams != curparams || funcs[i].variadic != variadic) {
        fail2("conflicting declaration of ", name);
    }
    if (defining) {
        if (funcs[i].defined) {
            fail2("redefined: ", name);
        }
        funcs[i].defined = 1;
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
            if (strcmp(vname[i], name) == 0) {
                fail2("duplicate name: ", name);
            }
        }
    }
    if (nvars == MAXVARS) {
        fail("too many variables");
    }
    if (tkind[type] == KIND_VOID || (isagg(type) && !tdone[type])) {
        fail("a variable cannot have that type");
    }
    strcpy(vname[nvars], name);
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
        if (strcmp(vname[i], name) == 0) {
            fail2("duplicate name: ", name);
        }
    }
    if (nvars == MAXVARS) {
        fail("too many variables");
    }
    strcpy(vname[nvars], name);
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
        if (strcmp(vname[i - 1], name) == 0) {
            return i - 1;
        }
    }
    return -1;
}

/* varref writes the assembler operand for the frame offset of variable v
 * from MCFP. The locals sit at the bottom, then the saved MCFP, then the
 * arguments, the last one lowest; the locals' size is the constant FS_name,
 * defined after the body, so a local may be declared anywhere. */
static void varref(char* buf, unsigned char v)
{
    if (vparam[v]) {
        sprintf(buf, "FS_%s+%u", curfunc, 2 + curpbytes - vpos[v]);
    } else {
        sprintf(buf, "$%02X", vpos[v]);
    }
}

static int findglobal(const char* name)
{
    unsigned char i;
    for (i = 0; i < nglobs; ++i) {
        if (strcmp(gname[i], name) == 0) {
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
        strcpy(gname[i], name);
        gdefined[i] = 0;
    }
    gtype[i] = type;
    if (defining) {
        if (gdefined[i]) {
            fail2("redefined: ", name);
        }
        gdefined[i] = 1;
    }
    return (unsigned char)i;
}

static void addenum(const char* name, long value)
{
    unsigned char i;

    for (i = 0; i < nenums; ++i) {
        if (strcmp(ename[i], name) == 0) {
            fail2("redefined: ", name);
        }
    }
    if (nenums == MAXENUMS) {
        fail("too many enum constants");
    }
    strcpy(ename[nenums], name);
    evalue[nenums++] = value;
}

static int findenum(const char* name)
{
    unsigned char i;
    for (i = 0; i < nenums; ++i) {
        if (strcmp(ename[i], name) == 0) {
            return i;
        }
    }
    return -1;
}

static void addtypedef(const char* name, unsigned char type)
{
    unsigned char i;

    for (i = 0; i < ntypedefs; ++i) {
        if (strcmp(tdname[i], name) == 0) {
            fail2("redefined: ", name);
        }
    }
    if (ntypedefs == MAXTYPEDEFS) {
        fail("too many typedefs");
    }
    strcpy(tdname[ntypedefs], name);
    tdtype[ntypedefs++] = type;
}

static int findtypedef(const char* name)
{
    unsigned char i;
    for (i = 0; i < ntypedefs; ++i) {
        if (strcmp(tdname[i], name) == 0) {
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
        if (strcmp(lname[i], name) == 0) {
            return i;
        }
    }
    if (nlabs == MAXLABELS) {
        fail("too many labels");
    }
    strcpy(lname[nlabs], name);
    llab[nlabs] = newlabel();
    ldef[nlabs] = 0;
    return nlabs++;
}
