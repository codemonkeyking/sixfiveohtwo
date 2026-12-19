/* sym.c: function declarations, and the parameters and locals of the
 * function being compiled (ADR 0086). Every parameter and local is a
 * 16-bit slot in the frame. */

#define MAXFUNCS 40
#define MAXVARS  24

struct func {
    char name[MAXNAME];
    unsigned char nparams;
    unsigned char variadic;
    unsigned char defined;
};

static struct func funcs[MAXFUNCS];
static unsigned char nfuncs;

static char vname[MAXVARS][MAXNAME];
static unsigned char vparam[MAXVARS]; /* 1 for a parameter */
static unsigned char vidx[MAXVARS];   /* its number among parameters or locals */
static unsigned char vchar[MAXVARS];  /* 1 for a plain char */
static unsigned char nvars;
static unsigned char curparams;
static unsigned char curlocals;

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
static int declfunc(const char* name, unsigned char nparams, unsigned char variadic, unsigned char defining)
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
}

static void addvar(const char* name, unsigned char isparam, unsigned char isch)
{
    unsigned char i;

    if (name[0] != 0) {
        for (i = 0; i < nvars; ++i) {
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
    vchar[nvars] = isch;
    if (isparam) {
        vidx[nvars] = curparams++;
    } else {
        vidx[nvars] = curlocals++;
    }
    ++nvars;
}

static int findvar(const char* name)
{
    unsigned char i;
    if (name[0] == 0) {
        return -1;
    }
    for (i = 0; i < nvars; ++i) {
        if (strcmp(vname[i], name) == 0) {
            return i;
        }
    }
    return -1;
}

/* varoff is the frame offset of variable v from MCFP: the locals sit at the
 * bottom, then the saved MCFP, then the arguments, the last one lowest. */
static unsigned char varoff(unsigned char v)
{
    if (vparam[v]) {
        return (unsigned char)(2 * curlocals + 2 + 2 * (curparams - 1 - vidx[v]));
    }
    return (unsigned char)(2 * vidx[v]);
}
