/* frame.c: what the second half of the compiler keeps of functions, globals and the
 * variables of the function being written (ADR 0206), and where these are. */

#define NM_FUNCS 0x0000 /* 254 functions, in bank 2 */
#define NM_GLOBS 0x2000 /* 254 globals, to 0x3FC0 */
#define FNAME(i) nmget(NMSLOT(NM_FUNCS, i))
#define GNAME(i) nmget(NMSLOT(NM_GLOBS, i))

#define MAXFUNCS 255
#define MAXVARS  32

/* The bytes of a type of ir.c, and whether it is signed. */
static const unsigned char csize[] = {2, 1, 0, 2, 1, 4, 4, 2, 0};
static const unsigned char csigned[] = {1, 0, 0, 0, 1, 1, 0, 0, 0};
#define TY_INT   0 /* as in types.c */
#define TY_UINT  3
#define TY_LONG  5
#define TY_ULONG 6
#define islong(t) (csize[t] == 4)
#define isuns(t)  (!csigned[t])
static unsigned bsize; /* the bytes of the block whose type was read last */

static unsigned char fflag[MAXFUNCS];
static unsigned char nfuncs;
#define F_DEFINED  1
#define F_NEAR     32  /* in the segment being written (ADR 0130) */
#define F_RESIDENT 64  /* stays in main memory (ADR 0131) */
#define F_POINTED  128 /* its address is taken (ADR 0162) */

/* A large array or struct is below the frame, so that the others stay in reach
 * of an 8-bit offset (ADR 0174). */
#define V_PARAM 1
#define V_LARGE 2
#define LARGE    64   /* more bytes than this are large */
#define MAXLARGE 1024 /* of all large ones: the soft stack has 2048 */
static unsigned char vtype[MAXVARS];
static unsigned vsize[MAXVARS];
static unsigned char vparam[MAXVARS]; /* V_PARAM, V_LARGE or 0 */
static unsigned vpos[MAXVARS];        /* a local's offset, or the bytes of parameters or large ones up to and including this one */
static unsigned char vreg[MAXVARS];   /* the address in zero page of a register variable, else 0 */
#define REGS    0x60 /* where they are */
#define MAXREGS 8
static unsigned char mostregs;        /* the most of them at once in the function */
static unsigned char nvars;
static unsigned char curparams;
static unsigned curpbytes;            /* the bytes of the parameters on the soft stack */
static unsigned curlocals;            /* bytes of locals */
static unsigned curlarge;             /* bytes of large ones */
static char curfunc[MAXNAME];
static unsigned char infunc;          /* between IR_BEGIN and IR_FINISH */

/* varref writes an instruction whose operand is the frame offset of variable v
 * from MCFP. The locals sit at the bottom, then the saved MCFP, then the
 * arguments, the last one lowest; the locals' size is the constant FS_name,
 * defined after the body, so a local may be declared anywhere. */
static void varref(const char* op, unsigned char v)
{
    if (vparam[v] == V_PARAM) {
        fprintf(outf, "  %s #FS_%s+%u\n", op, curfunc, 2 + curpbytes - vpos[v]);
    } else {
        fprintf(outf, "  %s #$%02X\n", op, vpos[v]);
    }
}

/* place gives variable v, of a type and size that are known, a register or room in the
 * frame. */
static void place(unsigned char v, unsigned char wantreg, unsigned char bytes)
{
    unsigned char i;
    unsigned char regs = 1;
    unsigned size = vsize[v];

    vreg[v] = 0;
    if (wantreg && size <= 2 && vtype[v] != IR_BLOCK) {
        for (i = 0; i < v; ++i) {
            regs += vreg[i] != 0;
        }
        if (regs <= MAXREGS) {
            vreg[v] = (unsigned char)(REGS + 2 * (regs - 1));
            if (regs > mostregs) {
                mostregs = regs;
            }
        }
    }
    if (vparam[v]) {
        curpbytes += bytes;
        vpos[v] = curpbytes;
    } else if (size > LARGE) {
        if (size > MAXLARGE - curlarge) {
            fail("too many variables for one function");
        }
        curlarge += size;
        vparam[v] = V_LARGE;
        vpos[v] = curlarge;
    } else if (vreg[v]) {
        vpos[v] = 0;
    } else {
        vpos[v] = curlocals;
        curlocals += (size + 1) & ~1u;
    }
    if (curlocals + 2 * mostregs + 2 + curpbytes > 250) {
        fail("too many variables for one function");
    }
}
