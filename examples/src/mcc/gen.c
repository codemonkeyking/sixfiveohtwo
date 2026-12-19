/* gen.c: 6502 assembly text for each construct (ADR 0086). The values live
 * in MCAC; an operator's left operand is pushed on the soft stack. See
 * lib/mcc/crt.asm for the calling convention. */

static void g_const(unsigned v)
{
    fprintf(outf, "  LDA #$%02X\n  STA MCAC\n  LDA #$%02X\n  STA MCACH\n", v & 0xFF, v >> 8);
}

static void g_str(unsigned n)
{
    fprintf(outf, "  LDA #<S_%u\n  STA MCAC\n  LDA #>S_%u\n  STA MCACH\n", n, n);
}

static void g_load(unsigned char off)
{
    fprintf(outf, "  LDY #$%02X\n  LDA (MCFP),Y\n  STA MCAC\n  INY\n  LDA (MCFP),Y\n  STA MCACH\n", off);
}

/* g_store saves MCAC in the slot; a plain char keeps only its low byte. */
static void g_store(unsigned char off, unsigned char isch)
{
    if (isch) {
        fputs("  LDA #$00\n  STA MCACH\n", outf);
    }
    fprintf(outf, "  LDY #$%02X\n  LDA MCAC\n  STA (MCFP),Y\n  INY\n  LDA MCACH\n  STA (MCFP),Y\n", off);
}

static void g_push(void) { fputs("  JSR MCPUSH\n", outf); }
static void g_neg(void) { fputs("  JSR MCNEG\n", outf); }

static void g_call(const char* name, unsigned char nargs)
{
    fprintf(outf, "  LDA #$%02X\n  JSR F_%s\n", nargs, name);
    if (nargs != 0) {
        fprintf(outf, "  LDA #$%02X\n  JSR MCDROP\n", 2 * nargs);
    }
}

static void g_prologue(const char* name, unsigned char locals)
{
    fprintf(outf, "F_%s:\n  LDA #$%02X\n  JSR MCENTER\n", name, locals);
}

static void g_return(const char* name)
{
    fprintf(outf, "  JMP E_%s\n", name);
}

static void g_epilogue(const char* name, unsigned char locals)
{
    fprintf(outf, "E_%s:\n  LDA #$%02X\n  JMP MCLEAVE\n\n", name, locals);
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
    fprintf(outf, "L_%u:\n", n);
}

static void g_jump(unsigned n)
{
    fprintf(outf, "  JMP L_%u\n", n);
}

/* A test jumps over a JMP, so no branch is ever out of range. */
static void g_jumpfalse(unsigned n)
{
    fprintf(outf, "  LDA MCAC\n  ORA MCACH\n  BNE K_%u\n  JMP L_%u\nK_%u:\n", nskips, n, nskips);
    ++nskips;
}

static void g_jumptrue(unsigned n)
{
    fprintf(outf, "  LDA MCAC\n  ORA MCACH\n  BEQ K_%u\n  JMP L_%u\nK_%u:\n", nskips, n, nskips);
    ++nskips;
}

/* g_helper calls a crt.asm helper that combines the pushed word with MCAC. */
static void g_helper(const char* name)
{
    fprintf(outf, "  JSR %s\n", name);
}
