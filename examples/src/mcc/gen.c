/* gen.c: 6502 assembly text for what back.c reads (ADR 0086, 0089, 0091, 0206). A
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
 * code, calls g_flush.
 *
 * What fits is written in place (ADR 0203): bytes are worked on in A, words that
 * are in zero page in X and A, and a comparison stays in the flags. These are
 * pending values too. The left side of an operator then waits in lft (lazy is
 * 2), and g_place writes the operator once the right side is known. While a value
 * is in A or in the flags, nothing else is lazy. */

/* What is written in many places. mcc keeps each literal by itself. */
static const char tLDA[] = "LDA";
static const char tSTA[] = "STA";
static const char tLDY[] = "LDY";
static const char inADAX[] = "JSR MCADAX";
static const char inKB[] = "JSR MCKB";
static const char inKW[] = "JSR MCKW";
static const char inLDA[] = "LDA MCAC";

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
#define PEND_GLOB  3 /* a place: see struct hold */
#define PEND_LOC   4 /* the word in local v & 255, plus v >> 8 */
#define PEND_LOCB  5 /* the byte in local v, which is unsigned */
#define PEND_GW    6 /* the word in a place */
#define PEND_GB    7 /* the byte there, which is unsigned */
#define PEND_KNOWN 8 /* v is 0 or 1, and jlab is set */
#define PEND_CC    9 /* 1 when the branch conds[v] is taken, else 0 */
#define PEND_XA   10 /* a word: X has the low byte and A the high one */
#define PEND_A    11 /* an unsigned byte in A */
#define PEND_AC   12 /* A, and the carry is bit 8 */
#define PEND_AB   13 /* A, less 256 when the carry is clear */

#define NOG 255 /* no global: v is an address in zero page */

/* A pending value: a constant v, string v, the value of a local, or a place or
 * what is there. A place is v bytes from the start of global g, or v in zero page.
 * With via it is off bytes behind where the pointer in zero page v points. The
 * index ix is added to it, or twice that with dbl: a byte (PEND_LOCB, PEND_GB), a
 * word in zero page (PEND_GW), or a byte that is in Y (PEND_A). post is added
 * to the variable, of pw bytes, once its value has been read.
 * g_hold keeps one aside while other code is written. */
struct hold {
    unsigned char kind;
    unsigned char g;
    unsigned v;
    unsigned char via;
    unsigned char off;
    unsigned char ix;
    unsigned char ig;
    unsigned iv;
    unsigned char dbl;
    signed char post;
    unsigned char pw;
};
static struct hold pnd;
static struct hold lft;
#define pend     pnd.kind
#define pendv    pnd.v
static unsigned char lazy;    /* 1: MCAC is to be pushed, before what is pending; 2: lft is */

/* What is still to be done to the value at hand, which may be pending itself
 * unless it is a constant or an address. */
#define LATE_LOW  1 /* keep its low byte */
#define LATE_SEXT 2 /* extend the sign of its low byte */
#define LATE_BOOL 3 /* make it 0 or 1 */
#define LATE_NOT  4 /* make it 1 or 0 */
static unsigned char late;
static unsigned char truth;    /* MCAC is 0 or 1, and the zero flag has it too */
static unsigned char compares; /* the next helper leaves it like that */
static unsigned char aflags;   /* the zero flag is that of A */

/* && and || jump over their right side. The value at hand is then jval when the
 * code came by way of the label jlab - 1, and else whether what is pending is
 * true. A test sends that label to its own: when that is written, so are those of
 * the table that go there. */
static unsigned jlab;
static unsigned char jval;
#define MAXALIAS 24
static unsigned afrom[MAXALIAS];
static unsigned ato[MAXALIAS];
static unsigned char nalias;

static unsigned nskips; /* K_<n>: short skips */

/* With -65c02 a zero is stored with STZ, a pointer is followed without Y where that
 * would be 0, and asm makes a BRA of a jump that is short (ADR 0206). */
static unsigned char cmos;
static unsigned char yzero; /* Y would be 0 for the place at hand, and has not been loaded */
#define jump() (cmos ? "JRA" : "JMP")

/* L_<n> are jump targets. The first half counts its own up from 0, and these come down. */
static unsigned newlabel(void)
{
    static unsigned nlabels = 0xFFFE;

    return nlabels--;
}

static unsigned char streams; /* the program opens files */

/* uses notes that a function is called or pointed to. */
static void uses(const char* name)
{
    if (strcmp(name, "fopen") == 0 || strcmp(name, "mcstdin") == 0) {
        streams = 1;
    }
}

static void g_addoff(unsigned off);

/* The branches that a comparison can end in; the one for the opposite is beside it. */
static const char* const conds[] = {"EQ", "NE", "CC", "CS", "MI", "PL"};
#define CC_EQ 0
#define CC_NE 1
#define CC_LT 2
#define CC_GE 3
#define CC_MI 4
#define CC_PL 5

/* g_in writes an instruction of n bytes. */
static void g_in(const char* text, unsigned char n)
{
    segest += n;
    fprintf(outf, "  %s\n", text);
}

/* g_set stores a constant in a byte of zero page that has a name. */
static void g_set(const char* place, unsigned char b)
{
    if (cmos && b == 0) {
        fprintf(outf, "  STZ %s\n", place);
    } else {
        fprintf(outf, "  LDA #$%02X\n  STA %s\n", b, place);
    }
    segest += 4;
}

/* g_new makes a value pending in place of the one that was. */
static void g_new(unsigned char kind, unsigned v)
{
    memset(&pnd, 0, sizeof(pnd));
    pend = kind;
    pendv = v;
    truth = 0;
}

/* g_zero makes h the byte or word at an address in zero page. */
static void g_zero(struct hold* h, unsigned char kind, unsigned v)
{
    memset(h, 0, sizeof(*h));
    h->kind = kind;
    h->g = NOG;
    h->v = v;
}

/* Macros, because mcc itself may have only 254 functions. */
#define isplain(h) (!(h)->via && !(h)->ix)

/* isreg is true for a word in zero page. */
#define isreg(h)   ((h)->kind == PEND_GW && (h)->g == NOG && isplain(h))

/* isbusy is true when the value at hand is not simply in MCAC. */
#define isbusy()   (pend != PEND_NONE || late || jlab)

static void g_abs(const char* op, struct hold* h, unsigned off);

/* g_bump adds step to a variable of size bytes. A and X stay, and the carry. */
static void g_bump(struct hold* h, signed char step, unsigned char size)
{
    const char* op = step > 0 ? "INC " : "DEC ";
    unsigned skip;

    aflags = 0;
    for (; step != 0; step += step > 0 ? -1 : 1) {
        if (size == 1) {
            g_abs(op, h, 0);
            continue;
        }
        skip = nskips++;
        g_abs(step > 0 ? op : "LDY ", h, 0);
        segest += 2;
        fprintf(outf, "  BNE K_%u\n", skip);
        g_abs(op, h, 1);
        fprintf(outf, "K_%u:\n", skip);
        if (step < 0) {
            g_abs(op, h, 0);
        }
    }
}

#define g_post(h) if ((h)->post) { g_bump((h), (h)->post, (h)->pw); (h)->post = 0; }

/* g_loc calls a helper for the pending local: Y is its slot, and for the MCP
 * helpers, which go on from the pointer in it, X is what to add. */
static void g_loc(struct hold* h, const char* helper)
{
    segest += 5;
    varref(tLDY, (unsigned char)h->v);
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
    } else if (h->g == NOG) {
        fprintf(outf, "  %s$%02X\n", op, off);
    } else {
        fprintf(outf, "  %sGV_%s+%u\n", op, GNAME(h->g), off);
    }
}

/* g_index8 writes an instruction for the byte that is the index of a place. */
static void g_index8(const char* op, struct hold* h)
{
    struct hold i;

    g_zero(&i, PEND_GB, h->iv);
    i.g = h->ig;
    g_abs(op, &i, 0);
}

/* g_slot gets Y ready for the byte at the start of local v. */
static void g_slot(unsigned char v)
{
    yzero = (unsigned char)(cmos && vparam[v] != V_PARAM && vpos[v] == 0);
    if (!yzero) {
        segest += 2;
        varref(tLDY, v);
    }
}

/* g_local writes an instruction for the byte in the frame that Y is ready for. */
static void g_local(const char* op)
{
    segest += 2;
    fprintf(outf, "  %s (MCFP)%s\n", op, yzero ? "" : ",Y");
}

/* g_iny goes on to the next byte. */
static void g_iny(void)
{
    g_in(yzero ? "LDY #$01" : "INY", (unsigned char)(1 + yzero));
    yzero = 0;
}

/* g_y gets Y ready for the byte at a place, or in a local. */
static void g_y(struct hold* h)
{
    yzero = 0;
    if (h->kind == PEND_LOC || h->kind == PEND_LOCB) {
        g_slot((unsigned char)h->v);
    } else if (h->ix == PEND_GW) {
        if (h->dbl) {
            g_index8("LDA ", h);
            g_in("ASL A", 1);
            g_in("STA MCT0", 2);
            ++h->iv;
            g_index8("LDA ", h);
            --h->iv;
            g_in("ROL A", 1);
            g_in("STA MCT0+1", 2);
        }
        g_in("CLC", 1);
        g_abs(h->via || h->g == NOG ? "LDA " : "LDA #<", h, 0);
        if (h->dbl) {
            g_in("ADC MCT0", 2);
        } else {
            g_index8("ADC ", h);
        }
        g_in("STA MCT0", 2);
        g_abs(h->via || h->g == NOG ? "LDA " : "LDA #>", h, h->via || h->g == NOG);
        ++h->iv;
        if (h->dbl) {
            g_in("ADC MCT0+1", 2);
        } else {
            g_index8("ADC ", h);
        }
        --h->iv;
        g_in("STA MCT0+1", 2);
        yzero = cmos;
        if (!yzero) {
            g_in("LDY #$00", 2);
        }
    } else if (h->ix == PEND_LOCB) {
        g_slot((unsigned char)h->iv);
        g_local(tLDA);
        yzero = 0;
        if (h->dbl) {
            g_in("ASL A", 1);
        }
        g_in("TAY", 1);
    } else if (h->ix == PEND_GB && h->dbl) {
        g_index8("LDA ", h);
        g_in("ASL A", 1);
        g_in("TAY", 1);
    } else if (h->ix == PEND_GB) {
        g_index8("LDY ", h);
    } else if (h->via) {
        yzero = (unsigned char)(cmos && h->off == 0 && !h->ix);
        if (!yzero) {
            segest += 2;
            fprintf(outf, "  LDY #$%02X\n", h->off);
        }
    }
}

/* isfar is true when each byte of a place needs its own Y. */
#define isfar(h) ((h)->via || (h)->ix == PEND_GW || (h)->kind == PEND_LOC || (h)->kind == PEND_LOCB)

/* g_at writes an instruction for byte n of what h stands for, once Y is ready:
 * a value, or for a store a place. */
static void g_at(const char* op, struct hold* h, unsigned char n)
{
    const char* y = yzero ? "" : ",Y";

    segest += 2;
    if (h->kind == PEND_CONST) {
        fprintf(outf, "  %s #$%02X\n", op, n ? h->v >> 8 : h->v & 0xFF);
    } else if (h->kind == PEND_STR) {
        fprintf(outf, "  %s #%cS_%u\n", op, n ? '>' : '<', h->v);
    } else if (h->kind == PEND_LOC || h->kind == PEND_LOCB) {
        fprintf(outf, "  %s (MCFP)%s\n", op, y);
    } else if (h->ix == PEND_GW) {
        fprintf(outf, "  %s (MCT0)%s\n", op, y);
    } else if (h->via) {
        fprintf(outf, "  %s ($%02X)%s\n", op, h->v, y);
    } else if (h->g == NOG) {
        fprintf(outf, "  %s $%02X\n", op, h->v + n);
    } else {
        ++segest;
        fprintf(outf, "  %s GV_%s+%u%s\n", op, GNAME(h->g), h->v + n, h->ix ? ",Y" : "");
    }
}

/* g_word is g_at for a word that is plain or an address: byte n of it. */
static void g_word(const char* op, struct hold* h, unsigned char n)
{
    if (h->kind == PEND_GB && n) {
        segest += 2;
        fprintf(outf, "  %s #$00\n", op);
    } else if (h->kind == PEND_GLOB) {
        segest += 2;
        fprintf(outf, "  %s #%cGV_%s+%u\n", op, n ? '>' : '<', GNAME(h->g), h->v);
    } else {
        g_at(op, h, n);
    }
}

/* g_lda loads the low byte of a value into A. */
static void g_lda(struct hold* h)
{
    if (h->kind != PEND_A) {
        g_y(h);
        g_at(tLDA, h, 0);
        aflags = 1;
        g_post(h);
    }
}

/* g_ax loads the byte or word in a place into A, with the high byte in X. */
static void g_ax(struct hold* h, unsigned char wide)
{
    unsigned char zero;

    if (h->kind == PEND_GB) {
        g_lda(h);
        if (wide) {
            g_in("LDX #$00", 2);
        }
        return;
    }
    g_y(h);
    if (isfar(h)) {
        zero = yzero;
        g_iny();
        g_at(tLDA, h, 1);
        g_in("TAX", 1);
        yzero = zero;
        if (!zero) {
            g_in("DEY", 1);
        }
        g_at(tLDA, h, 0);
    } else {
        g_at(tLDA, h, 0);
        g_at("LDX", h, 1);
    }
    g_post(h);
}

/* g_mcac writes what loads h into MCAC. A small constant takes a call, as that is
 * shorter. */
static void g_mcac(struct hold* h)
{
    unsigned v = h->v;

    switch (h->kind) {
    case PEND_LOC:
    case PEND_LOCB:
        g_loc(h, h->kind == PEND_LOCB ? "MCLVB" : v < 256 ? "MCLVW" : "MCPLA");
        break;
    case PEND_GB:
    case PEND_GW:
        g_ax(h, 0);
        g_in(h->kind == PEND_GW ? "JSR MCKW" : "JSR MCKB", 3);
        break;
    case PEND_CONST:
        if (v < 2) {
            g_in(v ? "JSR MCKO" : "JSR MCKZ", 3);
        } else if (v < 256) {
            segest += 5;
            fprintf(outf, "  LDA #$%02X\n  JSR MCKB\n", v);
        } else {
            g_set("MCAC", (unsigned char)v);
            g_set("MCACH", (unsigned char)(v >> 8));
        }
        break;
    case PEND_STR:
        segest += 8;
        fprintf(outf, "  LDA #<S_%u\n  STA MCAC\n  LDA #>S_%u\n  STA MCACH\n", v, v);
        break;
    case PEND_GLOB:
        if (h->ix == PEND_GW) {
            g_y(h);
            g_in("LDA MCT0", 2);
            g_in("LDX MCT0+1", 2);
            g_in(inKW, 3);
            break;
        }
        if (h->ix == PEND_A) {
            g_in("TYA", 1);
            g_in(inKB, 3);
        } else if (h->ix == PEND_LOCB && !h->via) {
            segest += 5;
            varref(tLDY, (unsigned char)h->iv);
            fputs("  JSR MCLVB\n", outf);
        } else if (h->ix == PEND_GB && !h->via) {
            g_index8("LDA ", h);
            g_in(inKB, 3);
        }
        if (h->dbl && h->ix != PEND_A) {
            g_in("JSR MCDBL", 3);
        }
        if (h->via) {
            segest += 2;
            fprintf(outf, "  LDA $%02X\n  LDX $%02X\n  JSR MCKW\n", v, v + 1);
            if (h->off) {
                segest += 5;
                fprintf(outf, "  LDA #$%02X\n  JSR MCADDC\n", h->off);
            }
            if (h->ix == PEND_GB) {
                g_index8("LDA ", h);
                g_in("JSR MCADDC", 3);
            } else if (h->ix == PEND_LOCB) {
                g_slot((unsigned char)h->iv);
                g_local(tLDA);
                g_in("JSR MCADDC", 3);
            }
        } else if (h->ix) {
            g_abs("LDA #<", h, 0);
            g_abs("LDX #>", h, 0);
            g_in(inADAX, 3);
        } else {
            g_abs("LDA #<", h, 0);
            g_in("STA MCAC", 2);
            g_abs("LDA #>", h, 0);
            g_in("STA MCACH", 2);
        }
        break;
    case PEND_KNOWN:
        g_in(v ? "JSR MCKO" : "JSR MCKZ", 3);
        break;
    case PEND_CC:
        segest += 3;
        fprintf(outf, "  JSR MCV%s\n", conds[v]);
        truth = 1;
        break;
    case PEND_XA:
        g_in("STX MCAC", 2);
        g_in("STA MCACH", 2);
        break;
    case PEND_A:
        g_in(inKB, 3);
        break;
    case PEND_AC:
        g_in("JSR MCKC", 3);
        break;
    case PEND_AB:
        g_in("JSR MCKS", 3);
        break;
    }
}

/* g_left loads the left side that waits into MCAC; g_unlazy pushes it. */
#define g_left() if (lazy == 2) { lazy = 1; g_mcac(&lft); }

static void g_unlazy(void)
{
    if (lazy == 2 && (lft.kind == PEND_A || lft.kind == PEND_GB || lft.kind == PEND_LOCB)) {
        g_lda(&lft);
        g_in("JSR MCPB", 3);
    } else if (lazy) {
        g_left();
        g_in("JSR MCPUSH", 3);
    }
    lazy = 0;
}

static const char* latefn[] = {0, "LOW", "SEXT", "BOOL", "LNOT"};

static void g_here(unsigned n);

/* g_flush writes what is pending, so that the value at hand is in MCAC. */
static void g_flush(void)
{
    unsigned n;

    truth = 0;
    g_unlazy();
    if (pend != PEND_NONE) {
        g_mcac(&pnd);
        g_post(&pnd);
        n = truth;
        g_new(PEND_NONE, 0);
        truth = (unsigned char)n;
    }
    if (jlab && (late == LATE_LOW || late == LATE_SEXT)) {
        g_in("JSR MCLOW", 3); /* what is left is 0 when this is */
        late = LATE_BOOL;
    } else if (jlab && late == 0 && !truth) {
        late = LATE_BOOL;
    }
    if (late) {
        segest += 3;
        fprintf(outf, "  JSR MC%s\n", latefn[late]);
        truth = late >= LATE_BOOL;
        late = 0;
    }
    if (jlab) {
        n = newlabel();
        segest += 6;
        fprintf(outf, "  %s L_%u\n", jump(), n);
        g_here(jlab - 1);
        fprintf(outf, "  JSR %s\nL_%u:\n", jval ? "MCTRUE" : "MCFALSE", n);
        jlab = 0;
        truth = 1;
    }
}

/* g_drop forgets the value at hand, which nothing uses. */
static void g_drop(void)
{
    g_post(&pnd);
    g_new(PEND_NONE, 0);
    late = 0;
    if (jlab) {
        g_here(jlab - 1);
        jlab = 0;
    }
}

/* g_toa puts the low byte of the value at hand into A. */
static void g_toa(void)
{
    g_unlazy();
    if (late == LATE_LOW || late == LATE_SEXT) {
        late = 0;
    }
    if (jlab || late || pend < PEND_LOC || (pend == PEND_LOC && pendv > 255) || pend == PEND_KNOWN || pend == PEND_CC) {
        g_flush();
        g_in(inLDA, 2);
        aflags = 1;
    } else if (pend == PEND_XA) {
        g_in("TXA", 1);
        aflags = 1;
    } else if (pend < PEND_KNOWN) {
        g_lda(&pnd);
    }
    g_new(PEND_A, 0);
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

/* g_ptr makes the place that a pointer in zero page points to pending, if that
 * pointer is what is pending. */
#define g_ptr() if (isreg(&pnd) && !late && !jlab) { pend = PEND_GLOB; pnd.via = 1; }

/* g_hold takes an address that is known out of the way, so that it needs no
 * push, and returns 1; or returns 0. */
static unsigned char g_hold(struct hold* h)
{
    g_ptr();
    if (late || jlab || pnd.ix == PEND_A || (pend != PEND_GLOB && pend != PEND_CONST && pend != PEND_LOC)) {
        return 0;
    }
    *h = pnd;
    g_new(PEND_NONE, 0);
    return 1;
}

/* g_direct makes the element of a held array that the value at hand is the index
 * of pending, and returns 1, if an indexed instruction reaches it. Its elements
 * have size bytes, and all of them bound, or 0 when that is not known. */
static unsigned char g_direct(struct hold* h, unsigned size, unsigned bound)
{
    unsigned char small = (unsigned char)(bound != 0 && bound <= 256);
    unsigned char kind = pend;

    if (h->kind != PEND_GLOB || h->ix || h->off || h->post || late || jlab || pnd.post
        || !(size == 1 || (size == 2 && ((small && !h->via) || isreg(&pnd))))) {
        return 0;
    }
    if (kind == PEND_A || ((kind == PEND_AC || kind == PEND_AB) && small)) {
        if (size == 2) {
            g_in("ASL A", 1);
        }
        g_in("TAY", 1);
        yzero = 0;
        kind = PEND_A;
    } else if (!isplain(&pnd) || !(kind == PEND_LOCB || kind == PEND_GB || isreg(&pnd))) {
        return 0;
    }
    h->ix = kind;
    h->ig = pnd.g;
    h->iv = pendv;
    h->dbl = (unsigned char)(size == 2);
    pnd = *h;
    truth = 0;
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
    truth = 0;
    if (h->kind == PEND_LOC) {
        g_loc(h, "MCPIX");
        return;
    }
    if (h->via) {
        segest += 7;
        fprintf(outf, "  LDA $%02X\n  LDX $%02X\n  JSR MCADAX\n", h->v, h->v + 1);
        if (h->off) {
            segest += 5;
            fprintf(outf, "  LDA #$%02X\n  JSR MCADDC\n", h->off);
        }
        return;
    }
    g_abs("LDA #<", h, 0);
    g_abs("LDX #>", h, 0);
    g_in(inADAX, 3);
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

/* isword is true for a word that two loads of A get. */
#define isword(h) (isplain(h) && !(h)->post \
                   && ((h)->kind == PEND_CONST || (h)->kind == PEND_STR || (h)->kind == PEND_GW || (h)->kind == PEND_GB \
                       || ((h)->kind == PEND_GLOB && (h)->g != NOG)))

/* g_storeat stores the value at hand, of size 1 or 2, at a held address. The value
 * stays at hand. */
static void g_storeat(struct hold* h, unsigned size)
{
    unsigned char sext = (unsigned char)(late == LATE_SEXT);
    unsigned char clears; /* STZ has the mode for this place */
    unsigned char n;
    unsigned char b;

    if (h->kind == PEND_LOC) {
        g_lowflush(size);
        g_loc(h, size == 1 ? "MCPSB" : "MCPSW");
        return;
    }
    g_unlazy();
    if (h->kind == PEND_CONST) { /* an address: a device may be there */
        if (pend != PEND_CONST) {
            g_lowflush(size);
        }
        for (n = 0; n < size; ++n) {
            b = (unsigned char)(n ? pendv >> 8 : pendv);
            if (pend != PEND_CONST) {
                g_in(n ? "LDA MCACH" : inLDA, 2);
            } else if (cmos && b == 0) {
                g_abs("STZ ", h, n);
                continue;
            } else if (n == 0 || b != (pendv & 0xFF)) {
                segest += 2;
                fprintf(outf, "  LDA #$%02X\n", b);
            }
            g_abs("STA ", h, n);
        }
        if (size == 2) {
            truth = 0;
        }
        return;
    }
    if (size == 2 && pend == PEND_GW && !late && !jlab && isplain(h) && !isplain(&pnd) && !pnd.post) {
        g_y(&pnd); /* both bytes first: h may be the pointer to them */
        g_at(tLDA, &pnd, 0);
        g_in("TAX", 1);
        if (isfar(&pnd)) {
            g_iny();
        }
        g_at(tLDA, &pnd, 1);
        g_new(PEND_XA, 0);
    }
    clears = (unsigned char)(cmos && !isfar(h) && !h->ix);
    if (pend == PEND_CONST) {
        g_y(h);
        for (n = 0; n < size; ++n) {
            b = (unsigned char)(n ? pendv >> 8 : pendv);
            if (n && isfar(h)) {
                g_iny();
            }
            if (clears && b == 0) {
                g_at("STZ", h, n);
                continue;
            }
            if (n == 0 || b != (pendv & 0xFF)) {
                g_at(tLDA, &pnd, n);
            }
            g_at(tSTA, h, n);
        }
    } else if (size == 1) {
        g_toa();
        if (h->ix == PEND_LOCB || h->ix == PEND_GW || h->dbl) {
            g_in("TAX", 1);
            g_y(h);
            g_in("TXA", 1);
        } else {
            g_y(h);
        }
        if (h->via || h->ix || h->kind == PEND_LOCB) {
            aflags = 0;
        }
        g_at(tSTA, h, 0);
        late = sext ? LATE_SEXT : 0;
    } else if (!late && !jlab && isplain(h) && pend == PEND_XA) {
        g_at("STX", h, 0);
        g_at(tSTA, h, 1);
    } else if (!late && !jlab && isplain(h) && pend >= PEND_A) {
        g_at(tSTA, h, 0);
        if (clears && pend == PEND_A) {
            g_at("STZ", h, 1);
        } else {
            g_in("LDA #$00", 2);
            if (pend != PEND_A) {
                g_in(pend == PEND_AC ? "ADC #$00" : "SBC #$00", 2);
            }
            g_at(tSTA, h, 1);
        }
        g_new(PEND_GW, h->v);
        pnd.g = h->g;
    } else if (!late && !jlab && isword(&pnd)) {
        g_y(h);
        g_word(tLDA, &pnd, 0);
        g_at(tSTA, h, 0);
        if (isfar(h)) {
            g_iny();
        }
        if (clears && pend == PEND_GB) {
            g_at("STZ", h, 1);
        } else {
            g_word(tLDA, &pnd, 1);
            g_at(tSTA, h, 1);
        }
    } else {
        g_flush();
        g_y(h);
        g_in(inLDA, 2);
        g_at(tSTA, h, 0);
        if (isfar(h)) {
            g_iny();
        }
        g_in("LDA MCACH", 2);
        g_at(tSTA, h, 1);
        truth = 0;
    }
    g_post(h);
}

static void g_const(unsigned v)
{
    if (isbusy()) {
        g_flush();
    }
    g_new(PEND_CONST, v);
}

/* g_constl loads a long: the low word in MCAC and the high word in MCHI. */
static void g_constl(unsigned long v)
{
    g_const((unsigned)v);
    g_flush();
    g_set("MCHI", (unsigned char)(v >> 16));
    g_set("MCHI+1", (unsigned char)(v >> 24));
}

#define g_str(n) g_flush(); g_new(PEND_STR, (n))

/* g_gaddr puts the address of a global in MCAC, or that of what is at v in zero
 * page when g is NOG. */
static void g_gaddr(unsigned char g, unsigned v)
{
    if (isbusy()) {
        g_flush();
    }
    g_new(PEND_GLOB, v);
    pnd.g = g;
}

/* g_load loads variable v, which is in the frame, by the size of its type. */
static void g_load(unsigned char v)
{
    unsigned char t = vtype[v];

    if (csize[t] <= 2) {
        if (isbusy()) {
            g_flush();
        }
        g_new(csize[t] == 1 ? PEND_LOCB : PEND_LOC, v);
        if (csigned[t] && pend == PEND_LOCB) {
            late = LATE_SEXT;
        }
        return;
    }
    g_flush();
    g_slot(v);
    segest += 23;
    g_local(tLDA);
    fputs("  STA MCAC\n", outf);
    g_iny();
    fputs("  LDA (MCFP),Y\n  STA MCACH\n", outf);
    fputs("  INY\n  LDA (MCFP),Y\n  STA MCHI\n  INY\n  LDA (MCFP),Y\n  STA MCHI+1\n", outf);
}

/* g_store saves MCAC, which has been converted to its type, in variable v. */
static void g_store(unsigned char v)
{
    unsigned char t = vtype[v];
    struct hold h;

    if (vreg[v]) {
        g_zero(&h, PEND_GLOB, vreg[v]);
        g_storeat(&h, csize[t]);
        return;
    }
    if (pend == PEND_CONST && csize[t] <= 2) {
        g_unlazy();
        segest += 7;
        fprintf(outf, "  LDA #$%02X\n", pendv & 0xFF);
        g_slot(v);
        g_local(tSTA);
        if (csize[t] == 2) {
            g_iny();
            if ((pendv & 0xFF) != pendv >> 8) {
                fprintf(outf, "  LDA #$%02X\n", pendv >> 8);
            }
            fputs("  STA (MCFP),Y\n", outf);
        }
        return;
    }
    if (csize[t] == 1) {
        g_zero(&h, PEND_LOCB, v);
        g_storeat(&h, 1);
        return;
    }
    g_flush();
    if (csize[t] == 2) {
        segest += 5;
        varref(tLDY, v);
        fputs("  JSR MCSVW\n", outf);
        return;
    }
    g_slot(v);
    segest += 20;
    fputs("  LDA MCAC\n", outf);
    g_local(tSTA);
    g_iny();
    fputs("  LDA MCACH\n  STA (MCFP),Y\n", outf);
    fputs("  INY\n  LDA MCHI\n  STA (MCFP),Y\n  INY\n  LDA MCHI+1\n  STA (MCFP),Y\n", outf);
}

/* g_addr puts the address of variable v in MCAC. */
static void g_addr(unsigned char v)
{
    g_flush();
    segest += 7;
    if (vparam[v] == V_LARGE) {
        fprintf(outf, "  LDA #$%02X\n  LDX #$%02X\n  JSR MCFPAX\n", -vpos[v] & 0xFF, -vpos[v] >> 8);
        return;
    }
    varref(tLDA, v);
    fputs("  JSR MCFPADD\n", outf);
}

/* g_addoff adds a constant to the address in MCAC. */
static void g_addoff(unsigned off)
{
    if (off != 0) {
        if (!pnd.post && off + pnd.off < 254) {
            g_ptr();
        }
        if (pend == PEND_GLOB && pnd.via && off + pnd.off < 254) {
            pnd.off += off;
            return;
        }
        if ((pend == PEND_GLOB && !pnd.via) || pend == PEND_CONST) {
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

/* pushsize is how many bytes a value takes on the soft stack; size is that of a block. */
static unsigned char pushsize(unsigned char t, unsigned size)
{
    if (t == IR_BLOCK) {
        if (size == 0 || size > 240) {
            fail("struct of a size that cannot go by value");
        }
        return (unsigned char)size;
    }
    return (unsigned char)(islong(t) ? 4 : 2);
}

/* g_push puts the value of type t on the soft stack; a block has bsize bytes. */
static void g_push(unsigned char t)
{
    if (t == IR_BLOCK) {
        segest += 5;
        g_flush();
        fprintf(outf, "  LDA #$%02X\n  JSR MCPAG\n", pushsize(t, bsize));
        return;
    }
    if (pend != PEND_NONE && pend < PEND_LOC && isplain(&pnd) && !islong(t)) {
        segest += 5;
        g_unlazy();
        if (pend == PEND_CONST && pendv == 0) {
            fputs("  JSR MCPZ\n", outf);
        } else if (pend == PEND_CONST && pendv == 1) {
            fputs("  JSR MCPO\n", outf);
        } else if (pend == PEND_CONST && pendv < 256) {
            fprintf(outf, "  LDA #$%02X\n  JSR MCPB\n", pendv);
        } else {
            fputs("  JSR MCPK\n", outf);
            if (pend == PEND_CONST) {
                fprintf(outf, "  .byte $%02X, $%02X\n", pendv & 0xFF, pendv >> 8);
            } else if (pend == PEND_STR) {
                fprintf(outf, "  .byte <S_%u, >S_%u\n", pendv, pendv);
            } else {
                fprintf(outf, "  .byte <GV_%s+%u, >GV_%s+%u\n", GNAME(pnd.g), pendv, GNAME(pnd.g), pendv);
            }
        }
        g_new(PEND_NONE, 0);
        return;
    }
    if (!late && !jlab && !pnd.post && !islong(t)
        && (pend == PEND_A || pend == PEND_LOCB || pend == PEND_GB || pend == PEND_GW)) {
        g_unlazy();
        lft = pnd;
        lazy = 2;
        g_new(PEND_NONE, 0);
        return;
    }
    g_flush();
    if (islong(t)) {
        segest += 3;
        fputs("  JSR MCPUSHL\n", outf);
    } else {
        lazy = 1;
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
    fflag[f] |= F_POINTED;
    return "P_";
}

/* g_func puts the address of a function in MCAC. */
static void g_func(unsigned char f)
{
    g_flush();
    segest += 8;
    fprintf(outf, "  LDA #<%s%s\n  STA MCAC\n", g_funcname(f), FNAME(f));
    fprintf(outf, "  LDA #>%s%s\n  STA MCACH\n", g_funcname(f), FNAME(f));
}

static unsigned char usedptr; /* the program calls through a pointer */

/* g_callptr calls the function whose address was pushed before the arguments. */
static void g_callptr(unsigned bytes)
{
    g_flush();
    segest += 10;
    usedptr = 1;
    fprintf(outf, "  LDA #$%02X\n  JSR MCCALP\n  LDA #$%02X\n  JSR MCDROP\n", bytes, bytes + 2);
}

/* g_call calls function f; for the library A holds the bytes of arguments pushed,
 * which the caller then drops. */
static void g_call(unsigned char f, unsigned bytes)
{
    const char* name = FNAME(f);

    g_flush();
    segest += 15;
    uses(name);
    if (overlay && !(fflag[f] & (F_NEAR | F_RESIDENT))) {
        /* another segment, or not known yet: through MCFAR */
        fprintf(outf, "  LDA #$%02X\n  JSR MCFAR\n  .byte <F_%s, >F_%s, FSEG_%s\n", bytes, name, name, name);
    } else {
        if (!(fflag[f] & F_DEFINED)) {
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

/* g_funcstart opens a segment when the current one is full, and notes that function f
 * is in it. */
static void g_funcstart(unsigned char f)
{
    unsigned char i;

    if (!overlay) {
        return;
    }
    if (want != 0 || (!resident && (curseg < 0 || segest > segcap))) {
        for (i = 0; i < nfuncs; ++i) {
            fflag[i] &= ~F_NEAR; /* it is not in the segment to come */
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
    fflag[f] |= resident ? F_RESIDENT : F_NEAR;
}

static void g_return(const char* name)
{
    g_flush();
    segest += 3;
    fprintf(outf, "  %s E_%s\n", jump(), name);
}

/* g_epilogue ends the function and defines FS_name, the size of its locals, and
 * EN_name, what makes its frame: MCENTER, or a routine that also keeps the zero page
 * that the function uses, loads its register parameters, and makes room for large
 * ones. */
static void g_epilogue(const char* name, unsigned locals)
{
    unsigned last = 0;
    unsigned char i;

    g_flush();
    segest += 5;
    if (strcmp(name, "main") == 0) {
        g_set("MCAC", 0); /* the status when main has no return */
    }
    fprintf(outf, "E_%s:\n", name);
    if (mostregs) { /* they are the last of the locals */
        segest += 5;
        last = locals + 2 * mostregs - 1;
        fprintf(outf, "  LDY #$%02X\n  JSR MCRS%u\n", last, mostregs);
        if (marks) {
            fprintf(outf, "RS_%s = %u\n", name, mostregs);
        }
        locals = last + 1;
    }
    fprintf(outf, "  LDA #FS_%s\n  %s MCLEAVE\nFS_%s = $%02X\n", name, jump(), name, locals);
    if (curlarge != 0 || mostregs != 0) {
        segest += 4;
        fprintf(outf, "EN_%s:\n  JSR MCENTER\n", name);
        if (mostregs) {
            segest += 5;
            fprintf(outf, "  LDY #$%02X\n  JSR MCSV%u\n", last, mostregs);
        }
        for (i = 0; i < curparams; ++i) {
            if (vreg[i]) {
                segest += 6;
                varref(tLDY, i);
                fprintf(outf, "  LDA (MCFP),Y\n  STA $%02X\n", vreg[i]);
                if (csize[vtype[i]] == 2) {
                    segest += 5;
                    fprintf(outf, "  INY\n  LDA (MCFP),Y\n  STA $%02X\n", vreg[i] + 1);
                }
            }
        }
        if (curlarge != 0) {
            segest += 7;
            fprintf(outf, "  LDA #$%02X\n  LDX #$%02X\n  %s MCROOM\n", -curlarge & 0xFF, -curlarge >> 8, jump());
        } else {
            fputs("  RTS\n", outf);
        }
    } else {
        fprintf(outf, "EN_%s = MCENTER\n", name);
    }
    if (overlay) {
        fprintf(outf, "FSEG_%s = %d\n", name, curseg & 255); /* 255: resident */
    }
    fputs("\n", outf);
}

/* g_here writes a label, and those that go there. */
static void g_here(unsigned n)
{
    unsigned char i;

    truth = 0; /* others come here too */
    aflags = 0;
    fprintf(outf, "L_%u:\n", n);
    for (i = 0; i < nalias; ) {
        if (ato[i] == n) {
            fprintf(outf, "L_%u:\n", afrom[i]);
            --nalias;
            ato[i] = ato[nalias];
            afrom[i] = afrom[nalias];
        } else {
            ++i;
        }
    }
}

static void g_label(unsigned n)
{
    g_flush();
    g_here(n);
}

/* g_back writes label from with a jump to n, which the code before it skips. */
static void g_back(unsigned from, unsigned n)
{
    unsigned over = newlabel();

    segest += 6;
    fprintf(outf, "  %s L_%u\n", jump(), over);
    g_here(from);
    fprintf(outf, "  %s L_%u\nL_%u:\n", jump(), n, over);
}

static void g_jump(unsigned n)
{
    g_flush();
    segest += 3;
    fprintf(outf, "  %s L_%u\n", jump(), n);
}

/* A test is written out, as it is what loops do most: g_skip jumps to label n
 * with op, JEQ or JNE, which asm makes as long as it must be (ADR 0172). It
 * leaves out what the flags or a variable can tell without MCAC (ADR 0173). */
static void g_skip(const char* op, unsigned n)
{
    unsigned char want = (unsigned char)(op[1] == 'N');
    unsigned char on = want; /* the truth of what is pending that jumps */
    unsigned char low;
    unsigned char known;
    unsigned from = jlab;

    g_unlazy();
    jlab = 0;
    if (late == LATE_NOT) {
        on ^= 1;
    }
    if (pend == PEND_CONST || pend == PEND_KNOWN) {
        known = (unsigned char)((pendv != 0) == on);
        g_drop();
        if (known) {
            g_jump(n);
        }
    } else {
        low = late == LATE_LOW || late == LATE_SEXT;
        late = 0;
        known = truth;
        op = conds[on];
        if (low && pend == PEND_GW) {
            pend = PEND_GB;
        }
        if (pend == PEND_AC || pend < PEND_LOC || (pend == PEND_LOC && pendv > 255)) {
            if (pend != PEND_NONE) {
                g_flush();
                known = 0;
            }
            if (!known) {
                g_in(inLDA, 2);
                if (!low) {
                    g_in("ORA MCACH", 2);
                }
            }
        } else if (pend == PEND_CC) {
            op = conds[pendv ^ on ^ 1];
        } else if (pend == PEND_XA) {
            g_in("STX MCT0", 2);
            g_in("ORA MCT0", 2);
        } else if (pend == PEND_LOC && !low) {
            g_loc(&pnd, "MCLVW");
            g_in("ORA MCAC", 2);
        } else if (pend == PEND_GW) {
            g_y(&pnd);
            g_at(tLDA, &pnd, 0);
            if (isfar(&pnd)) {
                g_iny();
            }
            g_at("ORA", &pnd, 1);
            aflags = 1;
            g_post(&pnd);
            if (!aflags) {
                g_in("TAX", 1);
            }
        } else { /* a byte */
            if (pend < PEND_A) {
                g_lda(&pnd);
            }
            if (!aflags) {
                g_in("TAX", 1);
            }
        }
        g_drop();
        segest += 5;
        fprintf(outf, "  J%s L_%u\n", op, n);
    }
    if (from) {
        if (jval == want) {
            /* the label is still to come */
            if (nalias == MAXALIAS) {
                g_back(from - 1, n);
                return;
            }
            for (low = 0; low < nalias; ++low) {
                if (ato[low] == from - 1) {
                    ato[low] = n;
                }
            }
            afrom[nalias] = from - 1;
            ato[nalias++] = n;
        } else {
            g_here(from - 1);
        }
    }
}

#define g_jumpfalse(n) g_skip("JEQ", n)

/* g_jumptrue jumps back, to a label that has been written. */
static void g_jumptrue(unsigned n)
{
    unsigned from;

    if (jlab && jval) {
        from = jlab - 1;
        jlab = 0;
        g_skip("JNE", n);
        g_back(from, n);
        return;
    }
    g_skip("JNE", n);
}

/* g_join says that the value at hand is v when the code comes by way of label n,
 * and else whether what is pending is true. */
static void g_join(unsigned n, unsigned char v)
{
    if (jlab) {
        g_skip(v ? "JNE" : "JEQ", n);
        g_new(PEND_KNOWN, !v);
    } else if (pend == PEND_CONST) {
        g_new(PEND_KNOWN, pendv != 0);
    }
    g_unlazy();
    jlab = n + 1;
    jval = v;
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
    if (jlab || pend == PEND_KNOWN || pend == PEND_CC) { /* 0 or 1 */
        if (what == LATE_NOT) {
            if (pend == PEND_KNOWN) {
                pendv ^= 1;
            } else if (pend == PEND_CC) {
                pendv ^= 1;
            } else if ((pend != PEND_NONE && pend < PEND_LOC) || (pend == PEND_LOC && pendv > 255)
                       || late == LATE_LOW || late == LATE_SEXT) {
                return 0;
            } else {
                late = late == LATE_NOT ? LATE_BOOL : LATE_NOT;
            }
            jval ^= 1;
        }
        return 1;
    }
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
    }
    if (pend == PEND_XA) {
        g_in("TXA", 1);
        aflags = 1;
    }
    if (pend >= PEND_XA) {
        pend = PEND_A;
    }
    if (what == LATE_LOW && pend != PEND_NONE) {
        late = 0;
        return 1;
    }
    late = what;
    return 1;
}

/* The operators that are written in place, by the names of their helpers. */
#define IN_ADD 0
#define IN_SUB 1
#define IN_AND 2
#define IN_OR  3
#define IN_XOR 4
#define IN_EQ  5
#define IN_NE  6
#define IN_LT  7
#define IN_GE  8
#define IN_GT  9
#define IN_LE  10
#define IN_SHR 11
static const char* const inops[] = {"ADD", "SUB", "AND", "OR", "XOR", "EQ", "NE", "LT", "GE", "GT", "LE", "SHR", 0};
static const char* const inas[] = {"ADC", "SBC", "AND", "ORA", "EOR"};

#define isbyte(h) ((h)->kind == PEND_GB || (h)->kind == PEND_LOCB || (h)->kind == PEND_A \
                   || ((h)->kind == PEND_CONST && (h)->v < 256))

/* ishard is true for a byte that cannot be an operand without a change of A. */
#define ishard(h) ((h)->kind == PEND_A || (h)->post || (h)->ix == PEND_LOCB || (h)->ix == PEND_GW || (h)->ix == PEND_A || (h)->dbl)

static void g_swap(void)
{
    static struct hold h;

    h = lft;
    lft = pnd;
    pnd = h;
}

/* g_bytes works on two bytes in A. */
static void g_bytes(unsigned char op)
{
    if (op <= IN_NE && op != IN_SUB && lft.kind != PEND_A && (ishard(&pnd) || lft.kind == PEND_CONST)) {
        g_swap();
    }
    if (ishard(&pnd)) {
        if (lft.kind == PEND_A) {
            g_in("STA MCT1", 2);
            g_zero(&lft, PEND_GB, 0xC8);
        }
        g_lda(&pnd);
        g_in("STA MCT2", 2);
        g_zero(&pnd, PEND_GB, 0xCA);
    }
    g_lda(&lft);
    if (op == IN_SHR) {
        for (; pendv > 0; --pendv) {
            g_in("LSR A", 1);
            aflags = 1;
        }
        g_new(PEND_A, 0);
        return;
    }
    if (op < IN_EQ) {
        if (op <= IN_SUB) {
            g_in(op == IN_ADD ? "CLC" : "SEC", 1);
        }
        g_y(&pnd);
        g_at(inas[op], &pnd, 0);
        aflags = 1;
        g_new((unsigned char)(op == IN_ADD ? PEND_AC : op == IN_SUB ? PEND_AB : PEND_A), 0);
        return;
    }
    if (op > IN_NE || !aflags || pend != PEND_CONST || pendv != 0) {
        g_y(&pnd);
        g_at("CMP", &pnd, 0);
    }
    g_new(PEND_CC, op == IN_EQ ? CC_EQ : op == IN_NE ? CC_NE : op == IN_LT ? CC_LT : CC_GE);
}

/* g_words works on two words, one of them in zero page. */
static void g_words(unsigned char op, unsigned char uns)
{
    unsigned skip = nskips;

    if (op < IN_EQ) {
        if (op <= IN_SUB) {
            g_in(op == IN_ADD ? "CLC" : "SEC", 1);
        }
        g_word(tLDA, &lft, 0);
        g_word(inas[op], &pnd, 0);
        g_in("TAX", 1);
        g_word(tLDA, &lft, 1);
        g_word(inas[op], &pnd, 1);
        g_new(PEND_XA, 0);
        return;
    }
    if (op <= IN_NE) {
        if (lft.kind == PEND_CONST) {
            g_swap();
        }
        g_word(tLDA, &lft, 0);
        if (pend == PEND_CONST && pendv == 0) {
            g_word("ORA", &lft, 1);
        } else {
            g_word("CMP", &pnd, 0);
            segest += 2;
            ++nskips;
            fprintf(outf, "  BNE K_%u\n", skip);
            g_word(tLDA, &lft, 1);
            g_word("CMP", &pnd, 1);
            fprintf(outf, "K_%u:\n", skip);
        }
        g_new(PEND_CC, op == IN_EQ ? CC_EQ : CC_NE);
        return;
    }
    if (!uns && pend == PEND_CONST && pendv == 0) {
        g_word(tLDA, &lft, 1);
    } else {
        g_word(tLDA, &lft, 0);
        g_word("CMP", &pnd, 0);
        g_word(tLDA, &lft, 1);
        g_word("SBC", &pnd, 1);
        if (uns) {
            g_new(PEND_CC, op == IN_LT ? CC_LT : CC_GE);
            return;
        }
        segest += 4;
        ++nskips;
        fprintf(outf, "  BVC K_%u\n  EOR #$80\nK_%u:\n", skip, skip);
    }
    g_new(PEND_CC, op == IN_LT ? CC_MI : CC_PL);
}

/* g_place writes the operator of a helper in place, between lft and what is
 * pending, and returns 1; or returns 0. */
static unsigned char g_place(const char* name)
{
    unsigned char op;
    unsigned char uns = 0;
    unsigned char bytes = (unsigned char)(isbyte(&lft) && isbyte(&pnd));

    name += 2;
    if (name[0] == 'U') {
        uns = 1;
        ++name;
    }
    for (op = 0; inops[op] != 0 && strcmp(name, inops[op]) != 0; ++op) {
    }
    if (inops[op] == 0 || (op == IN_SHR && !(bytes && pend == PEND_CONST && pendv < 8))) {
        return 0;
    }
    if (!bytes && !(isword(&lft) && isword(&pnd) && (isreg(&lft) || isreg(&pnd)))) {
        return 0;
    }
    lazy = 0;
    if (op == IN_GT || op == IN_LE) { /* the same as < and >= */
        if (bytes && pend == PEND_CONST) {
            if (pendv == 255) {
                g_new(PEND_CONST, op == IN_LE);
                return 1;
            }
            ++pendv;
            op = op == IN_GT ? IN_GE : IN_LT;
        } else {
            g_swap();
            op = op == IN_GT ? IN_LT : IN_GE;
        }
    }
    if (bytes) {
        g_bytes(op);
    } else {
        g_words(op, uns);
    }
    return 1;
}

/* g_through loads the byte or word that a pointer points to, which is counted up
 * or down after that. */
static void g_through(unsigned char wide)
{
    struct hold h;

    g_unlazy();
    h = pnd;
    h.via = 1;
    g_y(&h);
    g_at(tLDA, &h, 0);
    aflags = 1;
    if (wide) {
        g_in("TAX", 1);
        g_iny();
        g_at(tLDA, &h, 1);
    }
    h.via = 0;
    g_post(&h);
    g_new((unsigned char)(wide ? PEND_XA : PEND_A), 0);
}

/* g_helper calls a crt.asm helper that combines the pushed word with MCAC. A
 * pending constant is folded into a cast, passed to one of the
 * byteops in A, or used as the address of a load. */
static void g_helper(const char* name)
{
    struct hold h;
    unsigned char i;
    unsigned char wide;

    if (lazy == 2 && !late && !jlab) {
        if (strcmp(name, "MCXCH") == 0 && lft.kind != PEND_A && !pnd.post
            && (pend == PEND_CONST || pend == PEND_LOCB || pend == PEND_GB || pend == PEND_GW)) {
            g_swap();
            truth = 0;
            return;
        }
        if (g_place(name)) {
            return;
        }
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
            g_left();
            if (lazy && pendv == 0 && (strcmp(name, "MCEQ") == 0 || strcmp(name, "MCNE") == 0)) {
                late = name[2] == 'E' ? LATE_NOT : LATE_BOOL;
            } else {
                fprintf(outf, "  LDA #$%02X\n  JSR %s%c\n", pendv, name, lazy ? 'C' : 'B');
                truth = compares;
            }
            segest += 5;
            lazy = 0;
            i = truth;
            g_new(PEND_NONE, 0);
            truth = i;
            return;
        }
    }
    for (i = LATE_LOW; i <= LATE_NOT; ++i) {
        if (strcmp(name + 2, latefn[i]) == 0 && g_late(i)) {
            return;
        }
    }
    if (!jlab && late <= LATE_SEXT && strcmp(name, "MCSTB") == 0) {
        late = 0; /* it stores the low byte */
    }
    if (lazy && !late && !jlab && isbyteop(name)
        && (pend == PEND_LOCB || (pend == PEND_LOC && pendv < 256) || pend == PEND_GW || pend == PEND_GB)) {
        g_left();
        if (pend < PEND_GW) {
            g_loc(&pnd, pend == PEND_LOCB ? "MCMVB" : "MCMVW");
        } else {
            g_ax(&pnd, 1);
            if (strcmp(name, "MCADD") == 0) {
                g_in(inADAX, 3);
                name = 0;
            } else {
                g_in("JSR MCMVA", 3);
            }
        }
        lazy = 0;
        g_new(PEND_NONE, 0);
        if (name != 0) {
            segest += 3;
            fprintf(outf, "  JSR %sD\n", name);
        }
        truth = compares;
        return;
    }
    if (strcmp(name, "MCLDW") == 0 || strcmp(name, "MCLDB") == 0) {
        wide = (unsigned char)(name[4] == 'W');
        if (pnd.post && isreg(&pnd) && !late) {
            g_through(wide);
            return;
        }
        g_ptr();
        if (pend == PEND_GLOB && pnd.ix == PEND_A) {
            g_at(wide ? "LDX" : tLDA, &pnd, 0);
            if (wide) {
                g_at(tLDA, &pnd, 1);
            }
            aflags = 1;
            g_new((unsigned char)(wide ? PEND_XA : PEND_A), 0);
            return;
        }
        if (pend == PEND_GLOB) {
            pend = wide ? PEND_GW : PEND_GB;
            return;
        }
        if (pend == PEND_XA) {
            g_in("STX MCT0", 2);
            g_in("STA MCT0+1", 2);
            g_new(PEND_GW, 0xC6);
            pnd.g = NOG;
            g_through(wide);
            return;
        }
        if (g_hold(&h)) {
            g_unlazy();
            if (h.kind == PEND_LOC) {
                g_loc(&h, wide ? "MCPLW" : "MCPLB");
                return;
            }
            g_abs("LDA ", &h, 0);
            if (wide) {
                g_abs("LDX ", &h, 1);
                g_in(inKW, 3);
            } else {
                aflags = 1;
                g_new(PEND_A, 0);
            }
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
    g_flush();
    g_set("MCT1", (unsigned char)size);
    g_set("MCT1+1", (unsigned char)(size >> 8));
    g_in("JSR MCCOPY", 3);
}

/* g_temp copies the struct at hand, which may lie in a frame that has ended,
 * to the variable v, and leaves the address of that. */
static void g_temp(unsigned char v)
{
    g_flush();
    segest += 13;
    fputs("  LDA MCAC\n  STA MCT1\n  LDA MCACH\n  STA MCT1+1\n", outf);
    g_addr(v);
    fprintf(outf, "  LDA #$%02X\n  JSR MCTMP\n", pushsize(vtype[v], vsize[v]));
}

/* g_scale multiplies MCAC by the size of what a pointer points to. */
static void g_scale(unsigned size)
{
    if (pend == PEND_CONST) {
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

