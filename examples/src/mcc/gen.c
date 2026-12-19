/* gen.c: 6502 assembly text for each construct (ADR 0086). The values live
 * in MCAC; an operator's left operand is pushed on the soft stack. See
 * lib/mcc/crt.asm for the calling convention. */

/* dry is set while parsing the operand of sizeof: nothing is written. */
static unsigned char dry;

static void g_const(unsigned v)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #$%02X\n  STA MCAC\n  LDA #$%02X\n  STA MCACH\n", v & 0xFF, v >> 8);
}

static void g_str(unsigned n)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #<S_%u\n  STA MCAC\n  LDA #>S_%u\n  STA MCACH\n", n, n);
}

static void g_load(unsigned char v)
{
    char o[28];

    if (dry) {
        return;
    }
    varref(o, v);
    fprintf(outf, "  LDY #%s\n  LDA (MCFP),Y\n  STA MCAC\n  INY\n  LDA (MCFP),Y\n  STA MCACH\n", o);
}

/* g_store saves MCAC in the slot; a plain char keeps only its low byte. */
static void g_store(unsigned char v, unsigned char isch)
{
    char o[28];

    if (dry) {
        return;
    }
    varref(o, v);
    if (isch) {
        fputs("  LDA #$00\n  STA MCACH\n", outf);
    }
    fprintf(outf, "  LDY #%s\n  LDA MCAC\n  STA (MCFP),Y\n  INY\n  LDA MCACH\n  STA (MCFP),Y\n", o);
}

/* g_addr puts the address of the slot in MCAC. */
static void g_addr(unsigned char v)
{
    char o[28];

    if (dry) {
        return;
    }
    varref(o, v);
    fprintf(outf, "  LDA #%s\n  JSR MCFPADD\n", o);
}

static void g_push(void)
{
    if (!dry) {
        fputs("  JSR MCPUSH\n", outf);
    }
}

static void g_neg(void)
{
    if (!dry) {
        fputs("  JSR MCNEG\n", outf);
    }
}

static void g_call(const char* name, unsigned char nargs)
{
    if (dry) {
        return;
    }
    fprintf(outf, "  LDA #$%02X\n  JSR F_%s\n", nargs, name);
    if (nargs != 0) {
        fprintf(outf, "  LDA #$%02X\n  JSR MCDROP\n", 2 * nargs);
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
static void g_epilogue(const char* name, unsigned char locals)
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
