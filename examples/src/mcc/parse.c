/* parse.c: recursive descent over the mini-C subset, emitting as it goes
 * (ADR 0086, ADR 0087). Declarations: functions only. Statements: expression,
 * if/else, return, block, empty. Expressions, loosest first: assignment,
 * ?:, ||, &&, | ^ &, == !=, < <= > >=, << >>, + -, * / %, unary - + ! ~,
 * calls, names, and literals. */

static unsigned char exprstart;
static unsigned char lastch;   /* the type just parsed is a plain char */
static unsigned char lastvoid; /* ... a plain void */
static char curfunc[MAXNAME];

static void expr(void);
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

/* parse_type consumes int, char or void and any '*'s; 0 if there is none. */
static unsigned char parse_type(void)
{
    if (tok != T_INT && tok != T_CHAR && tok != T_VOID) {
        return 0;
    }
    lastch = (unsigned char)(tok == T_CHAR);
    lastvoid = (unsigned char)(tok == T_VOID);
    next();
    while (tok == '*') {
        lastch = 0;
        lastvoid = 0;
        next();
    }
    return 1;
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
            expr();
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
}

static void primary(void)
{
    unsigned char canassign = exprstart;
    char name[MAXNAME];
    int v;

    exprstart = 0;
    unsupported();
    if (tok == T_NUM) {
        g_const(tokval);
        next();
    } else if (tok == T_STR) {
        g_str(tokval);
        next();
    } else if (tok == '(') {
        next();
        expr();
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
        if (tok == '=') {
            if (!canassign) {
                fail("invalid assignment");
            }
            next();
            expr();
            g_store(varoff((unsigned char)v), vchar[v]);
        } else {
            g_load(varoff((unsigned char)v));
        }
    } else {
        fail("expected an expression");
    }
}

static void unary(void)
{
    if (tok == '-' || tok == '!' || tok == '~' || tok == '+') {
        int op = tok;
        exprstart = 0;
        next();
        unary();
        if (op == '-') {
            g_neg();
        } else if (op == '!') {
            g_helper("MCLNOT");
        } else if (op == '~') {
            g_helper("MCCOM");
        }
    } else {
        primary();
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

static void level(unsigned char lv)
{
    const char* h;

    if (lv == 0) {
        unary();
        return;
    }
    level((unsigned char)(lv - 1));
    while ((h = helper(lv, tok)) != 0) {
        next();
        g_push();
        level((unsigned char)(lv - 1));
        g_helper(h);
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
    f = newlabel();
    while (tok == T_ANDAND) {
        g_jumpfalse(f);
        next();
        level(8);
    }
    g_label(f);
    g_helper("MCBOOL");
}

static void lor(void)
{
    unsigned t;

    land();
    if (tok != T_OROR) {
        return;
    }
    t = newlabel();
    while (tok == T_OROR) {
        g_jumptrue(t);
        next();
        land();
    }
    g_label(t);
    g_helper("MCBOOL");
}

static void cond(void)
{
    unsigned f;
    unsigned e;

    lor();
    if (tok != '?') {
        return;
    }
    f = newlabel();
    e = newlabel();
    g_jumpfalse(f);
    next();
    expr();
    expect(':', "':'");
    g_jump(e);
    g_label(f);
    cond();
    g_label(e);
}

static void expr(void)
{
    exprstart = 1;
    cond();
}

static void statement(void)
{
    unsupported();
    if (tok == T_INT || tok == T_CHAR || tok == T_VOID) {
        fail("declarations must come first in a function");
    }
    if (tok == '{') {
        next();
        while (tok != '}') {
            if (tok == T_EOF) {
                fail("expected '}'");
            }
            statement();
        }
        next();
    } else if (tok == T_RETURN) {
        next();
        if (tok != ';') {
            expr();
        }
        g_return(curfunc);
        expect(';', "';'");
    } else if (tok == T_IF) {
        unsigned f;
        unsigned e;

        next();
        expect('(', "'('");
        expr();
        expect(')', "')'");
        f = newlabel();
        g_jumpfalse(f);
        statement();
        if (tok == T_ELSE) {
            e = newlabel();
            g_jump(e);
            g_label(f);
            next();
            statement();
            g_label(e);
        } else {
            g_label(f);
        }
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
        if (!parse_type()) {
            fail("expected a parameter type");
        }
        if (lastvoid && curparams == 0 && tok == ')') {
            return; /* (void) */
        }
        if (lastvoid) {
            fail("a parameter cannot be void");
        }
        name[0] = 0;
        if (tok == T_ID) {
            strcpy(name, tokname);
            next();
        }
        addvar(name, 1, lastch);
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
    unsigned char locals;

    unsupported();
    if (!parse_type()) {
        fail("expected a declaration");
    }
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
        declfunc(name, curparams, variadic, 0);
        next();
        return;
    }
    if (tok != '{') {
        fail("expected ';' or '{'");
    }
    if (variadic) {
        fail("unsupported: variadic definition");
    }
    declfunc(name, curparams, variadic, 1);
    next();
    unsupported();
    while (parse_type()) {
        if (lastvoid) {
            fail("a variable cannot be void");
        }
        if (tok != T_ID) {
            fail("expected a name");
        }
        addvar(tokname, 0, lastch);
        next();
        expect(';', "';'");
        unsupported();
    }
    if (2 * (unsigned)curlocals + 2 + 2 * (unsigned)curparams > 250) {
        fail("too many variables for one function");
    }
    locals = (unsigned char)(2 * curlocals);
    strcpy(curfunc, name);
    g_prologue(name, locals);
    while (tok != '}') {
        if (tok == T_EOF) {
            fail("expected '}'");
        }
        statement();
    }
    next();
    g_epilogue(name, locals);
}

static void program(void)
{
    next();
    while (tok != T_EOF) {
        function();
    }
}
