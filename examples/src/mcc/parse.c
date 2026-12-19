/* parse.c: recursive descent over the mini-C subset, emitting as it goes
 * (ADR 0086). Declarations: functions only. Statements: expression,
 * return, block, empty. Expressions: assignment, + and -, unary -, calls,
 * names, and literals. */

static unsigned char exprstart;
static unsigned char lastch;   /* the type just parsed is a plain char */
static unsigned char lastvoid; /* ... a plain void */
static char curfunc[MAXNAME];

static void expr(void);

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
    if (tok == '-') {
        exprstart = 0;
        next();
        unary();
        g_neg();
    } else {
        primary();
    }
}

static void additive(void)
{
    int op;

    unary();
    while (tok == '+' || tok == '-') {
        op = tok;
        next();
        g_push();
        unary();
        if (op == '+') {
            g_add();
        } else {
            g_sub();
        }
    }
}

static void expr(void)
{
    exprstart = 1;
    additive();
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
