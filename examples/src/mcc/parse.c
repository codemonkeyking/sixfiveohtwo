/* parse.c: recursive descent over the mini-C subset, emitting as it goes
 * (ADR 0086, 0087, 0088). Declarations: functions, and locals in any block.
 * Statements: expression, declaration, if/else, while, do, for, switch,
 * break, continue, return, block, empty. Expressions, loosest first: comma,
 * assignment (= and the compound forms), ?:, ||, &&, | ^ &, == !=,
 * < <= > >=, << >>, + -, * / %, unary - + ! ~ * & ++ -- sizeof, postfix
 * [] ++ --, calls, names, and literals.
 *
 * A name, *e or e[i] leaves an lvalue pending (lvk): a variable, or an
 * address in MCAC. rvalue() loads it; assignment and ++/-- store through it. */

static unsigned char etype; /* the type of the expression just parsed */
static unsigned char lvk;   /* pending lvalue: 0 none, 1 variable lvv, 2 address in MCAC */
static unsigned char lvv;
static unsigned char btype; /* the base type read by basetype */

#define MAXLOOP 8
static unsigned lbrk[MAXLOOP];
static unsigned lcont[MAXLOOP];
static unsigned char lloop[MAXLOOP]; /* 1 for a loop, 0 for a switch */
static unsigned char nloop;

#define MAXCASE 32
#define MAXSW   4
static unsigned cval[MAXCASE];
static unsigned clab[MAXCASE];
static unsigned char ncase;
static unsigned char swbase[MAXSW];
static unsigned swdef[MAXSW];
static unsigned char swhasdef[MAXSW];
static unsigned char nsw;

static void expr(void);
static void expr1(void);
static void commaexpr(void);
static void unary(void);
static void statement(void);

static void expect(int t, const char* what)
{
    if (tok != t) {
        fail2("expected ", what);
    }
    next();
}

static void unsupported(void)
{
    if (tok == T_UNSUP) {
        fail2("unsupported: ", tokname);
    }
}

/* basetype consumes int, char or void into btype; 0 if there is none. */
static unsigned char basetype(void)
{
    if (tok == T_INT) {
        btype = TY_INT;
    } else if (tok == T_CHAR) {
        btype = TY_CHAR;
    } else if (tok == T_VOID) {
        btype = TY_VOID;
    } else {
        return 0;
    }
    next();
    return 1;
}

static unsigned char stars(unsigned char t)
{
    while (tok == '*') {
        t = (unsigned char)(t + 4);
        next();
    }
    return t;
}

static void rvalue(void)
{
    if (lvk == 1) {
        g_load(lvv);
    } else if (lvk == 2) {
        g_helper(etype == TY_CHAR ? "MCLDB" : "MCLDW");
    }
    lvk = 0;
}

/* pointee is the size of what a pointer type points to. */
static unsigned char pointee(unsigned char t)
{
    if (t < 4 || t == 4 + TY_VOID) {
        fail("not a pointer");
    }
    return (unsigned char)(t == 4 + TY_CHAR ? 1 : 2);
}

static void g_scale(unsigned char size)
{
    if (size == 2) {
        g_helper("MCDBL");
    }
}

static void call(const char* name)
{
    int f = findfunc(name);
    unsigned char n = 0;

    if (f < 0) {
        fail2("call to undeclared function ", name);
    }
    next();
    if (tok != ')') {
        for (;;) {
            expr1();
            g_push();
            if (++n > 100) {
                fail("too many arguments");
            }
            if (tok != ',') {
                break;
            }
            next();
        }
    }
    expect(')', "')'");
    if (funcs[f].variadic ? n < funcs[f].nparams : n != funcs[f].nparams) {
        fail2("wrong number of arguments to ", name);
    }
    g_call(name, n);
    etype = funcs[f].rtype;
    lvk = 0;
}

static void primary(void)
{
    char name[MAXNAME];
    int v;

    unsupported();
    lvk = 0;
    if (tok == T_NUM) {
        g_const(tokval);
        etype = TY_INT;
        next();
    } else if (tok == T_STR) {
        g_str(tokval);
        etype = 4 + TY_CHAR;
        next();
    } else if (tok == '(') {
        next();
        commaexpr();
        expect(')', "')'");
    } else if (tok == T_ID) {
        strcpy(name, tokname);
        next();
        if (tok == '(') {
            call(name);
            return;
        }
        v = findvar(name);
        if (v < 0) {
            fail2("undeclared: ", name);
        }
        lvk = 1;
        lvv = (unsigned char)v;
        etype = vtype[v];
    } else {
        fail("expected an expression");
    }
}

static void store(unsigned char k, unsigned char v, unsigned char t)
{
    if (k == 1) {
        g_store(v, t == TY_CHAR);
    } else {
        g_helper(t == TY_CHAR ? "MCSTB" : "MCSTW");
    }
}

/* incdec applies ++ or -- to the pending lvalue and leaves the new value in
 * MCAC; a postfix form then turns it back into the old value. */
static void incdec(int op, unsigned char post)
{
    unsigned char k = lvk;
    unsigned char v = lvv;
    unsigned char t = etype;
    unsigned char d = 1;

    if (k == 0) {
        fail("invalid assignment");
    }
    if (t >= 4) {
        d = pointee(t);
    }
    if (k == 2) {
        g_push();
    }
    rvalue();
    g_push();
    g_const(d);
    g_helper(op == T_INC ? "MCADD" : "MCSUB");
    store(k, v, t);
    if (post) {
        g_push();
        g_const(d);
        g_helper(op == T_INC ? "MCSUB" : "MCADD");
        if (t == TY_CHAR) {
            g_helper("MCLOW");
        }
    }
    etype = t;
    lvk = 0;
}

static void sizeofexpr(void)
{
    unsigned char saved = dry;
    unsigned char t;

    next();
    dry = 1;
    if (tok == '(') {
        next();
        if (basetype()) {
            t = stars(btype);
            expect(')', "')'");
        } else {
            commaexpr();
            expect(')', "')'");
            t = etype;
        }
    } else {
        unary();
        t = etype;
    }
    dry = saved;
    lvk = 0;
    g_const(t == TY_CHAR ? 1 : 2);
    etype = TY_INT;
}

/* postfix handles e[i], e++ and e--. */
static void postfix(void)
{
    unsigned char t;
    int op;

    for (;;) {
        if (tok == '[') {
            rvalue();
            t = etype;
            pointee(t);
            g_push();
            next();
            expr();
            expect(']', "']'");
            g_scale(pointee(t));
            g_helper("MCADD");
            etype = (unsigned char)(t - 4);
            lvk = 2;
        } else if (tok == T_INC || tok == T_DEC) {
            op = tok;
            next();
            incdec(op, 1);
        } else {
            return;
        }
    }
}

static void unary(void)
{
    int op = tok;

    if (op == '-' || op == '!' || op == '~' || op == '+') {
        next();
        unary();
        rvalue();
        if (op == '-') {
            g_neg();
        } else if (op == '!') {
            g_helper("MCLNOT");
        } else if (op == '~') {
            g_helper("MCCOM");
        }
        etype = TY_INT;
    } else if (op == '*') {
        next();
        unary();
        rvalue();
        pointee(etype);
        etype = (unsigned char)(etype - 4);
        lvk = 2;
    } else if (op == '&') {
        next();
        unary();
        if (lvk == 0) {
            fail("not an lvalue");
        }
        if (lvk == 1) {
            g_addr(lvv);
        }
        lvk = 0;
        etype = (unsigned char)(etype + 4);
    } else if (op == T_INC || op == T_DEC) {
        next();
        unary();
        incdec(op, 0);
    } else if (op == T_SIZEOF) {
        sizeofexpr();
    } else {
        primary();
        postfix();
    }
}

/* helper names the crt.asm routine for token t at binary level lv, else 0.
 * Levels, tightest first: 1 * / %, 2 + -, 3 << >>, 4 < <= > >=, 5 == !=,
 * 6 &, 7 ^, 8 |. */
static const char* helper(unsigned char lv, int t)
{
    switch (lv) {
    case 1:
        return t == '*' ? "MCMUL" : t == '/' ? "MCDIV" : t == '%' ? "MCMOD" : 0;
    case 2:
        return t == '+' ? "MCADD" : t == '-' ? "MCSUB" : 0;
    case 3:
        return t == T_SHL ? "MCSHL" : t == T_SHR ? "MCSHR" : 0;
    case 4:
        return t == '<' ? "MCLT" : t == T_LE ? "MCLE" : t == '>' ? "MCGT" : t == T_GE ? "MCGE" : 0;
    case 5:
        return t == T_EQ ? "MCEQ" : t == T_NE ? "MCNE" : 0;
    case 6:
        return t == '&' ? "MCAND" : 0;
    case 7:
        return t == '^' ? "MCXOR" : 0;
    case 8:
        return t == '|' ? "MCOR" : 0;
    }
    return 0;
}

/* arith combines the pushed left operand and MCAC with helper h, scaling for
 * pointers: p + n, n + p, p - n, p - q, and unsigned pointer compares. */
static void arith(unsigned char lv, int t, const char* h, unsigned char lt, unsigned char rt)
{
    unsigned char lp = (unsigned char)(lt >= 4);
    unsigned char rp = (unsigned char)(rt >= 4);

    etype = TY_INT;
    if (lv == 2 && (lp || rp)) {
        if (t == '+') {
            if (lp && rp) {
                fail("cannot add two pointers");
            }
            if (lp) {
                g_scale(pointee(lt));
                g_helper("MCADD");
                etype = lt;
            } else {
                g_helper(pointee(rt) == 2 ? "MCADDS" : "MCADD");
                etype = rt;
            }
            return;
        }
        if (lp && rp) {
            g_helper("MCSUB");
            if (pointee(lt) == 2) {
                g_helper("MCHALF");
            }
            return;
        }
        if (!lp) {
            fail("cannot subtract a pointer from an integer");
        }
        g_scale(pointee(lt));
        g_helper("MCSUB");
        etype = lt;
        return;
    }
    if (lv == 4 && (lp || rp)) {
        h = t == '<' ? "MCULT" : t == T_LE ? "MCULE" : t == '>' ? "MCUGT" : "MCUGE";
    }
    g_helper(h);
}

static void level(unsigned char lv)
{
    const char* h;
    unsigned char lt;
    int t;

    if (lv == 0) {
        unary();
        return;
    }
    level((unsigned char)(lv - 1));
    while ((h = helper(lv, tok)) != 0) {
        t = tok;
        rvalue();
        lt = etype;
        next();
        g_push();
        level((unsigned char)(lv - 1));
        rvalue();
        arith(lv, t, h, lt, etype);
    }
}

/* && and || skip the right side: a false (true) left jumps to the end, where
 * the value is made 0 or 1. */
static void land(void)
{
    unsigned f;

    level(8);
    if (tok != T_ANDAND) {
        return;
    }
    rvalue();
    f = newlabel();
    while (tok == T_ANDAND) {
        g_jumpfalse(f);
        next();
        level(8);
        rvalue();
    }
    g_label(f);
    g_helper("MCBOOL");
    etype = TY_INT;
}

static void lor(void)
{
    unsigned t;

    land();
    if (tok != T_OROR) {
        return;
    }
    rvalue();
    t = newlabel();
    while (tok == T_OROR) {
        g_jumptrue(t);
        next();
        land();
        rvalue();
    }
    g_label(t);
    g_helper("MCBOOL");
    etype = TY_INT;
}

static void cond(void)
{
    unsigned f;
    unsigned e;

    lor();
    if (tok != '?') {
        return;
    }
    rvalue();
    f = newlabel();
    e = newlabel();
    g_jumpfalse(f);
    next();
    expr();
    expect(':', "':'");
    g_jump(e);
    g_label(f);
    cond();
    rvalue();
    g_label(e);
}

static const char* const cophelp[] = {
    "MCADD", "MCSUB", "MCMUL", "MCDIV", "MCMOD", "MCAND", "MCOR", "MCXOR", "MCSHL", "MCSHR", 0
};

/* assign handles = and the compound forms, right to left. For a memory
 * target the address waits on the soft stack under the value. */
static void assign(void)
{
    unsigned char k;
    unsigned char v;
    unsigned char t;
    int op;

    cond();
    if (tok != '=' && (tok < T_PLUSEQ || tok > T_SHREQ)) {
        return;
    }
    if (lvk == 0) {
        fail("invalid assignment");
    }
    op = tok;
    k = lvk;
    v = lvv;
    t = etype;
    next();
    if (k == 2) {
        g_push();
    }
    if (op == '=') {
        assign();
        rvalue();
    } else {
        rvalue();
        g_push();
        assign();
        rvalue();
        if (t >= 4 && (op == T_PLUSEQ || op == T_PLUSEQ + 1)) {
            g_scale(pointee(t));
        }
        g_helper(cophelp[op - T_PLUSEQ]);
    }
    store(k, v, t);
    etype = t;
    lvk = 0;
}

static void commaexpr(void)
{
    assign();
    while (tok == ',') {
        rvalue();
        next();
        assign();
    }
}

static void expr1(void)
{
    assign();
    rvalue();
}

static void expr(void)
{
    commaexpr();
    rvalue();
}

static void pushloop(unsigned brk, unsigned cont, unsigned char isloop)
{
    if (nloop == MAXLOOP) {
        fail("loops nested too deeply");
    }
    lbrk[nloop] = brk;
    lcont[nloop] = cont;
    lloop[nloop] = isloop;
    ++nloop;
}

/* declaration reads `type name [= e] {, name [= e]} ;` at a type keyword. */
static void declaration(void)
{
    unsigned char base;
    unsigned char t;
    unsigned char v;

    basetype();
    base = btype;
    for (;;) {
        t = stars(base);
        if (t == TY_VOID) {
            fail("a variable cannot be void");
        }
        if (tok != T_ID) {
            fail("expected a name");
        }
        v = addvar(tokname, 0, t);
        next();
        if (tok == '=') {
            next();
            expr1();
            g_store(v, t == TY_CHAR);
        }
        if (tok != ',') {
            break;
        }
        next();
    }
    expect(';', "';'");
}

/* block reads statements to the closing brace; its names end with it. */
static void block(void)
{
    unsigned char saved = nvars;
    unsigned char sscope = scopestart;

    scopestart = nvars;
    while (tok != '}') {
        if (tok == T_EOF) {
            fail("expected '}'");
        }
        statement();
    }
    next();
    nvars = saved;
    scopestart = sscope;
}

static void statement(void)
{
    unsigned a;
    unsigned b;
    unsigned c;
    unsigned char i;
    unsigned char v;

    unsupported();
    if (tok == T_INT || tok == T_CHAR || tok == T_VOID) {
        declaration();
    } else if (tok == '{') {
        next();
        block();
    } else if (tok == T_RETURN) {
        next();
        if (tok != ';') {
            expr();
        }
        g_return(curfunc);
        expect(';', "';'");
    } else if (tok == T_IF) {
        next();
        expect('(', "'('");
        expr();
        expect(')', "')'");
        a = newlabel();
        g_jumpfalse(a);
        statement();
        if (tok == T_ELSE) {
            b = newlabel();
            g_jump(b);
            g_label(a);
            next();
            statement();
            g_label(b);
        } else {
            g_label(a);
        }
    } else if (tok == T_WHILE) {
        next();
        expect('(', "'('");
        a = newlabel();
        b = newlabel();
        g_label(a);
        expr();
        expect(')', "')'");
        g_jumpfalse(b);
        pushloop(b, a, 1);
        statement();
        --nloop;
        g_jump(a);
        g_label(b);
    } else if (tok == T_DO) {
        next();
        a = newlabel();
        b = newlabel();
        c = newlabel();
        g_label(a);
        pushloop(c, b, 1);
        statement();
        --nloop;
        expect(T_WHILE, "'while'");
        expect('(', "'('");
        g_label(b);
        expr();
        expect(')', "')'");
        expect(';', "';'");
        g_jumptrue(a);
        g_label(c);
    } else if (tok == T_FOR) {
        unsigned char saved = nvars;
        unsigned char sscope = scopestart;
        unsigned d;

        next();
        expect('(', "'('");
        scopestart = nvars;
        if (tok == T_INT || tok == T_CHAR || tok == T_VOID) {
            declaration();
        } else if (tok == ';') {
            next();
        } else {
            expr();
            expect(';', "';'");
        }
        a = newlabel(); /* test */
        b = newlabel(); /* step */
        c = newlabel(); /* body */
        d = newlabel(); /* end */
        g_label(a);
        if (tok != ';') {
            expr();
            g_jumpfalse(d);
        }
        expect(';', "';'");
        g_jump(c);
        g_label(b);
        if (tok != ')') {
            expr();
        }
        expect(')', "')'");
        g_jump(a);
        g_label(c);
        pushloop(d, b, 1);
        statement();
        --nloop;
        g_jump(b);
        g_label(d);
        nvars = saved;
        scopestart = sscope;
    } else if (tok == T_BREAK) {
        next();
        if (nloop == 0) {
            fail("break outside a loop or switch");
        }
        g_jump(lbrk[nloop - 1]);
        expect(';', "';'");
    } else if (tok == T_CONTINUE) {
        next();
        for (i = nloop; i > 0 && !lloop[i - 1]; --i) {
        }
        if (i == 0) {
            fail("continue outside a loop");
        }
        g_jump(lcont[i - 1]);
        expect(';', "';'");
    } else if (tok == T_SWITCH) {
        unsigned char first = ncase;

        next();
        expect('(', "'('");
        expr();
        expect(')', "')'");
        if (nsw == MAXSW) {
            fail("switches nested too deeply");
        }
        v = addvar("", 0, TY_INT);
        g_store(v, 0);
        a = newlabel();
        b = newlabel();
        g_jump(a);
        swbase[nsw] = ncase;
        swhasdef[nsw] = 0;
        ++nsw;
        pushloop(b, 0, 0);
        statement();
        --nloop;
        --nsw;
        g_jump(b);
        g_label(a);
        g_load(v);
        for (i = first; i < ncase; ++i) {
            g_casejump(cval[i], clab[i]);
        }
        g_jump(swhasdef[nsw] ? swdef[nsw] : b);
        g_label(b);
        ncase = first;
    } else if (tok == T_CASE) {
        unsigned char neg = 0;

        if (nsw == 0) {
            fail("case outside a switch");
        }
        next();
        if (tok == '-') {
            neg = 1;
            next();
        }
        if (tok != T_NUM) {
            fail("expected a constant");
        }
        a = neg ? (unsigned)(0 - tokval) : tokval;
        next();
        for (i = swbase[nsw - 1]; i < ncase; ++i) {
            if (cval[i] == a) {
                fail("duplicate case");
            }
        }
        if (ncase == MAXCASE) {
            fail("too many cases");
        }
        cval[ncase] = a;
        clab[ncase] = newlabel();
        g_label(clab[ncase]);
        ++ncase;
        expect(':', "':'");
    } else if (tok == T_DEFAULT) {
        if (nsw == 0) {
            fail("default outside a switch");
        }
        if (swhasdef[nsw - 1]) {
            fail("duplicate default");
        }
        next();
        swdef[nsw - 1] = newlabel();
        swhasdef[nsw - 1] = 1;
        g_label(swdef[nsw - 1]);
        expect(':', "':'");
    } else if (tok == ';') {
        next();
    } else {
        expr();
        expect(';', "';'");
    }
}

/* params reads the parameter list after '(' and leaves tok on ')'. */
static void params(unsigned char* variadic)
{
    char name[MAXNAME];
    unsigned char t;

    *variadic = 0;
    if (tok == ')') {
        return;
    }
    for (;;) {
        if (tok == T_ELL) {
            *variadic = 1;
            next();
            return;
        }
        unsupported();
        if (!basetype()) {
            fail("expected a parameter type");
        }
        t = stars(btype);
        if (t == TY_VOID && curparams == 0 && tok == ')') {
            return; /* (void) */
        }
        if (t == TY_VOID) {
            fail("a parameter cannot be void");
        }
        name[0] = 0;
        if (tok == T_ID) {
            strcpy(name, tokname);
            next();
        }
        addvar(name, 1, t);
        if (tok != ',') {
            return;
        }
        next();
    }
}

static void function(void)
{
    char name[MAXNAME];
    unsigned char variadic;
    unsigned char rtype;

    unsupported();
    if (!basetype()) {
        fail("expected a declaration");
    }
    rtype = stars(btype);
    if (tok != T_ID) {
        fail("expected a name");
    }
    strcpy(name, tokname);
    next();
    if (tok != '(') {
        fail("unsupported: global variable");
    }
    next();
    resetvars();
    params(&variadic);
    expect(')', "')'");
    if (tok == ';') {
        declfunc(name, curparams, variadic, 0, rtype);
        next();
        return;
    }
    if (tok != '{') {
        fail("expected ';' or '{'");
    }
    if (variadic) {
        fail("unsupported: variadic definition");
    }
    declfunc(name, curparams, variadic, 1, rtype);
    next();
    strcpy(curfunc, name);
    g_prologue(name);
    while (tok != '}') {
        if (tok == T_EOF) {
            fail("expected '}'");
        }
        statement();
    }
    next();
    g_epilogue(name, (unsigned char)(2 * curlocals));
}

static void program(void)
{
    next();
    while (tok != T_EOF) {
        function();
    }
}
