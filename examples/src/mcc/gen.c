/* gen.c: 6502 assembly text for each construct (ADR 0086, 0089, 0091). A
 * value of up to 2 bytes lives in MCAC, a long in MCAC and MCHI; an operator's
 * left operand is pushed on the soft stack, 2 bytes or 4. See lib/mcc/crt.asm
 * for the calling convention.
 *
 * A constant or an address is not written at once: it stays pending until the
 * next construct, which either fuses with it (a push, a byte operand, a load
 * through the address) or writes it out first with g_flush. A push waits too
 * (lazy), so an operator whose right side is a byte constant needs none: MCAC
 * still holds the left side, and MCxxC works on it there. Every function
 * that reads or changes MCAC, or ends a straight run of code, calls g_flush. */

/* dry is set while parsing the operand of sizeof: nothing is written. */
static unsigned char dry;

/* Overlay mode (mcc -overlay, ADR 0091): each function goes into a segment of
 * about segcap bytes, which the assembler keeps in aux memory and which runs
 * from a window in main memory. segest counts the bytes written to the
 * segment so far, from the size each g_ function writes. */
#define MAXSEG   6
#define SEGCAP   16000
#define FUNCMAX  20800 /* estimated bytes: a function may not be larger than the window */
static unsigned char overlay;
static unsigned segcap = SEGCAP;
static int curseg = -1;
static unsigned char nseg;
static unsigned segest;
static unsigned funcest; /* segest at the start of the function being written */

#define PEND_NONE  0
#define PEND_CONST 1
#define PEND_STR   2
#define PEND_GLOB  3

static unsigned char pend;
static unsigned pendv;
static char pendglob[MAXNAME];
static unsigned char lazy;    /* MCAC is to be pushed, before what is pending */

static void g_unlazy(void)
{
    if (lazy) {
        lazy = 0;
        fputs("  JSR MCPUSH\n", outf);
    }
}

/* g_flush writes a pending constant or address as the four instructions that
 * load MCAC. */
static void g_flush(void)
{
    g_unlazy();
    if (pend != PEND_NONE) {
        segest += 8;
    }
    if (pend == PEND_CONST) {
        fprintf(outf, "  LDA #$%02X\n  STA MCAC\n  LDA #$%02X\n  STA MCACH\n", pendv & 0xFF, pendv >> 8);
    } else if (pend == PEND_STR) {
        fprintf(outf, "  LDA #<S_%u\n  STA MCAC\n  LDA #>S_%u\n  STA MCACH\n", pendv, pendv);
    } else if (pend == PEND_GLOB) {
        fprintf(outf, "  LDA #<GV_%s\n  STA MCAC\n  LDA #>GV_%s\n  STA MCACH\n", pendglob, pendglob);
    }
    pend = PEND_NONE;
}

/* g_pendword writes the pending operand as a word: .byte lo, hi. */
static void g_pendword(void)
{
    if (pend == PEND_CONST) {
        fprintf(outf, "  .byte $%02X, $%02X\n", pendv & 0xFF, pendv >> 8);
    } else if (pend == PEND_STR) {
        fprintf(outf, "  .byte <S_%u, >S_%u\n", pendv, pendv);
    } else {
        fprintf(outf, "  .byte <GV_%s, >GV_%s\n", pendglob, pendglob);
    }
}

static void g_const(unsigned v)
{
    if (dry) {
        return;
    }
    if (pend != PEND_NONE) {
        g_flush();
    }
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
    g_flush();
    pend = PEND_GLOB;
    strcpy(pendglob, name);
}

/* g_load loads variable v by the size of its type. */
static void g_load(unsigned char v)
{
    char o[28];
    unsigned char t = vtype[v];

    if (dry) {
        return;
    }
    g_flush();
    segest += 8;
    varref(o, v);
    if (tbytes[t] == 1) {
        fprintf(outf, "  LDY #%s\n  JSR MCLVB\n", o);
        if (tsigned[t]) {
            fputs("  JSR MCSEXT\n", outf);
        }
        return;
    }
    if (tbytes[t] == 2) {
        fprintf(outf, "  LDY #%s\n  JSR MCLVW\n", o);
        return;
    }
    segest += 20;
    fprintf(outf, "  LDY #%s\n  LDA (MCFP),Y\n  STA MCAC\n", o);
    fputs("  INY\n  LDA (MCFP),Y\n  STA MCACH\n", outf);
    fputs("  INY\n  LDA (MCFP),Y\n  STA MCHI\n  INY\n  LDA (MCFP),Y\n  STA MCHI+1\n", outf);
}

/* g_store saves MCAC in variable v. A char keeps only its low byte, and MCAC
 * is left as the value stored. */
static void g_store(unsigned char v)
{
    char o[28];
    unsigned char t = vtype[v];

    if (dry) {
        return;
    }
    g_flush();
    segest += 10;
    varref(o, v);
    if (tbytes[t] == 1) {
        fputs(tsigned[t] ? "  JSR MCSEXT\n" : "  LDA #$00\n  STA MCACH\n", outf);
    }
    if (tbytes[t] <= 2) {
        fprintf(outf, "  LDY #%s\n  JSR %s\n", o, tbytes[t] == 1 ? "MCSVB" : "MCSVW");
        return;
    }
    segest += 20;
    fprintf(outf, "  LDY #%s\n  LDA MCAC\n  STA (MCFP),Y\n", o);
    fputs("  INY\n  LDA MCACH\n  STA (MCFP),Y\n", outf);
    fputs("  INY\n  LDA MCHI\n  STA (MCFP),Y\n  INY\n  LDA MCHI+1\n  STA (MCFP),Y\n", outf);
}

/* g_addr puts the address of variable v in MCAC. */
static void g_addr(unsigned char v)
{
    char o[28];

    if (dry) {
        return;
    }
    g_flush();
    segest += 5;
    varref(o, v);
    fprintf(outf, "  LDA #%s\n  JSR MCFPADD\n", o);
}

/* g_addoff adds a constant to the address in MCAC. */
static void g_addoff(unsigned off)
{
    if (!dry && off != 0) {
        g_flush();
        segest += 14;
        fprintf(outf, "  CLC\n  LDA MCAC\n  ADC #$%02X\n  STA MCAC\n  LDA MCACH\n  ADC #$%02X\n  STA MCACH\n", off & 0xFF, off >> 8);
    }
}

/* g_initbyte stores a constant byte at an offset in the frame. */
static void g_initbyte(unsigned off, unsigned char b)
{
    g_flush();
    segest += 6;
    fprintf(outf, "  LDA #$%02X\n  LDY #$%02X\n  STA (MCFP),Y\n", b, off);
}

/* g_push puts the value of type t on the soft stack. */
static void g_push(unsigned char t)
{
    if (dry) {
        return;
    }
    segest += 5;
    if (pend != PEND_NONE && !islong(t)) {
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

/* g_call calls F_name; A holds the bytes of arguments pushed, which the
 * caller then drops. */
static void g_call(const char* name, unsigned bytes)
{
    int f;

    if (dry) {
        return;
    }
    g_flush();
    segest += 15;
    f = findfunc(name);
    if (overlay && !(f >= 0 && FDEFINED(f) && FSEG(f) == curseg)) {
        /* another segment, or the library: through MCFAR */
        fprintf(outf, "  LDA #$%02X\n  JSR MCFAR\n  .byte <F_%s, >F_%s, FSEG_%s\n", bytes, name, name, name);
    } else {
        fprintf(outf, "  LDA #$%02X\n  JSR F_%s\n", bytes, name);
    }
    if (bytes != 0) {
        fprintf(outf, "  LDA #$%02X\n  JSR MCDROP\n", bytes);
    }
}

/* g_funcstart opens a segment when the current one is full, and says which
 * segment the function is in. */
static void g_funcstart(const char* name)
{
    int f;

    if (!overlay) {
        return;
    }
    if (curseg < 0 || segest > segcap) {
        if (nseg >= MAXSEG) {
            fail("program needs more than 6 overlay segments");
        }
        curseg = nseg++;
        segest = 0;
        fprintf(outf, ".overlay %d\n", curseg);
    }
    f = findfunc(name);
    fsig[f] = (unsigned char)((fsig[f] & 31) | (curseg << 5));
    funcest = segest;
}

/* g_datastart and g_dataend put file-scope data in main memory, where it stays
 * while segments come and go, then return to the segment. */
static void g_datastart(void)
{
    if (overlay && curseg >= 0) {
        fputs(".overlay\n", outf);
    }
}

static void g_dataend(void)
{
    if (overlay && curseg >= 0) {
        fprintf(outf, ".overlay %d\n", curseg);
    }
}

static void g_prologue(const char* name)
{
    g_flush();
    segest += 5;
    fprintf(outf, "F_%s:\n  LDA #FS_%s\n  JSR MCENTER\n", name, name);
}

static void g_return(const char* name)
{
    if (!dry) {
        g_flush();
        segest += 3;
        fprintf(outf, "  JMP E_%s\n", name);
    }
}

/* g_epilogue ends the function and defines FS_name, the size of its locals. */
static void g_epilogue(const char* name, unsigned locals)
{
    g_flush();
    segest += 5;
    fprintf(outf, "E_%s:\n  LDA #FS_%s\n  JMP MCLEAVE\nFS_%s = $%02X\n", name, name, name, locals);
    if (overlay) {
        if (segest - funcest > FUNCMAX) {
            fail2("function too large for an overlay: ", name);
        }
        fprintf(outf, "FSEG_%s = %d\n", name, curseg);
    }
    fputs("\n", outf);
}

/* Labels: L_<n> for jump targets, K_<n> for the short skips inside a test. */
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

/* A test is one helper call with the target after it: JSR MCJZ jumps when MCAC
 * is zero, JSR MCJNZ when it is not. */
static void g_jumpfalse(unsigned n)
{
    if (!dry) {
        g_flush();
        segest += 5;
        fprintf(outf, "  JSR MCJZ\n  .byte <L_%u, >L_%u\n", n, n);
    }
}

static void g_jumptrue(unsigned n)
{
    if (!dry) {
        g_flush();
        segest += 5;
        fprintf(outf, "  JSR MCJNZ\n  .byte <L_%u, >L_%u\n", n, n);
    }
}

/* g_casejump jumps to label n when MCAC is v. */
static void g_casejump(unsigned v, unsigned n)
{
    g_flush();
    segest += 15;
    fprintf(outf, "  LDA MCAC\n  CMP #$%02X\n  BNE K_%u\n  LDA MCACH\n  CMP #$%02X\n  BNE K_%u\n  JMP L_%u\nK_%u:\n",
            v & 0xFF, nskips, v >> 8, nskips, n, nskips);
    ++nskips;
}

/* Helpers with a form that takes a byte constant in A: MCEQB for a pushed left
 * side, and MCEQC for one still in MCAC. */
static const char* byteops[] = {"MCEQ", "MCNE", "MCLT", "MCGT", "MCLE", "MCGE", "MCADD", "MCSUB", "MCMUL", "MCAND", "MCOR", "MCSTB", 0};

/* g_helper calls a crt.asm helper that combines the pushed word with MCAC. A
 * pending constant is folded into a cast, passed to one of the
 * byteops in A, or used as the address of a load. */
static void g_helper(const char* name)
{
    unsigned char i;

    if (dry) {
        return;
    }
    segest += 5;
    if (pend == PEND_CONST) {
        if (strcmp(name, "MCLOW") == 0) {
            pendv &= 0xFF;
            return;
        }
        if (strcmp(name, "MCSEXT") == 0) {
            pendv = (pendv & 0x80) ? (pendv | 0xFF00) : (pendv & 0xFF);
            return;
        }
        if (pendv < 256) {
            for (i = 0; byteops[i] != 0; ++i) {
                if (strcmp(name, byteops[i]) == 0) {
                    fprintf(outf, "  LDA #$%02X\n  JSR %s%c\n", pendv, name, lazy ? 'C' : 'B');
                    lazy = 0;
                    pend = PEND_NONE;
                    return;
                }
            }
        }
    }
    if (pend == PEND_GLOB && (strcmp(name, "MCLDW") == 0 || strcmp(name, "MCLDB") == 0)) {
        fprintf(outf, "  JSR %sG\n", name);
        g_pendword();
        pend = PEND_NONE;
        return;
    }
    g_flush();
    fprintf(outf, "  JSR %s\n", name);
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
