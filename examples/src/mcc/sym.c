/* sym.c: function declarations, and the parameters and locals of the
 * function being compiled (ADR 0086, 0088). Every parameter and local is a
 * 16-bit slot in the frame. A type is its base (0 int, 1 char, 2 void) plus
 * 4 for each '*'. A name is visible from its declaration to the end of its
 * block; its slot is never reused. */

#define MAXFUNCS 40
#define MAXVARS  32
#define TY_INT   0
#define TY_CHAR  1
#define TY_VOID  2

struct func {
    char name[MAXNAME];
    unsigned char nparams;
    unsigned char variadic;
    unsigned char defined;
    unsigned char rtype;
};

static struct func funcs[MAXFUNCS];
static unsigned char nfuncs;

static char vname[MAXVARS][MAXNAME];
static unsigned char vparam[MAXVARS]; /* 1 for a parameter */
static unsigned char vidx[MAXVARS];   /* its number among parameters or locals */
static unsigned char vtype[MAXVARS];  /* its type */
static unsigned char nvars;
static unsigned char curparams;
static unsigned char curlocals;
static unsigned char scopestart; /* the first variable of the innermost block */
static char curfunc[MAXNAME];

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

/* declfunc records a prototype or a definition and returns its index. */
static int declfunc(const char* name, unsigned char nparams, unsigned char variadic, unsigned char defining, unsigned char rtype)
{
    int i = findfunc(name);

    if (i < 0) {
        if (nfuncs == MAXFUNCS) {
            fail("too many functions");
        }
        i = nfuncs++;
        strcpy(funcs[i].name, name);
        funcs[i].nparams = nparams;
        funcs[i].variadic = variadic;
        funcs[i].defined = 0;
        funcs[i].rtype = rtype;
    } else if (funcs[i].nparams != nparams || funcs[i].variadic != variadic) {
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
    curlocals = 0;
    scopestart = 0;
}

/* addvar declares a name in the innermost block and returns its index; an
 * empty name is a hidden slot. */
static unsigned char addvar(const char* name, unsigned char isparam, unsigned char type)
{
    unsigned char i;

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
    strcpy(vname[nvars], name);
    vparam[nvars] = isparam;
    vtype[nvars] = type;
    if (isparam) {
        vidx[nvars] = curparams++;
    } else {
        vidx[nvars] = curlocals++;
    }
    if (2 * (unsigned)curlocals + 2 + 2 * (unsigned)curparams > 250) {
        fail("too many variables for one function");
    }
    return nvars++;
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
        sprintf(buf, "FS_%s+%u", curfunc, 2 + 2 * (curparams - 1 - vidx[v]));
    } else {
        sprintf(buf, "$%02X", 2 * vidx[v]);
    }
}
