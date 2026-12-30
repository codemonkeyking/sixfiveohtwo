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

/* opname is the crt.asm name (without MC, L or U) of the binary operator t at
 * level lv, else 0. Levels, tightest first: 1 * / %, 2 + -, 3 << >>,
 * 4 < <= > >=, 5 == !=, 6 &, 7 ^, 8 |. */
static const char* opname(unsigned char lv, int t)
{
    switch (lv) {
    case 1:
        return t == '*' ? "MUL" : t == '/' ? "DIV" : t == '%' ? "MOD" : 0;
    case 2:
        return t == '+' ? "ADD" : t == '-' ? "SUB" : 0;
    case 3:
        return t == T_SHL ? "SHL" : t == T_SHR ? "SHR" : 0;
    case 4:
        return t == '<' ? "LT" : t == T_LE ? "LE" : t == '>' ? "GT" : t == T_GE ? "GE" : 0;
    case 5:
        return t == T_EQ ? "EQ" : t == T_NE ? "NE" : 0;
    case 6:
        return t == '&' ? "AND" : 0;
    case 7:
        return t == '^' ? "XOR" : 0;
    case 8:
        return t == '|' ? "OR" : 0;
    }
    return 0;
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
    while (opname(lv, tok) != 0) {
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
