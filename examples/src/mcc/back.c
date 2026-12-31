/* back.c: reads the intermediate form (ir.c) and has gen.c write the assembly. There
 * is a function r_... for each record, which reads the operands. */

static const char cutoff[] = "not a whole intermediate form";
static unsigned char irlen;

static unsigned char rb(void)
{
    if (irpos == irlen) {
        irlen = (unsigned char)fread(irbuf, 1, IRBLOCK, irf);
        irpos = 0;
        if (irlen == 0) {
            fail(cutoff);
        }
    }
    return irbuf[irpos++];
}

static unsigned rw(void)
{
    unsigned char low = rb();

    return low | (unsigned)rb() << 8;
}

/* rtype reads a type; bsize is the size of a block then. */
static unsigned char rtype(void)
{
    unsigned char t = rb();

    if (t >= IR_BLOCK) {
        if (t > IR_BLOCK) {
            fail(cutoff);
        }
        bsize = rw();
    }
    return t;
}

/* rtext reads text into s, which has room for size characters, and returns s. What
 * does not fit is left out. */
static char* rtext(char* s, unsigned char size)
{
    unsigned char n = 0;
    unsigned char c;

    while ((c = rb()) != 0) {
        if (n < size - 1) {
            s[n] = (char)c;
            ++n;
        }
    }
    s[n] = 0;
    return s;
}

static char text[128];
#define RTEXT() rtext(text, sizeof(text))

/* The place at hand is the variable lvar, or else its address is the value at hand. */
#define NOVAR 255
static unsigned char lvar = NOVAR;

/* What waits while other code is written: a place to store to, or the pointer before
 * an index. */
#define A_VAR    1 /* the variable v */
#define A_PUSHED 2 /* at the address on the soft stack */
#define A_HELD   3 /* at the address in h */
struct aside {
    unsigned char kind;
    unsigned char v;
    struct hold h;
};
#define MAXASIDE 48
static struct aside asides[MAXASIDE];
static struct aside* top = asides;

static struct aside* newaside(void)
{
    if (top == asides + MAXASIDE) {
        fail("nested too deeply");
    }
    return top++;
}

/* ---- the file and the lines ---- */

static void r_file(void)
{
    rtext(srcname, sizeof(srcname));
}

static void r_line(void)
{
    errline = rw();
    if (curseg >= 0 && segest - funcest > FUNCMAX) { /* before segest can wrap round */
        fail2("function too large for an overlay: ", curfunc);
    }
    if (marks) {
        fprintf(outf, ";@%u %s\n", errline, srcname);
    }
}

static void r_note(void)
{
    unsigned char c;

    g_endbytes();
    fputs(";@", outf);
    while ((c = rb()) != 0) {
        fputc(c, outf);
    }
    fputc('\n', outf);
}

/* ---- functions and variables ---- */

static void r_func(void)
{
    unsigned char f = rb();

    nmput(NMSLOT(NM_FUNCS, f), RTEXT());
    fflag[f] = rb() ? F_RESIDENT : 0; /* the library stays */
    nfuncs = (unsigned char)(f + 1);
}

static void r_global(void)
{
    unsigned char g = rb();

    nmput(NMSLOT(NM_GLOBS, g), RTEXT());
}

static void r_begin(void)
{
    unsigned char f = rb();

    strcpy(curfunc, FNAME(f));
    fflag[f] |= F_DEFINED;
    g_funcstart(f);
    if (marks) {
        fputs(";@e 0\n", outf);
    }
    infunc = 1;
    nvars = 0;
    mostregs = 0;
    curparams = 0;
    curpbytes = 0;
    curlocals = 0;
    curlarge = 0;
}

/* variable reads what IR_PARAM and IR_LOCAL have, but for the note. */
static unsigned char variable(unsigned char param)
{
    unsigned char v = rb();
    unsigned char t = rtype();

    if (v >= MAXVARS) {
        fail(cutoff);
    }
    for (; nvars < v; ++nvars) {
        vreg[nvars] = 0; /* a name for a global */
    }
    vtype[v] = t;
    vsize[v] = t == IR_BLOCK ? bsize : csize[t];
    vparam[v] = param;
    place(v, rb(), param ? pushsize(t, bsize) : 0);
    nvars = (unsigned char)(v + 1);
    return v;
}

/* The places of the parameters are known after the last one, so their notes wait. */
static char pnotes[400];
static unsigned pnoted;

static void r_param(void)
{
    unsigned char n;

    variable(V_PARAM);
    ++curparams;
    RTEXT();
    n = (unsigned char)(strlen(text) + 1);
    if (pnoted + n <= sizeof(pnotes)) {
        strcpy(pnotes + pnoted, text);
        pnoted += n;
    }
}

static void r_body(void)
{
    unsigned char i;
    unsigned n = 0;

    for (i = 0; i < curparams && n < pnoted; ++i) {
        if (pnotes[n] != 0) {
            fprintf(outf, ";@%c %u %s %u\n", vreg[i] ? 'q' : 'p', i, pnotes + n, vreg[i] ? vreg[i] : 2 + curpbytes - vpos[i]);
        }
        n += strlen(pnotes + n) + 1;
    }
    pnoted = 0;
    g_flush();
    segest += 5;
    fprintf(outf, "F_%s:\n  LDA #FS_%s\n  JSR EN_%s\n", curfunc, curfunc, curfunc);
}

static void r_local(void)
{
    unsigned char v = variable(0);

    if (RTEXT()[0] != 0) {
        fprintf(outf, ";@%c %u %s %u\n", vreg[v] ? 'r' : vparam[v] ? 'b' : 'l', v, text, vreg[v] ? vreg[v] : vpos[v]);
    }
}

static void r_scope(void)
{
    nvars = rb();
    if (marks) {
        fprintf(outf, ";@e %u\n", nvars);
    }
}

static void r_finish(void)
{
    g_epilogue(curfunc, curlocals);
    infunc = 0;
}

static void r_pragma(void)
{
    want = rb();
    errline = rw();
    if (!overlay && (curfunc[0] != 0 || pointed)) {
        fail("#pragma after the first function"); /* it may call one that is paged */
    }
    overlay = 1;
}

/* ---- values and places ---- */

/* rlong reads a value of size bytes. */
static unsigned long rlong(unsigned char size)
{
    unsigned long v = 0;
    unsigned char i;

    for (i = 0; i < size; ++i) {
        v |= (unsigned long)rb() << (i << 3);
    }
    return v;
}

static void r_const(void)
{
    unsigned char t = rtype();

    if (islong(t)) {
        g_constl(rlong(4));
    } else if (csigned[t] && csize[t] == 1) {
        g_const((unsigned)(int)(signed char)rb());
    } else {
        g_const(csize[t] == 1 ? rb() : rw());
    }
}

static void r_string(void)
{
    g_str(rw());
}

static void r_gplace(void)
{
    g_gaddr(rb(), 0);
}

static void r_fplace(void)
{
    g_func(rb());
}

static void r_vplace(void)
{
    unsigned char v = rb();

    if (vtype[v] == IR_BLOCK) {
        g_addr(v);
    } else if (vreg[v]) {
        g_gaddr(NOG, vreg[v]);
    } else {
        lvar = v;
    }
}

static void r_dplace(void)
{
    unsigned label = rw();

    g_flush();
    segest += 8;
    fprintf(outf, "  LDA #<L_%u\n  STA MCAC\n  LDA #>L_%u\n  STA MCACH\n", label, label);
}

static void r_offset(void)
{
    g_addoff(rw());
}

static void r_address(void)
{
    if (lvar != NOVAR) {
        g_addr(lvar);
        lvar = NOVAR;
    }
}

/* load loads what is at the address at hand. */
static void load(unsigned char t)
{
    if (csize[t] == 1) {
        g_helper("MCLDB");
        if (csigned[t]) {
            g_helper("MCSEXT");
        }
    } else {
        g_helper(islong(t) ? "MCLDL" : "MCLDW");
    }
}

static void r_load(void)
{
    unsigned char t = rtype();
    unsigned char v = lvar;

    if (v != NOVAR) {
        lvar = NOVAR;
        g_load(v);
    } else {
        load(t);
    }
}

static void r_index(void)
{
    struct aside* a = newaside();

    a->kind = A_HELD;
    if (pnd.ix || pnd.post || !g_hold(&a->h)) {
        a->kind = A_PUSHED;
        g_push(IR_POINTER);
    }
}

static void r_elem(void)
{
    unsigned size;
    unsigned bound;

    rtype();
    size = rw();
    bound = rw();
    --top;
    if (top->kind != A_HELD) {
        g_scale(size);
        g_helper("MCADD");
    } else if (!g_direct(&top->h, size, bound)) {
        g_scale(size);
        g_index(&top->h);
    }
}

static void r_temp(void)
{
    g_temp(rb());
}

/* ---- operators ---- */

/* convert turns the value at hand of type from into type to. */
static void convert(unsigned char from, unsigned char to)
{
    if (csize[to] == 4) {
        if (csize[from] < 4) {
            g_helper(isuns(from) ? "MCWU" : "MCWS");
        }
    } else if (csize[to] == 1 && (csize[from] != 1 || csigned[to] != csigned[from])) {
        g_helper(csigned[to] ? "MCSEXT" : "MCLOW");
    }
}

/* truth makes a long 0 or 1 in MCAC, where tests look for it. */
#define tolow(t) if (islong(t)) { g_helper("MCLBOOL"); }

static const char* const opnames[] = {
    "MUL", "DIV", "MOD", "ADD", "SUB", "SHL", "SHR", "AND", "XOR", "OR", "LT", "LE", "GT", "GE", "EQ", "NE"
};
/* those that have a helper for unsigned numbers */
static const unsigned char opunsigned[] = {0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0};

/* promote is the type a char takes in arithmetic, and usual the type both sides of
 * an operator convert to. */
#define promote(t) (csize[t] < 2 ? TY_INT : (t) == IR_POINTER ? TY_UINT : (t))

static unsigned char usual(unsigned char a, unsigned char b)
{
    a = promote(a);
    b = promote(b);
    if (a == TY_ULONG || b == TY_ULONG) {
        return TY_ULONG;
    }
    if (a == TY_LONG || b == TY_LONG) {
        return TY_LONG;
    }
    return a == TY_UINT || b == TY_UINT ? TY_UINT : TY_INT;
}

/* pointer adds or subtracts between the pushed left side and the value at hand,
 * where a pointer goes in steps of size bytes. */
static void pointer(unsigned char op, unsigned char lt, unsigned char rt, unsigned size)
{
    if (lt == IR_POINTER && rt == IR_POINTER) {
        g_helper("MCSUB"); /* the distance is in bytes */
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
        return;
    }
    if (lt != IR_POINTER) {
        g_helper("MCXCH");
    }
    g_scale(size);
    g_helper(op == IR_ADD ? "MCADD" : "MCSUB");
}

/* binary combines the pushed left side with the value at hand, and returns the type
 * of the result. It converts both sides to the common type and picks the helper. */
static unsigned char binary(unsigned char op, unsigned char lt, unsigned char rt)
{
    static char name[8];
    unsigned char shift = (unsigned char)(op == IR_SHL || op == IR_SHR);
    unsigned char ct = shift ? promote(lt) : usual(lt, rt);
    unsigned char lng = islong(ct);

    if (lng) {
        if (!islong(lt)) {
            g_helper(isuns(lt) ? "MCLWU" : "MCLWS");
        }
        if (!shift && !islong(rt)) {
            g_helper(isuns(rt) ? "MCWU" : "MCWS");
        }
    }
    strcpy(name, lng ? "MCL" : "MC");
    if (isuns(ct) && opunsigned[op]) {
        strcat(name, "U");
    }
    strcat(name, opnames[op]);
    compares = op >= IR_LT;
    g_helper(name);
    compares = 0;
    return op >= IR_LT ? TY_INT : ct;
}

static void r_binary(void)
{
    unsigned char op = rb();
    unsigned char lt = rtype();

    binary(op, lt, rtype());
}

static void r_withptr(void)
{
    unsigned char op = rb();
    unsigned char lt = rtype();
    unsigned char rt = rtype();

    pointer(op, lt, rt, rw());
}

/* The sides of an operator with a constant on the left change places, which only
 * -, /, % and the shifts must undo when the program runs. */
static void r_kbinary(void)
{
    static const unsigned char turned[] = {IR_GT, IR_GE, IR_LT, IR_LE};
    unsigned char op = rb();
    unsigned char lt = rtype();
    unsigned char rt = rtype();
    unsigned char shift = (unsigned char)(op == IR_SHL || op == IR_SHR);

    if (shift && islong(rt)) {
        rt = TY_INT; /* the low word of a count is enough */
    }
    g_push(rt);
    g_const(rw());
    if (shift || op == IR_SUB || op == IR_DIV || op == IR_MOD) {
        if (islong(rt)) {
            convert(lt, TY_LONG);
            lt = TY_LONG;
            g_helper("MCLXCH");
        } else {
            g_helper("MCXCH");
        }
        binary(op, lt, rt);
        return;
    }
    if (op >= IR_LT && op <= IR_GE) {
        op = turned[op - IR_LT];
    }
    binary(op, rt, lt);
}

static void r_push(void)
{
    g_push(rtype());
}

static void r_convert(void)
{
    unsigned char from = rtype();

    convert(from, rtype());
}

static void r_negate(void)
{
    g_helper(islong(rtype()) ? "MCLNEG" : "MCNEG");
}

static void r_invert(void)
{
    g_helper(islong(rtype()) ? "MCLCOM" : "MCCOM");
}

static void r_not(void)
{
    tolow(rtype());
    g_helper("MCLNOT");
}

/* ---- changes ---- */

static void setaside(unsigned char t)
{
    struct aside* a = newaside();

    if (lvar != NOVAR) {
        a->kind = A_VAR;
        a->v = lvar;
        lvar = NOVAR;
        return;
    }
    a->kind = A_HELD;
    if (t == IR_BLOCK || csize[t] > 2 || !g_hold(&a->h)) {
        a->kind = A_PUSHED;
        g_push(TY_UINT);
    }
}

static void r_aside(void)
{
    setaside(rtype());
}

/* fetch loads the present value of the place set aside, and pushes it. */
static void fetch(unsigned char t)
{
    struct aside* a = top - 1;

    if (a->kind == A_VAR) {
        g_load(a->v);
    } else {
        if (a->kind == A_HELD) {
            pnd = a->h;
            pnd.post = 0;
        }
        load(t);
    }
    g_push(t);
}

static void r_fetch(void)
{
    fetch(rtype());
}

static void store(unsigned char t)
{
    --top;
    if (t == IR_BLOCK) {
        g_copy(bsize);
    } else if (top->kind == A_HELD) {
        g_storeat(&top->h, csize[t]);
    } else if (top->kind == A_VAR) {
        g_store(top->v);
    } else if (csize[t] == 1) {
        g_helper("MCSTB");
        if (csigned[t]) {
            g_helper("MCSEXT");
        }
    } else {
        g_helper(islong(t) ? "MCSTL" : "MCSTW");
    }
}

static void r_store(void)
{
    store(rtype());
}

/* count adds step to the variable whose address is at hand, in place, and
 * returns 1; or returns 0. The value is that of the variable, or with post what
 * it was. */
static unsigned char count(int step, unsigned char post, unsigned char t)
{
    unsigned char size = csize[t];

    if (pend != PEND_GLOB || !isplain(&pnd) || late || jlab || size > 2 || step > 2 || step < -2) {
        return 0;
    }
    g_unlazy();
    pend = size == 1 ? PEND_GB : PEND_GW;
    truth = 0;
    if (post) {
        pnd.post = (signed char)step;
        pnd.pw = size;
    } else {
        g_bump(&pnd, (signed char)step, size);
    }
    if (size == 1 && csigned[t]) {
        late = LATE_SEXT;
    }
    return 1;
}

/* change adds or subtracts a constant that is not negative, and converts back. */
static void change(unsigned char op, unsigned step, unsigned char t)
{
    g_const(step);
    if (t == IR_POINTER) {
        g_helper(op == IR_ADD ? "MCADD" : "MCSUB");
    } else {
        convert(binary(op, t, TY_INT), t);
    }
}

static void r_count(void)
{
    unsigned char t = rtype();
    int step = (int)rw();
    unsigned char post = rb();
    unsigned char op = IR_ADD;

    if (lvar == NOVAR && count(step, post, t)) {
        return;
    }
    if (step < 0) {
        step = -step;
        op = IR_SUB;
    }
    setaside(t);
    fetch(t);
    change(op, step, t);
    store(t);
    if (post) {
        g_push(t);
        change((unsigned char)(IR_ADD + IR_SUB - op), step, t);
    }
}

static void r_assign(void)
{
    unsigned char op = rb();
    unsigned char t = rtype();
    unsigned char rt = rtype();
    unsigned size = rw();
    unsigned char ct;
    struct aside* a = top - 1;
    int step;

    if (lazy == 2 && a->kind == A_HELD && pend == PEND_CONST && pendv == 1 && (op == IR_ADD || op == IR_SUB) && !a->h.post) {
        step = size ? (int)size : 1;
        pnd = a->h; /* the same as ++ or -- */
        lazy = 0;
        if (count(op == IR_ADD ? step : -step, 0, t)) {
            --top;
            return;
        }
        lazy = 2;
        g_new(PEND_CONST, 1);
    }
    if (size) {
        pointer(op, t, rt, size);
        ct = t == IR_POINTER ? rt == IR_POINTER ? TY_INT : t : rt;
    } else {
        ct = binary(op, t, rt);
    }
    convert(ct, t);
    store(t);
}

static void r_setvar(void)
{
    g_store(rb());
    g_drop();
}

/* ---- choice ---- */

static void r_andalso(void)
{
    tolow(rtype());
    g_skip("JEQ", rw());
}

static void r_orelse(void)
{
    tolow(rtype());
    g_skip("JNE", rw());
}

static void r_join(void)
{
    unsigned label;

    tolow(rtype());
    label = rw();
    g_join(label, rb());
}

static void r_else(void)
{
    g_jump(rw());
    g_label(rw());
}

/* The first arm has to become a long behind the second one. */
static void r_choice(void)
{
    unsigned char t = rtype();
    unsigned char u = rtype();
    unsigned char ct = rtype();
    unsigned end = rw();
    unsigned over;

    if (csize[ct] != 0) {
        convert(u, ct);
        if (islong(ct) && !islong(t)) {
            over = newlabel();
            g_jump(over);
            g_label(end);
            convert(t, ct);
            end = over;
        }
    }
    g_label(end);
}

/* ---- statements and calls ---- */

static void r_label(void)
{
    g_label(rw());
}

static void r_jump(void)
{
    g_jump(rw());
}

static void r_jtrue(void)
{
    tolow(rtype());
    g_jumptrue(rw());
}

#define MAXCASE 32
static unsigned cval[MAXCASE];
static unsigned clab[MAXCASE];

static void r_cases(void)
{
    unsigned none = rw();
    unsigned char n = rb();
    unsigned char i;

    if (n > MAXCASE) {
        fail(cutoff);
    }
    for (i = 0; i < n; ++i) {
        cval[i] = rw();
        clab[i] = rw();
    }
    g_cases(cval, clab, 0, n, none);
}

static void r_return(void)
{
    rtype();
    g_return(curfunc);
}

/* The bytes of the arguments of each call that is being written. */
#define MAXCALLS 24
static unsigned argbytes[MAXCALLS];
static unsigned char ncalls;

static void r_args(void)
{
    if (ncalls == MAXCALLS) {
        fail("nested too deeply");
    }
    argbytes[ncalls++] = 0;
}

static void r_arg(void)
{
    unsigned char t = rtype();

    g_push(t);
    argbytes[ncalls - 1] += pushsize(t, bsize);
    if (argbytes[ncalls - 1] > 250) {
        fail("too many arguments");
    }
}

static void r_call(void)
{
    --ncalls;
    g_call(rb(), argbytes[ncalls]);
}

static void r_callptr(void)
{
    --ncalls;
    g_callptr(argbytes[ncalls]);
}

/* ---- data ---- */

static unsigned dataskip; /* the label behind data that stands in a function */

static void datastart(void)
{
    if (infunc) {
        dataskip = newlabel();
        g_jump(dataskip);
    }
    g_datastart();
}

static void r_gdata(void)
{
    datastart();
    fprintf(outf, "GV_%s:\n", RTEXT());
}

static void r_ldata(void)
{
    datastart();
    fprintf(outf, "L_%u:\n", rw());
}

static void r_value(void)
{
    unsigned char n = csize[rtype()];

    for (; n > 0; --n) {
        g_byte(rb()); /* the low byte comes first here too */
    }
}

static void r_bytes(void)
{
    unsigned char n;

    for (n = rb(); n > 0; --n) {
        g_byte(rb());
    }
}

static void r_zeros(void)
{
    unsigned n;

    for (n = rw(); n > 0; --n) {
        g_byte(0);
    }
}

static void r_atglob(void)
{
    char* name = GNAME(rb());
    unsigned n = rw();

    g_endbytes();
    fprintf(outf, "  .byte <GV_%s+%u, >GV_%s+%u\n", name, n, name, n);
}

static void r_atstr(void)
{
    unsigned n = rw();

    g_endbytes();
    fprintf(outf, "  .byte <S_%u, >S_%u\n", n, n);
}

static void r_atfunc(void)
{
    unsigned char f = rb();
    const char* before = g_funcname(f);
    char* name = FNAME(f);

    g_endbytes();
    fprintf(outf, "  .byte <%s%s, >%s%s\n", before, name, before, name);
}

static void r_dataend(void)
{
    g_endbytes();
    g_dataend();
    if (infunc) {
        g_label(dataskip);
    }
}

/* ---- what follows the code ---- */

static void r_tail(void)
{
    unsigned char i;
    char* name;

    if (overlay) {
        fputs(".overlay\n", outf); /* the rest is resident */
    }
    fprintf(outf, ".include \"%s%s.asm\"\n", LIBDIR, nseg > FILESEG ? "ovfile" : "ovnone");
    if (overlay) {
        fputs("MCCALLMAIN:\n  JSR MCFAR\n  .byte <F_main, >F_main, FSEG_main\n  RTS\n", outf);
        /* a pointer to a function leads here (ADR 0162) */
        for (i = 0; i < nfuncs; ++i) {
            if (fflag[i] & F_POINTED) {
                name = FNAME(i);
                fprintf(outf, "P_%s:\n  JSR MCFAR\n  .byte <F_%s, >F_%s, FSEG_%s\n  RTS\n", name, name, name, name);
            }
        }
    } else {
        fprintf(outf, "MCCALLMAIN:\n  %s F_main\n", jump());
    }
    if (usedptr) {
        /* the pointer is below the A bytes of arguments */
        fputs("MCCALP:\n  TAY\n  LDA (MCSP),Y\n  STA MCCALJ+1\n  INY\n  LDA (MCSP),Y\n  STA MCCALJ+2\n  DEY\n  TYA\nMCCALJ:\n  JMP $0000\n", outf);
    }
    if (!streams) {
        fputs("MCFCLOSEALL:\n  RTS\n", outf); /* stdio.asm leaves its own out */
    }
}

/* What is used comes before what it uses, or it would be left out (ADR 0164). */
static void r_source(void)
{
    fprintf(outf, ".include \"%s\"\n", RTEXT());
}

static void r_library(void)
{
    fprintf(outf, ".include \"%s%s.asm\"\n", LIBDIR, RTEXT());
}

static void r_strings(void)
{
    fprintf(outf, ".include \"%scrt.asm\"\n", LIBDIR);
}

static void r_strtext(void)
{
    g_endbytes();
    fprintf(outf, "S_%u:\n", rw());
}

static void r_zeroed(void)
{
    unsigned bytes = rw();
    unsigned char i;

    g_endbytes();
    fputs("MCEND:\n", outf);
    if (nseg > FILESEG) {
        /* ovfile.asm's table: 26 rows of 5 bytes */
        fprintf(outf, "MCOVTAB = MCEND+%u\n", bytes);
        bytes += 130;
    }
    fprintf(outf, "MCFBUF = MCEND+%u\nMCFTAB = MCEND+%u\n", bytes, bytes + 1024);
    if (streams) {
        /* four 256-byte stream buffers, then four 16-byte records (ADR 0090) */
        bytes += 1088;
    }
    /* the heap: up to the overlay window or the shell (ADR 0166) */
    fprintf(outf, "MCHEAP = MCEND+%u\nMCHLIM = $%04X\n", bytes + 1, nseg ? 0x7800u : 0xBB00u);
    fprintf(outf, "MCBSS = $%04X\nMCOVSEGS = %u\n", bytes, (unsigned)nseg);
    if (overlay) {
        for (i = 0; i < nfuncs; ++i) {
            if (!(fflag[i] & F_DEFINED)) {
                fprintf(outf, "FSEG_%s = $FF\n", FNAME(i));
            }
        }
    }
}

static void r_gpos(void)
{
    char* name = GNAME(rb());

    fprintf(outf, "GV_%s = MCEND+%u\n", name, rw());
}

/* In the order of the numbers in ir.c. */
static void (*records[])(void) = {
    0, r_file, r_line, r_note, r_func, r_global, r_begin, r_param, r_body, r_local, r_scope, r_finish, r_pragma,
    r_const, r_string, r_gplace, r_fplace, r_vplace, r_dplace, r_offset, r_address, r_load, r_index, r_elem, r_temp,
    r_aside, r_store, r_fetch, r_assign, r_count, r_setvar, g_drop,
    r_push, r_convert, r_binary, r_withptr, r_kbinary, r_negate, r_invert, r_not,
    r_andalso, r_orelse, r_join, r_andalso, r_else, r_choice,
    r_label, r_jump, r_andalso, r_jtrue, r_cases, r_return,
    r_args, r_arg, r_call, r_callptr,
    r_gdata, r_ldata, r_value, r_bytes, r_zeros, r_atglob, r_atstr, r_atfunc, r_dataend,
    r_tail, r_source, r_library, r_strings, r_strtext, r_zeroed, r_gpos
};

/* header reads how the file begins. */
static void header(void)
{
    if (rb() != 'm' || rb() != 'c' || rb() != 'i' || rb() != 'r') {
        fail("not an intermediate form");
    }
    if (rb() != IR_VERSION || rb() != 2 || rb() != 2 || rb() != 1) {
        fail("an intermediate form of another version or for other sizes");
    }
}

static void program(void)
{
    unsigned char op;

    while ((op = rb()) != IR_END) {
        if (op > IR_LAST) {
            fail(cutoff);
        }
        (*records[op])();
    }
}
