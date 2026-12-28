/* gen.c: 6502 assembly text for each construct (ADR 0086, 0089, 0091). A
 * value of up to 2 bytes lives in MCAC, a long in MCAC and MCHI; an operator's
 * left operand is pushed on the soft stack, 2 bytes or 4. See lib/mcc/crt.asm
 * for the calling convention.
 *
 * A constant or an address is not written at once: it stays pending until the
 * next construct, which either fuses with it (a push, a byte operand, a load
 * through the address, or an offset or index added to it) or writes it out
 * first with g_flush. A push waits too
 * (lazy), so an operator whose right side is a byte constant needs none: MCAC
 * still holds the left side, and MCxxC works on it there. What changes the value
 * at hand but is often not needed, a cut to a byte or a !, waits behind both
 * (late). Every function that reads or changes MCAC, or ends a straight run of
 * code, calls g_flush. */

/* dry is set while parsing the operand of sizeof: nothing is written. */
static unsigned char dry;

/* Overlay mode (mcc -overlay, ADR 0091): each function goes into a segment of
 * about segcap bytes, which waits in aux memory or in the image file and runs
 * from a window in main memory. With mcc -paged they all wait in the file. segest counts the bytes written to the
 * segment so far, from the size each g_ function writes. */
#define MAXSEG   32
#define FILESEG  6     /* from here on a segment stays in the image file (ADR 0130) */
#define SEGCAP   16000
#define FUNCMAX  20800 /* estimated bytes: a function may not be larger than the window */
static unsigned char overlay;
static unsigned char want;     /* what the last pragma asked for, until the next function */
static unsigned char resident; /* functions go to main memory */
#define PAGED    1
#define RESIDENT 2
static unsigned segcap = SEGCAP;
static int curseg = -1;
static unsigned char nseg;
static unsigned segest;
static unsigned funcest; /* segest at the start of the function being written */

#define PEND_NONE  0
#define PEND_CONST 1
#define PEND_STR   2
#define PEND_GLOB  3
#define PEND_LOC   4 /* the word in local v & 255, plus v >> 8 */
#define PEND_LOCB  5 /* the byte in local v, which is unsigned */
#define PEND_GW    6 /* the word in a global, v bytes from its start */
#define PEND_GB    7 /* the byte there, which is unsigned */

/* A pending value: a constant v, string v, the address of a global plus v, or
 * the value of a local or global.
 * g_hold keeps one aside while other code is written. */
struct hold {
    unsigned char kind;
    unsigned v;
    char name[MAXNAME];
};
static struct hold pnd;
#define pend     pnd.kind
#define pendv    pnd.v
#define pendglob pnd.name
static unsigned char lazy;    /* MCAC is to be pushed, before what is pending */

/* What is still to be done to the value at hand, which may be pending itself
 * unless it is a constant or an address. */
#define LATE_LOW  1 /* keep its low byte */
#define LATE_SEXT 2 /* extend the sign of its low byte */
#define LATE_BOOL 3 /* make it 0 or 1 */
#define LATE_NOT  4 /* make it 1 or 0 */
static unsigned char late;
static unsigned char truth;    /* MCAC is 0 or 1, and the zero flag has it too */
static unsigned char compares; /* the next helper leaves it like that */

static unsigned char streams; /* the program opens files */

/* uses notes that a function is called or pointed to. */
static void uses(const char* name)
{
    if (strcmp(name, "fopen") == 0 || strcmp(name, "mcstdin") == 0) {
        streams = 1;
    }
}

static void g_addoff(unsigned off);

static void g_unlazy(void)
{
    if (lazy) {
        lazy = 0;
        segest += 3;
        fputs("  JSR MCPUSH\n", outf);
    }
}

/* g_loc calls a helper for the pending local: Y is its slot, and for the MCP
 * helpers, which go on from the pointer in it, X is what to add. */
static void g_loc(struct hold* h, const char* helper)
{
    segest += 5;
    varref("LDY", (unsigned char)h->v);
    if (helper[2] == 'P') {
        segest += 2;
        fprintf(outf, "  LDX #$%02X\n", h->v >> 8);
    }
    fprintf(outf, "  JSR %s\n", helper);
}

/* g_abs writes an instruction for the byte off bytes past a held address. */
static void g_abs(const char* op, struct hold* h, unsigned off)
{
    segest += 3;
    off += h->v;
    if (h->kind == PEND_CONST) {
        fprintf(outf, "  %s$%04X\n", op, off);
    } else {
        fprintf(outf, "  %sGV_%s+%u\n", op, h->name, off);
    }
}

/* g_gval writes instructions for the bytes of the pending global: op for the
 * low one, and for a word also op2 for the high one. */
static void g_gval(const char* op, const char* op2)
{
    g_abs(op, &pnd, 0);
    if (pend == PEND_GW) {
        g_abs(op2, &pnd, 1);
    }
}

static const char* latefn[] = {0, "LOW", "SEXT", "BOOL", "LNOT"};

/* g_flush writes what is pending, so that the value at hand is in MCAC. A small
 * constant takes a call, as that is shorter. */
static void g_flush(void)
{
    truth = 0;
    g_unlazy();
    if (pend != PEND_NONE && pend != PEND_LOC && pend != PEND_LOCB) {
        segest += pend >= PEND_LOC ? 3 : pend == PEND_CONST && pendv < 256 ? 5 : 8;
    }
    if (pend == PEND_GW || pend == PEND_GB) {
        g_gval("LDA ", "LDX ");
        fputs(pend == PEND_GW ? "  JSR MCKW\n" : "  JSR MCKB\n", outf);
    } else if (pend >= PEND_LOC) {
        g_loc(&pnd, pend == PEND_LOCB ? "MCLVB" : pendv < 256 ? "MCLVW" : "MCPLA");
    } else if (pend == PEND_CONST && pendv < 2) {
        fputs(pendv ? "  JSR MCKO\n" : "  JSR MCKZ\n", outf);
    } else if (pend == PEND_CONST && pendv < 256) {
        fprintf(outf, "  LDA #$%02X\n  JSR MCKB\n", pendv);
    } else if (pend == PEND_CONST) {
        fprintf(outf, "  LDA #$%02X\n  STA MCAC\n  LDA #$%02X\n  STA MCACH\n", pendv & 0xFF, pendv >> 8);
    } else if (pend == PEND_STR) {
        fprintf(outf, "  LDA #<S_%u\n  STA MCAC\n  LDA #>S_%u\n  STA MCACH\n", pendv, pendv);
    } else if (pend == PEND_GLOB) {
        fprintf(outf, "  LDA #<GV_%s+%u\n  STA MCAC\n  LDA #>GV_%s+%u\n  STA MCACH\n", pendglob, pendv, pendglob, pendv);
    }
    pend = PEND_NONE;
    if (late) {
        segest += 3;
        fprintf(outf, "  JSR MC%s\n", latefn[late]);
        truth = late >= LATE_BOOL;
        late = 0;
    }
}

/* g_drop forgets the value at hand, which nothing uses. */
static void g_drop(void)
{
    if (!dry) {
        pend = PEND_NONE;
        late = 0;
        truth = 0;
    }
}

/* g_byte adds a byte to the .byte line being written, and g_endbytes ends that
 * line. asm reads line by line, so tables and strings have 32 on each. */
static unsigned char rowlen;

static void g_endbytes(void)
{
    if (rowlen != 0) {
        rowlen = 0;
        fputc('\n', outf);
    }
}

static void g_byte(unsigned char b)
{
    static const char hex[] = "0123456789ABCDEF";

    fputs(rowlen == 0 ? "  .byte $" : ",$", outf);
    fputc(hex[b >> 4], outf);
    fputc(hex[b & 15], outf);
    if (++rowlen == 32) {
        g_endbytes();
    }
}

/* g_pendword writes the pending operand as a word: .byte lo, hi. */
static void g_pendword(void)
{
    if (pend == PEND_CONST) {
        fprintf(outf, "  .byte $%02X, $%02X\n", pendv & 0xFF, pendv >> 8);
    } else if (pend == PEND_STR) {
        fprintf(outf, "  .byte <S_%u, >S_%u\n", pendv, pendv);
    } else {
        fprintf(outf, "  .byte <GV_%s+%u, >GV_%s+%u\n", pendglob, pendv, pendglob, pendv);
    }
}

/* g_hold takes an address that is known out of the way, so that it needs no
 * push, and returns 1; or returns 0. */
static unsigned char g_hold(struct hold* h)
{
    if (dry || late || (pend != PEND_GLOB && pend != PEND_CONST && pend != PEND_LOC)) {
        return 0;
    }
    g_unlazy();
    *h = pnd;
    pend = PEND_NONE;
    return 1;
}

/* g_index adds the value at hand to a held address. */
static void g_index(struct hold* h)
{
    unsigned n;

    if (pend == PEND_CONST) {
        n = pendv;
        pnd = *h;
        g_addoff(n);
        return;
    }
    g_flush();
    if (h->kind == PEND_LOC) {
        g_loc(h, "MCPIX");
        return;
    }
    g_abs("LDA #<", h, 0);
    g_abs("LDX #>", h, 0);
    fputs("  JSR MCADAX\n", outf);
}

/* g_lowflush is g_flush before a store of size bytes. A cut to the byte that is
 * stored still waits after it. */
static void g_lowflush(unsigned size)
{
    unsigned char cut = 0;

    if (size == 1 && (late == LATE_LOW || late == LATE_SEXT)) {
        cut = late;
        late = 0;
    }
    g_flush();
    late = cut;
}

/* g_storeat stores the value at hand, of size 1 or 2, at a held address. */
static void g_storeat(struct hold* h, unsigned size)
{
    if (h->kind == PEND_LOC) {
        g_lowflush(size);
        g_loc(h, size == 1 ? "MCPSB" : "MCPSW");
        return;
    }
    segest += 4;
    if (pend == PEND_CONST) {
        fprintf(outf, "  LDA #$%02X\n", pendv & 0xFF);
        g_abs("STA ", h, 0);
        if (size == 2) {
            if ((pendv & 0xFF) != pendv >> 8) {
                fprintf(outf, "  LDA #$%02X\n", pendv >> 8);
            }
            g_abs("STA ", h, 1);
        }
        return;
    }
    g_lowflush(size);
    fputs("  LDA MCAC\n", outf);
    g_abs("STA ", h, 0);
    if (size == 2) {
        fputs("  LDA MCACH\n", outf);
        g_abs("STA ", h, 1);
    }
}

static void g_const(unsigned v)
{
    if (dry) {
        return;
    }
    if (pend != PEND_NONE || late) {
        g_flush();
    }
    truth = 0;
    pend = PEND_CONST;
    pendv = v;
}

/* g_constl loads a long: the low word in MCAC and the high word in MCHI. */
static void g_constl(unsigned long v)
{
    if (dry) {
        return;
    }
    g_const((unsigned)v);
    g_flush();
    segest += 8;
    fprintf(outf, "  LDA #$%02X\n  STA MCHI\n  LDA #$%02X\n  STA MCHI+1\n", (unsigned)(v >> 16) & 0xFF, (unsigned)(v >> 24));
}

static void g_str(unsigned n)
{
    if (dry) {
        return;
    }
    g_flush();
    pend = PEND_STR;
    pendv = n;
}

/* g_gaddr puts the address of a global in MCAC. */
static void g_gaddr(const char* name)
{
    if (dry) {
        return;
    }
    if (pend != PEND_NONE || late) {
        g_flush();
    }
    truth = 0;
    pend = PEND_GLOB;
    pendv = 0;
    strcpy(pendglob, name);
}

/* g_load loads variable v by the size of its type. */
static void g_load(unsigned char v)
{
    unsigned char t = vtype[v];

    if (dry) {
        return;
    }
    if (tbytes[t] <= 2) {
        if (pend != PEND_NONE || late) {
            g_flush();
        }
        truth = 0;
        pend = tbytes[t] == 1 ? PEND_LOCB : PEND_LOC;
        pendv = v;
        if (tflag[t] && pend == PEND_LOCB) {
            late = LATE_SEXT;
        }
        return;
    }
    g_flush();
    varref("LDY", v);
    segest += 28;
    fputs("  LDA (MCFP),Y\n  STA MCAC\n", outf);
    fputs("  INY\n  LDA (MCFP),Y\n  STA MCACH\n", outf);
    fputs("  INY\n  LDA (MCFP),Y\n  STA MCHI\n  INY\n  LDA (MCFP),Y\n  STA MCHI+1\n", outf);
}

/* g_store saves MCAC, which has been converted to its type, in variable v. */
static void g_store(unsigned char v)
{
    unsigned char t = vtype[v];

    if (dry) {
        return;
    }
    if (pend == PEND_CONST && tbytes[t] <= 2) {
        segest += 11;
        fprintf(outf, "  LDA #$%02X\n", pendv & 0xFF);
        varref("LDY", v);
        fputs("  STA (MCFP),Y\n", outf);
        if (tbytes[t] == 2) {
            fputs("  INY\n", outf);
            if ((pendv & 0xFF) != pendv >> 8) {
                fprintf(outf, "  LDA #$%02X\n", pendv >> 8);
            }
            fputs("  STA (MCFP),Y\n", outf);
        }
        return;
    }
    g_lowflush(tbytes[t]);
    segest += 5;
    varref("LDY", v);
    if (tbytes[t] <= 2) {
        fputs(tbytes[t] == 1 ? "  JSR MCSVB\n" : "  JSR MCSVW\n", outf);
        return;
    }
    segest += 20;
    fputs("  LDA MCAC\n  STA (MCFP),Y\n", outf);
    fputs("  INY\n  LDA MCACH\n  STA (MCFP),Y\n", outf);
    fputs("  INY\n  LDA MCHI\n  STA (MCFP),Y\n  INY\n  LDA MCHI+1\n  STA (MCFP),Y\n", outf);
}

/* g_addr puts the address of variable v in MCAC. */
static void g_addr(unsigned char v)
{
    if (dry) {
        return;
    }
    g_flush();
    segest += 7;
    if (vparam[v] == V_LARGE) {
        fprintf(outf, "  LDA #$%02X\n  LDX #$%02X\n  JSR MCFPAX\n", -vpos[v] & 0xFF, -vpos[v] >> 8);
        return;
    }
    varref("LDA", v);
    fputs("  JSR MCFPADD\n", outf);
}

/* g_addoff adds a constant to the address in MCAC. */
static void g_addoff(unsigned off)
{
    if (!dry && off != 0) {
        if (pend == PEND_GLOB || pend == PEND_CONST) {
            pendv += off;
            return;
        }
        if (pend == PEND_LOC && !late && (pendv >> 8) + off < 255) {
            pendv += off << 8;
            return;
        }
        g_flush();
        segest += 14;
        fprintf(outf, "  LDA #$%02X\n  LDX #$%02X\n  JSR MCADAX\n", off & 0xFF, off >> 8);
    }
}

/* g_datum puts the address of the bytes at label n in MCAC. */
static void g_datum(unsigned n)
{
    g_flush();
    segest += 8;
    fprintf(outf, "  LDA #<L_%u\n  STA MCAC\n  LDA #>L_%u\n  STA MCACH\n", n, n);
}

/* g_push puts the value of type t on the soft stack. */
static void g_push(unsigned char t)
{
    if (dry) {
        return;
    }
    segest += 5;
    if (isagg(t)) {
        g_flush();
        fprintf(outf, "  LDA #$%02X\n  JSR MCPAG\n", pushsize(t));
        return;
    }
    if (pend != PEND_NONE && pend < PEND_LOC && !islong(t)) {
        g_unlazy();
        if (pend == PEND_CONST && pendv == 0) {
            fputs("  JSR MCPZ\n", outf);
        } else if (pend == PEND_CONST && pendv == 1) {
            fputs("  JSR MCPO\n", outf);
        } else if (pend == PEND_CONST && pendv < 256) {
            fprintf(outf, "  LDA #$%02X\n  JSR MCPB\n", pendv);
        } else {
            fputs("  JSR MCPK\n", outf);
            g_pendword();
        }
        pend = PEND_NONE;
        return;
    }
    g_flush();
    if (islong(t)) {
        fputs("  JSR MCPUSHL\n", outf);
    } else {
        lazy = 1;
    }
}

static void g_neg(void)
{
    if (!dry) {
        g_flush();
        segest += 3;
        fputs("  JSR MCNEG\n", outf);
    }
}

/* g_funcname is what comes before a function's name in its address: P_ for the
 * stub that finish writes when there are segments (ADR 0162), else F_. */
static unsigned char pointed;

static const char* g_funcname(unsigned char f)
{
    uses(FNAME(f));
    pointed = 1;
    if (!overlay) {
        return "F_";
    }
    SETFSIG(f, FSIG(f) | 128);
    return "P_";
}

/* g_func puts the address of a function in MCAC. */
static void g_func(unsigned char f)
{
    if (!dry) {
        g_flush();
        segest += 8;
        fprintf(outf, "  LDA #<%s%s\n  STA MCAC\n", g_funcname(f), FNAME(f));
        fprintf(outf, "  LDA #>%s%s\n  STA MCACH\n", g_funcname(f), FNAME(f));
    }
}

static unsigned char usedptr; /* the program calls through a pointer */

/* g_callptr calls the function whose address was pushed before the arguments. */
static void g_callptr(unsigned bytes)
{
    if (!dry) {
        g_flush();
        segest += 10;
        usedptr = 1;
        fprintf(outf, "  LDA #$%02X\n  JSR MCCALP\n  LDA #$%02X\n  JSR MCDROP\n", bytes, bytes + 2);
    }
}

/* g_call calls F_name; for the library A holds the bytes of arguments pushed,
 * which the caller then drops. */
static void g_call(const char* name, unsigned bytes)
{
    int f;

    if (dry) {
        return;
    }
    g_flush();
    segest += 15;
    uses(name);
    f = findfunc(name);
    if (overlay && !(f >= 0 && FNEAR(f))) {
        /* another segment, or not known yet: through MCFAR */
        fprintf(outf, "  LDA #$%02X\n  JSR MCFAR\n  .byte <F_%s, >F_%s, FSEG_%s\n", bytes, name, name, name);
    } else {
        if (f < 0 || !FDEFINED(f)) {
            fprintf(outf, "  LDA #$%02X\n", bytes); /* what mcc writes has no use for it */
        }
        fprintf(outf, "  JSR F_%s\n", name);
    }
    if (bytes != 0) {
        fprintf(outf, "  LDA #$%02X\n  JSR MCDROP\n", bytes);
    }
}

/* g_datastart and g_dataend put file-scope data in main memory, where it stays
 * while segments come and go, then return to the segment. */
static void g_datastart(void)
{
    if (curseg >= 0) {
        fputs(".overlay\n", outf);
    }
}

static void g_dataend(void)
{
    if (curseg >= 0) {
        fprintf(outf, ".overlay %d\n", curseg);
    }
}

/* g_pragma takes what follows #pragma: the functions after `paged` go into a
 * segment of their own in the image file, and those after `resident` stay in
 * main memory (ADR 0131). */
static void g_pragma(const char* word)
{
    if (strcmp(word, "paged") == 0) {
        want = PAGED;
    } else if (strcmp(word, "resident") == 0) {
        want = RESIDENT;
    } else {
        return;
    }
    if (!overlay && (curfunc[0] != 0 || pointed)) {
        fail("#pragma after the first function"); /* it may call one that is paged */
    }
    overlay = 1;
}

/* g_funcstart opens a segment when the current one is full, and says which
 * segment the function is in. */
static void g_funcstart(const char* name)
{
    unsigned char i;

    if (!overlay) {
        return;
    }
    if (want != 0 || (!resident && (curseg < 0 || segest > segcap))) {
        for (i = 0; i < nfuncs; ++i) {
            SETFSIG(i, FSIG(i) & 223); /* it is not in the segment to come */
        }
        if (want != 0) {
            g_datastart(); /* leave the segment */
            curseg = -1;
            resident = want - PAGED;
            if (!resident && nseg < FILESEG) {
                nseg = FILESEG;
            }
            want = 0;
        }
        if (!resident) {
            if (nseg >= MAXSEG) {
                fail("program needs more than 32 overlay segments");
            }
            curseg = nseg++;
            segest = 0;
            fprintf(outf, ".overlay %d\n", curseg);
        }
    }
    funcest = segest;
    i = (unsigned char)findfunc(name);
    if (resident) {
        SETFSIG(i, FSIG(i) | 64);
        return;
    }
    SETFSIG(i, FSIG(i) | 32);
}

/* g_fits is called for every statement, before segest can wrap round. */
static void g_fits(void)
{
    if (curseg >= 0 && segest - funcest > FUNCMAX) {
        fail2("function too large for an overlay: ", curfunc);
    }
}

static void g_prologue(const char* name)
{
    g_flush();
    segest += 5;
    fprintf(outf, "F_%s:\n  LDA #FS_%s\n  JSR EN_%s\n", name, name, name);
}

static void g_return(const char* name)
{
    if (!dry) {
        g_flush();
        segest += 3;
        fprintf(outf, "  JMP E_%s\n", name);
    }
}

/* g_epilogue ends the function and defines FS_name, the size of its locals, and
 * EN_name, what makes its frame: MCENTER, or a routine that makes room for large
 * ones as well. */
static void g_epilogue(const char* name, unsigned locals)
{
    g_flush();
    segest += 5;
    if (strcmp(name, "main") == 0) {
        fputs("  LDA #$00\n  STA MCAC\n", outf); /* the status when main has no return */
        segest += 4;
    }
    fprintf(outf, "E_%s:\n  LDA #FS_%s\n  JMP MCLEAVE\nFS_%s = $%02X\n", name, name, name, locals);
    if (curlarge != 0) {
        segest += 10;
        fprintf(outf, "EN_%s:\n  JSR MCENTER\n  LDA #$%02X\n  LDX #$%02X\n  JMP MCROOM\n",
                name, -curlarge & 0xFF, -curlarge >> 8);
    } else {
        fprintf(outf, "EN_%s = MCENTER\n", name);
    }
    if (overlay) {
        fprintf(outf, "FSEG_%s = %d\n", name, curseg & 255); /* 255: resident */
    }
    fputs("\n", outf);
}

/* Labels: L_<n> for jump targets, K_<n> for the short skips to the next case. */
static unsigned nlabels;
static unsigned nskips;

static unsigned newlabel(void)
{
    return nlabels++;
}

static void g_label(unsigned n)
{
    if (!dry) {
        g_flush();
        truth = 0; /* others come here too */
        fprintf(outf, "L_%u:\n", n);
    }
}

static void g_jump(unsigned n)
{
    if (!dry) {
        g_flush();
        segest += 3;
        fprintf(outf, "  JMP L_%u\n", n);
    }
}

/* A test is written out, as it is what loops do most: g_skip jumps to label n
 * with op, JEQ or JNE, which asm makes as long as it must be (ADR 0172). It
 * leaves out what the flags or a variable can tell without MCAC (ADR 0173). */
static void g_skip(const char* op, unsigned n)
{
    unsigned char low;
    unsigned char known;

    if (dry) {
        return;
    }
    if (pend == PEND_CONST) {
        known = (pendv != 0) == (op[1] == 'N');
        pend = PEND_NONE;
        if (known) {
            g_jump(n);
        }
        return;
    }
    low = late == LATE_LOW || late == LATE_SEXT;
    if (late == LATE_NOT) {
        op = op[1] == 'N' ? "JEQ" : "JNE";
    }
    late = 0;
    known = truth;
    segest += 9;
    g_unlazy();
    if (pend == PEND_LOCB || (pend == PEND_LOC && pendv < 256)) {
        if (pend == PEND_LOCB || low) {
            varref("LDY", (unsigned char)pendv);
            fputs("  LDA (MCFP),Y\n", outf);
        } else {
            g_loc(&pnd, "MCLVW");
            fputs("  ORA MCAC\n", outf);
        }
    } else if (pend == PEND_GW || pend == PEND_GB) {
        if (low) {
            pend = PEND_GB;
        }
        g_gval("LDA ", "ORA ");
    } else {
        if (pend != PEND_NONE) {
            g_flush();
            known = 0;
        }
        if (!known) {
            fputs(low ? "  LDA MCAC\n" : "  LDA MCAC\n  ORA MCACH\n", outf);
        }
    }
    g_drop();
    fprintf(outf, "  %s L_%u\n", op, n);
}

static void g_jumpfalse(unsigned n)
{
    g_skip("JEQ", n);
}

static void g_jumptrue(unsigned n)
{
    g_skip("JNE", n);
}

/* g_keepskip is g_skip for && and ||, whose label finds the value in MCAC. */
static void g_keepskip(const char* op, unsigned n)
{
    if (!dry) {
        if (pend != PEND_NONE || late) {
            g_flush();
        }
        g_skip(op, n);
    }
}

/* g_cases jumps to the label of the case that MCAC is, of those from the first
 * up to the end, and else to the label none. When all fit a byte, the low byte
 * stays in A. */
static void g_cases(const unsigned* v, const unsigned* lab, unsigned char first, unsigned char end, unsigned none)
{
    unsigned char i;
    unsigned char wide = 0;

    g_flush();
    for (i = first; i < end; ++i) {
        wide |= v[i] > 255;
    }
    if (!wide && first != end) {
        fprintf(outf, "  LDA MCACH\n  JNE L_%u\n  LDA MCAC\n", none);
    }
    segest += 7;
    for (i = first; i < end; ++i) {
        segest += wide ? 17 : 7;
        if (wide) {
            fprintf(outf, "  LDA MCAC\n  CMP #$%02X\n  BNE K_%u\n  LDA MCACH\n  CMP #$%02X\n  JEQ L_%u\nK_%u:\n",
                    v[i] & 0xFF, nskips, v[i] >> 8, lab[i], nskips);
            ++nskips;
        } else {
            fprintf(outf, "  CMP #$%02X\n  JEQ L_%u\n", v[i], lab[i]);
        }
    }
    g_jump(none);
}

/* Helpers with a form that takes a byte constant in A: MCEQB for a pushed left
 * side, and MCEQC for one still in MCAC. MCEQD has the left side in MCT0. */
static const char* byteops[] = {"MCEQ", "MCNE", "MCLT", "MCGT", "MCLE", "MCGE", "MCADD", "MCSUB", "MCMUL", "MCAND", "MCOR", "MCSTB", 0};

static unsigned char isbyteop(const char* name)
{
    unsigned char i;

    for (i = 0; byteops[i] != 0; ++i) {
        if (strcmp(name, byteops[i]) == 0) {
            return 1;
        }
    }
    return 0;
}

/* g_late notes a change of the value at hand, and returns 0 when the value has to
 * be in MCAC first. */
static unsigned char g_late(unsigned char what)
{
    if (pend != PEND_NONE && (pend < PEND_LOC || (pend == PEND_LOC && pendv > 255))) {
        return 0; /* an address */
    }
    if (what >= LATE_BOOL) {
        if (late == LATE_LOW || late == LATE_SEXT) {
            return 0;
        }
        if ((late != 0 || truth) && what == LATE_BOOL) {
            return 1;
        }
        late = late == LATE_NOT ? LATE_BOOL : what;
        return 1;
    }
    if (late >= LATE_BOOL || truth) {
        return 1; /* 0 and 1 stay as they are */
    }
    if (what == LATE_LOW) {
        if (pend == PEND_LOC) {
            pend = PEND_LOCB;
        } else if (pend == PEND_GW) {
            pend = PEND_GB;
        }
        if (pend != PEND_NONE) {
            late = 0;
            return 1;
        }
    }
    late = what;
    return 1;
}

/* g_helper calls a crt.asm helper that combines the pushed word with MCAC. A
 * pending constant is folded into a cast, passed to one of the
 * byteops in A, or used as the address of a load. */
static void g_helper(const char* name)
{
    struct hold h;
    unsigned char i;

    if (dry) {
        return;
    }
    if (pend == PEND_CONST) {
        if (strcmp(name, "MCLOW") == 0) {
            pendv &= 0xFF;
            return;
        }
        if (strcmp(name, "MCSEXT") == 0) {
            pendv = (pendv & 0x80) ? (pendv | 0xFF00) : (pendv & 0xFF);
            return;
        }
        if (strcmp(name, "MCNEG") == 0) {
            pendv = -pendv;
            return;
        }
        if (strcmp(name, "MCCOM") == 0) {
            pendv = ~pendv;
            return;
        }
        if (strcmp(name, "MCBOOL") == 0) {
            pendv = pendv != 0;
            return;
        }
        if (strcmp(name, "MCLNOT") == 0) {
            pendv = pendv == 0;
            return;
        }
        if (pendv < 256 && isbyteop(name)) {
            if (lazy && pendv == 0 && (strcmp(name, "MCEQ") == 0 || strcmp(name, "MCNE") == 0)) {
                late = name[2] == 'E' ? LATE_NOT : LATE_BOOL;
            } else {
                fprintf(outf, "  LDA #$%02X\n  JSR %s%c\n", pendv, name, lazy ? 'C' : 'B');
                truth = compares;
            }
            segest += 5;
            lazy = 0;
            pend = PEND_NONE;
            return;
        }
    }
    for (i = LATE_LOW; i <= LATE_NOT; ++i) {
        if (strcmp(name + 2, latefn[i]) == 0 && g_late(i)) {
            return;
        }
    }
    if (late <= LATE_SEXT && strcmp(name, "MCSTB") == 0) {
        late = 0; /* it stores the low byte */
    }
    if (lazy && !late && isbyteop(name)) {
        if (pend == PEND_LOCB || (pend == PEND_LOC && pendv < 256)) {
            g_loc(&pnd, pend == PEND_LOCB ? "MCMVB" : "MCMVW");
        } else if (pend == PEND_GW || pend == PEND_GB) {
            g_gval("LDA ", "LDX ");
            if (pend == PEND_GB) {
                fputs("  LDX #$00\n", outf);
            }
            if (strcmp(name, "MCADD") == 0) {
                fputs("  JSR MCADAX\n", outf);
                name = 0;
            } else {
                fputs("  JSR MCMVA\n", outf);
            }
        }
        if (pend >= PEND_LOC && (pend != PEND_LOC || pendv < 256)) {
            segest += pend == PEND_LOC || pend == PEND_LOCB ? 3 : 8;
            lazy = 0;
            pend = PEND_NONE;
            if (name != 0) {
                fprintf(outf, "  JSR %sD\n", name);
            }
            truth = compares;
            return;
        }
    }
    if (strcmp(name, "MCLDW") == 0 || strcmp(name, "MCLDB") == 0) {
        if (pend == PEND_GLOB) {
            pend = name[4] == 'W' ? PEND_GW : PEND_GB;
            return;
        }
        if (g_hold(&h)) {
            segest += 3;
            if (h.kind == PEND_LOC) {
                g_loc(&h, name[4] == 'W' ? "MCPLW" : "MCPLB");
                return;
            }
            g_abs("LDA ", &h, 0);
            if (name[4] == 'W') {
                g_abs("LDX ", &h, 1);
            }
            fprintf(outf, "  JSR MCK%s\n", name + 4);
            return;
        }
    }
    g_flush();
    segest += 3;
    fprintf(outf, "  JSR %s\n", name);
    truth = compares || strcmp(name, "MCLBOOL") == 0;
}

/* g_copy copies size bytes from the address in MCAC to the one pushed. */
static void g_copy(unsigned size)
{
    if (!dry) {
        g_flush();
        segest += 11;
        fprintf(outf, "  LDA #$%02X\n  STA MCT1\n  LDA #$%02X\n  STA MCT1+1\n  JSR MCCOPY\n", size & 0xFF, size >> 8);
    }
}

/* g_temp copies the struct at hand, which may lie in a frame that has ended,
 * to the variable v, and leaves the address of that. */
static void g_temp(unsigned char v)
{
    if (!dry) {
        g_flush();
        segest += 13;
        fputs("  LDA MCAC\n  STA MCT1\n  LDA MCACH\n  STA MCT1+1\n", outf);
        g_addr(v);
        fprintf(outf, "  LDA #$%02X\n  JSR MCTMP\n", pushsize(vtype[v]));
    }
}

/* g_scale multiplies MCAC by the size of what a pointer points to. */
static void g_scale(unsigned size)
{
    if (!dry && pend == PEND_CONST) {
        pendv *= size;
        return;
    }
    if (size == 2 || size == 4) {
        g_helper("MCDBL");
    }
    if (size == 4) {
        g_helper("MCDBL");
    }
    if (size != 1 && size != 2 && size != 4) {
        g_push(TY_UINT);
        g_const(size);
        g_helper("MCMUL");
    }
}

/* g_unscale divides the byte distance in MCAC by that size. */
static void g_unscale(unsigned size)
{
    if (size == 2 || size == 4) {
        g_helper("MCHALF");
    }
    if (size == 4) {
        g_helper("MCHALF");
    }
    if (size != 1 && size != 2 && size != 4) {
        g_push(TY_UINT);
        g_const(size);
        g_helper("MCDIV");
    }
}
