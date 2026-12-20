/* gen.c: 6502 assembly text for each construct (ADR 0086, 0089). A value of
 * up to 2 bytes lives in MCAC, a long in MCAC and MCHI; an operator's left
 * operand is pushed on the soft stack, 2 bytes or 4. See lib/mcc/crt.asm for
 * the calling convention. */

/* dry is set while parsing the operand of sizeof: nothing is written. */
static unsigned char dry;

static void g_const(unsigned v)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #$%02X\n  STA MCAC\n  LDA #$%02X\n  STA MCACH\n", v & 0xFF, v >> 8);
}

/* g_constl loads a long: the low word in MCAC and the high word in MCHI. */
static void g_constl(unsigned long v)
{
    if (dry) {
        return;
    }
    g_const((unsigned)v);
    fprintf(outf, "  LDA #$%02X\n  STA MCHI\n  LDA #$%02X\n  STA MCHI+1\n", (unsigned)(v >> 16) & 0xFF, (unsigned)(v >> 24));
}

static void g_str(unsigned n)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #<S_%u\n  STA MCAC\n  LDA #>S_%u\n  STA MCACH\n", n, n);
}

/* g_gaddr puts the address of a global in MCAC. */
static void g_gaddr(const char* name)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #<GV_%s\n  STA MCAC\n  LDA #>GV_%s\n  STA MCACH\n", name, name);
}

/* g_load loads variable v by the size of its type. */
static void g_load(unsigned char v)
{
    char o[28];
    unsigned char t = vtype[v];

    if (dry) {
        return;
    }
    varref(o, v);
    fprintf(outf, "  LDY #%s\n  LDA (MCFP),Y\n  STA MCAC\n", o);
    if (tbytes[t] == 1) {
        fputs("  LDA #$00\n  STA MCACH\n", outf);
        if (tsigned[t]) {
            fputs("  JSR MCSEXT\n", outf);
        }
        return;
    }
    fputs("  INY\n  LDA (MCFP),Y\n  STA MCACH\n", outf);
    if (tbytes[t] == 4) {
        fputs("  INY\n  LDA (MCFP),Y\n  STA MCHI\n  INY\n  LDA (MCFP),Y\n  STA MCHI+1\n", outf);
    }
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
    varref(o, v);
    if (tbytes[t] == 1) {
        fputs(tsigned[t] ? "  JSR MCSEXT\n" : "  LDA #$00\n  STA MCACH\n", outf);
    }
    fprintf(outf, "  LDY #%s\n  LDA MCAC\n  STA (MCFP),Y\n", o);
    if (tbytes[t] >= 2) {
        fputs("  INY\n  LDA MCACH\n  STA (MCFP),Y\n", outf);
    }
    if (tbytes[t] == 4) {
        fputs("  INY\n  LDA MCHI\n  STA (MCFP),Y\n  INY\n  LDA MCHI+1\n  STA (MCFP),Y\n", outf);
    }
}

/* g_addr puts the address of variable v in MCAC. */
static void g_addr(unsigned char v)
{
    char o[28];

    if (dry) {
        return;
    }
    varref(o, v);
    fprintf(outf, "  LDA #%s\n  JSR MCFPADD\n", o);
}

/* g_addoff adds a constant to the address in MCAC. */
static void g_addoff(unsigned off)
{
    if (!dry && off != 0) {
        fprintf(outf, "  CLC\n  LDA MCAC\n  ADC #$%02X\n  STA MCAC\n  LDA MCACH\n  ADC #$%02X\n  STA MCACH\n", off & 0xFF, off >> 8);
    }
}

/* g_initbyte stores a constant byte at an offset in the frame. */
static void g_initbyte(unsigned off, unsigned char b)
{
    fprintf(outf, "  LDA #$%02X\n  LDY #$%02X\n  STA (MCFP),Y\n", b, off);
}

/* g_push puts the value of type t on the soft stack. */
static void g_push(unsigned char t)
{
    if (!dry) {
        fputs(islong(t) ? "  JSR MCPUSHL\n" : "  JSR MCPUSH\n", outf);
    }
}

static void g_neg(void)
{
    if (!dry) {
        fputs("  JSR MCNEG\n", outf);
    }
}

/* g_call calls F_name; A holds the bytes of arguments pushed, which the
 * caller then drops. */
static void g_call(const char* name, unsigned bytes)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #$%02X\n  JSR F_%s\n", bytes, name);
    if (bytes != 0) {
        fprintf(outf, "  LDA #$%02X\n  JSR MCDROP\n", bytes);
    }
}

static void g_prologue(const char* name)
{
    fprintf(outf, "F_%s:\n  LDA #FS_%s\n  JSR MCENTER\n", name, name);
}

static void g_return(const char* name)
{
    if (!dry) {
        fprintf(outf, "  JMP E_%s\n", name);
    }
}

/* g_epilogue ends the function and defines FS_name, the size of its locals. */
static void g_epilogue(const char* name, unsigned locals)
{
    fprintf(outf, "E_%s:\n  LDA #FS_%s\n  JMP MCLEAVE\nFS_%s = $%02X\n\n", name, name, name, locals);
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
        fprintf(outf, "L_%u:\n", n);
    }
}

static void g_jump(unsigned n)
{
    if (!dry) {
        fprintf(outf, "  JMP L_%u\n", n);
    }
}

/* A test jumps over a JMP, so no branch is ever out of range. */
static void g_jumpfalse(unsigned n)
{
    if (!dry) {
        fprintf(outf, "  LDA MCAC\n  ORA MCACH\n  BNE K_%u\n  JMP L_%u\nK_%u:\n", nskips, n, nskips);
        ++nskips;
    }
}

static void g_jumptrue(unsigned n)
{
    if (!dry) {
        fprintf(outf, "  LDA MCAC\n  ORA MCACH\n  BEQ K_%u\n  JMP L_%u\nK_%u:\n", nskips, n, nskips);
        ++nskips;
    }
}

/* g_casejump jumps to label n when MCAC is v. */
static void g_casejump(unsigned v, unsigned n)
{
    fprintf(outf, "  LDA MCAC\n  CMP #$%02X\n  BNE K_%u\n  LDA MCACH\n  CMP #$%02X\n  BNE K_%u\n  JMP L_%u\nK_%u:\n",
            v & 0xFF, nskips, v >> 8, nskips, n, nskips);
    ++nskips;
}

/* g_helper calls a crt.asm helper that combines the pushed word with MCAC. */
static void g_helper(const char* name)
{
    if (!dry) {
        fprintf(outf, "  JSR %s\n", name);
    }
}

/* g_copy copies size bytes from the address in MCAC to the one pushed. */
static void g_copy(unsigned size)
{
    if (!dry) {
        fprintf(outf, "  LDA #$%02X\n  STA MCT1\n  LDA #$%02X\n  STA MCT1+1\n  JSR MCCOPY\n", size & 0xFF, size >> 8);
    }
}

/* g_scale multiplies MCAC by the size of what a pointer points to. */
static void g_scale(unsigned size)
{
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
