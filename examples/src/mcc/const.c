/* const.c: constant expressions, and the token helpers the parser shares
 * (ADR 0089). A constant expression is evaluated over 32-bit integers while
 * it is read; it serves array lengths, enum values, case labels and the
 * initializers of globals. */

static unsigned char typename(void);
static long cexpr(void);

static void expect(int t)
{
    static char what[] = "' '";

    if (tok != t) {
        what[1] = (char)t;
        fail2("expected ", t == T_WHILE ? "'while'" : what);
    }
    next();
}

static void unsupported(void)
{
    if (tok == T_UNSUP) {
        fail2("unsupported: ", tokname);
    }
}

/* istype is true at a token that starts a type or a declaration. */
static unsigned char istype(void)
{
    if ((tok >= T_INT && tok <= T_VOID) || (tok >= T_UNSIGNED && tok <= T_QUAL)) {
        return 1;
    }
    return (unsigned char)(tok == T_ID && findtypedef(tokname) >= 0 && findvar(tokname) < 0);
}

/* levelof is the level of the binary operator t, or 0. Levels, tightest first:
 * 1 * / %, 2 + -, 3 << >>, 4 < <= > >=, 5 == !=, 6 &, 7 ^, 8 |. */
static unsigned char levelof(int t)
{
    switch (t) {
    case '*':
    case '/':
    case '%':
        return 1;
    case '+':
    case '-':
        return 2;
    case T_SHL:
    case T_SHR:
        return 3;
    case '<':
    case '>':
    case T_LE:
    case T_GE:
        return 4;
    case T_EQ:
    case T_NE:
        return 5;
    case '&':
        return 6;
    case '^':
        return 7;
    case '|':
        return 8;
    }
    return 0;
}

/* opof is the number of a binary operator in ir.c. */
static unsigned char opof(int t)
{
    switch (t) {
    case '*': return IR_MUL;
    case '/': return IR_DIV;
    case '%': return IR_MOD;
    case '+': return IR_ADD;
    case '-': return IR_SUB;
    case T_SHL: return IR_SHL;
    case T_SHR: return IR_SHR;
    case '&': return IR_AND;
    case '^': return IR_XOR;
    case '|': return IR_OR;
    case '<': return IR_LT;
    case T_LE: return IR_LE;
    case '>': return IR_GT;
    case T_GE: return IR_GE;
    case T_EQ: return IR_EQ;
    }
    return IR_NE;
}

/* ccast converts a constant to type t. */
static long ccast(unsigned char t, long v)
{
    if (tbytes[t] == 1) {
        return tflag[t] ? (long)(signed char)v : (long)(unsigned char)v;
    }
    if (tbytes[t] == 2) {
        return tflag[t] ? (long)(int)v : (long)(unsigned)v;
    }
    return v;
}

static long cunary(void);

static long cprimary(void)
{
    long v;
    unsigned char t;
    int e;
    int g;

    unsupported();
    if (tok == T_NUM) {
        v = (long)tokl;
        next();
        return v;
    }
    if (tok == '(') {
        next();
        if (istype()) {
            t = typename();
            expect(')');
            return ccast(t, cunary());
        }
        v = cexpr();
        expect(')');
        return v;
    }
    if (tok == T_SIZEOF) {
        next();
        expect('(');
        if (istype()) {
            t = typename();
        } else if (tok == T_ID && (e = findvar(tokname)) >= 0) {
            t = vtype[e];
            next();
        } else if (tok == T_ID && (g = findglobal(tokname)) >= 0) {
            t = GTYPE(g);
            next();
        } else {
            fail(notconst);
        }
        expect(')');
        return (long)tbytes[t];
    }
    if (tok == T_ID && (e = findenum(tokname)) >= 0) {
        next();
        return EVALUE(e);
    }
    fail(notconst);
    return 0;
}

/* caddr is the address in &*(type*)n, after the &: a fixed place in memory,
 * such as a hardware register. The * may be in parentheses. */
static long caddr(void)
{
    long v;

    if (tok == '(') {
        next();
        v = caddr();
        expect(')');
        return v;
    }
    if (tok != '*') {
        fail(notconst);
    }
    next();
    return cunary();
}

static long cunary(void)
{
    long v;
    int op = tok;

    if (op == '-' || op == '+' || op == '~' || op == '!') {
        next();
        v = cunary();
        return op == '-' ? -v : op == '~' ? ~v : op == '!' ? (long)(v == 0) : v;
    }
    if (op == '&') {
        next();
        return caddr();
    }
    return cprimary();
}

static long cop(int t, long a, long b)
{
    if ((t == '/' || t == '%') && b == 0) {
        fail("division by zero in a constant");
    }
    switch (t) {
    case '*': return a * b;
    case '/': return a / b;
    case '%': return a % b;
    case '+': return a + b;
    case '-': return a - b;
    case T_SHL: return b >= 32 || b < 0 ? 0 : a << (unsigned char)b;
    case T_SHR: return b >= 32 || b < 0 ? (a < 0 ? -1 : 0) : a >> (unsigned char)b;
    case '<': return a < b;
    case T_LE: return a <= b;
    case '>': return a > b;
    case T_GE: return a >= b;
    case T_EQ: return a == b;
    case T_NE: return a != b;
    case '&': return a & b;
    case '^': return a ^ b;
    }
    return a | b;
}

static long cbin(unsigned char lv)
{
    long a;
    int t;

    if (lv == 0) {
        return cunary();
    }
    a = cbin((unsigned char)(lv - 1));
    while (levelof(tok) == lv) {
        t = tok;
        next();
        a = cop(t, a, cbin((unsigned char)(lv - 1)));
    }
    return a;
}

static long cland(void)
{
    long a = cbin(8);
    long b;

    while (tok == T_ANDAND) {
        next();
        b = cbin(8);
        a = (long)(a != 0 && b != 0);
    }
    return a;
}

static long clor(void)
{
    long a = cland();
    long b;

    while (tok == T_OROR) {
        next();
        b = cland();
        a = (long)(a != 0 || b != 0);
    }
    return a;
}

static long cexpr(void)
{
    long a = clor();
    long b;
    long c;

    if (tok == '?') {
        next();
        b = cexpr();
        expect(':');
        c = cexpr();
        return a ? b : c;
    }
    return a;
}
