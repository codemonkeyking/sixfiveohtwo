/* parse.c: recursive descent over the mini-C subset, emitting as it goes
 * (ADR 0086-0089). File scope: functions, variables, typedefs, structs and
 * enums. Statements: expression, declaration, if/else, while, do, for,
 * switch, break, continue, goto, return, block, empty. Expressions, loosest
 * first: comma, assignment (= and the compound forms), ?:, ||, &&, | ^ &,
 * == !=, < <= > >=, << >>, + -, * / %, unary - + ! ~ * & ++ -- sizeof and
 * casts, postfix [] . -> ++ --, calls, names, and literals.
 *
 * A name, *e, e[i], e.m or e->m leaves an lvalue pending (lvk): a scalar
 * variable, or an address in MCAC. rvalue() loads it; assignment and ++/--
 * store through it. An array or struct is always pending as an address. */

static unsigned char etype;    /* the type of the expression just parsed */
static unsigned char lvk;      /* pending lvalue: 0 none, 1 variable lvv, 2 address in MCAC */
static unsigned char lvv;
static unsigned char sclass;   /* the storage class a declaration gave: 0, 1 static, 2 extern, 3 typedef */
static unsigned char dunsized; /* the declarator had an empty first [] */
static unsigned char currtype; /* the return type of the function being compiled */
static unsigned char havepend; /* a statement already read a name: primary starts from it */
static char pendname[MAXNAME];
static char opbuf[12];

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

#define IBUFSZ 160
static unsigned char ibuf[IBUFSZ]; /* a local aggregate's initial bytes */
static unsigned ilen;
static unsigned char ibufmode;     /* initializer bytes go to ibuf, not the output */

static void expr(void);
static void expr1(void);
static void commaexpr(void);
static void unary(void);
static void statement(void);
static unsigned char typespec(void);
static unsigned char declarator(unsigned char base, char* name);

/* The bytes of the 6502's stack that the expressions and statements being read
 * take. Past MAXNEST the functions they call could run over its 256. */
#define MAXNEST 210
#define NLEVEL  4  /* level, unary */
#define NEXPR   14 /* primary or another, expr, commaexpr, assign, cond, lor, land */
#define NSTMT   4  /* statement, block */
static unsigned char nested;

static void deeper(unsigned char bytes)
{
    nested += bytes;
    if (nested > MAXNEST) {
        fail("nested too deeply");
    }
}

/* ---- types ---- */

static void enumspec(void)
{
    long v = 0;
    char name[MAXNAME];

    next();
    if (tok == T_ID) {
        next();
    }
    if (tok != '{') {
        return;
    }
    next();
    while (tok != '}') {
        if (tok != T_ID) {
            fail("expected a name");
        }
        strcpy(name, tokname);
        next();
        if (tok == '=') {
            next();
            v = cexpr();
        }
        addenum(name, v);
        ++v;
        if (tok != ',') {
            break;
        }
        next();
    }
    expect('}', "'}'");
}

static unsigned char aggspec(unsigned char isunion)
{
    char tag[MAXNAME];
    char mn[MAXNAME];
    unsigned char t;
    unsigned char base;
    unsigned char mt;
    int f;

    next();
    tag[0] = 0;
    if (tok == T_ID) {
        strcpy(tag, tokname);
        next();
    }
    if (tok != '{') {
        if (tag[0] == 0) {
            fail("expected a tag or '{'");
        }
        f = findtag(tag, isunion);
        return f >= 0 ? (unsigned char)f : newagg(tag, isunion);
    }
    next();
    f = tag[0] != 0 ? findtag(tag, isunion) : -1;
    if (f >= 0) {
        if (tflag[f] & T_ISDONE) {
            fail2("redefined: ", tag);
        }
        t = (unsigned char)f;
    } else {
        t = newagg(tag, isunion);
    }
    while (tok != '}') {
        if (tok == T_EOF) {
            fail("expected '}'");
        }
        base = typespec();
        if (tok == ';') {
            next();
            continue;
        }
        for (;;) {
            mt = declarator(base, mn);
            if (dunsized) {
                fail("array without a length");
            }
            addmember(t, mn, mt);
            if (tok != ',') {
                break;
            }
            next();
        }
        expect(';', "';'");
    }
    next();
    tflag[t] |= T_ISDONE;
    return t;
}

/* typespec reads the specifiers of a declaration or a cast and returns the
 * type; the storage class is left in sclass. */
static unsigned char typespec(void)
{
    unsigned char nlong = 0;
    unsigned char nshort = 0;
    unsigned char uns = 0;
    unsigned char sig = 0;
    unsigned char base = 0;
    unsigned char named = 0xFF;
    int i;

    sclass = 0;
    for (;;) {
        unsupported();
        if (tok == T_INT) {
            base = 1;
        } else if (tok == T_CHAR) {
            base = 2;
        } else if (tok == T_VOID) {
            base = 3;
        } else if (tok == T_UNSIGNED) {
            uns = 1;
        } else if (tok == T_SIGNED) {
            sig = 1;
        } else if (tok == T_SHORT) {
            ++nshort;
        } else if (tok == T_LONG) {
            ++nlong;
        } else if (tok == T_STATIC) {
            sclass = 1;
        } else if (tok == T_EXTERN) {
            sclass = 2;
        } else if (tok == T_TYPEDEF) {
            sclass = 3;
        } else if (tok == T_STRUCT || tok == T_UNION) {
            named = aggspec((unsigned char)(tok == T_UNION));
            continue;
        } else if (tok == T_ENUM) {
            enumspec();
            named = TY_INT;
            continue;
        } else if (tok == T_ID && named == 0xFF && !base && !uns && !sig && !nshort && !nlong
                   && (i = findtypedef(tokname)) >= 0) {
            named = tdtype[i];
        } else if (tok != T_QUAL) {
            break;
        }
        next();
    }
    if (named != 0xFF) {
        return named;
    }
    if (nlong > 1) {
        fail("unsupported: long long");
    }
    if (base == 3) {
        return TY_VOID;
    }
    if (base == 2) {
        return sig ? TY_SCHAR : TY_CHAR;
    }
    if (nlong) {
        return uns ? TY_ULONG : TY_LONG;
    }
    if (!base && !uns && !sig && !nshort) {
        fail("expected a type");
    }
    return uns ? TY_UINT : TY_INT;
}

/* declarator reads stars, an optional name into name (if not null) and array
 * lengths. An empty first length leaves dunsized set and returns the element
 * type. */
static unsigned char declarator(unsigned char base, char* name)
{
    unsigned dims[4];
    unsigned char nd = 0;
    unsigned char i;
    long c;

    dunsized = 0;
    while (tok == '*') {
        base = mkptr(base);
        next();
        while (tok == T_QUAL) {
            next();
        }
    }
    if (name != 0) {
        name[0] = 0;
        if (tok == T_ID) {
            strcpy(name, tokname);
            next();
        }
    }
    while (tok == '[') {
        next();
        if (nd == 4) {
            fail("too many dimensions");
        }
        if (tok == ']') {
            if (nd != 0) {
                fail("only the first length may be omitted");
            }
            dunsized = 1;
            dims[nd++] = 0;
        } else {
            c = cexpr();
            if (c <= 0 || c > 0xFFFFL) {
                fail("bad array length");
            }
            dims[nd++] = (unsigned)c;
        }
        expect(']', "']'");
    }
    for (i = nd; i > (dunsized ? 1 : 0); --i) {
        base = mkarr(base, dims[i - 1]);
    }
    return base;
}

static unsigned char typename(void)
{
    unsigned char t = typespec();

    return declarator(t, 0);
}

/* ---- conversions and values ---- */

static void rvalue(void)
{
    unsigned char t = etype;

    if (lvk == 1) {
        g_load(lvv);
    } else if (lvk == 2) {
        if (isarr(t)) {
            etype = mkptr(ttarget[t]);
        } else if (!isagg(t)) {
            if (tbytes[t] == 1) {
                g_helper("MCLDB");
                if (tflag[t]) {
                    g_helper("MCSEXT");
                }
            } else {
                g_helper(tbytes[t] == 4 ? "MCLDL" : "MCLDW");
            }
        }
    }
    lvk = 0;
}

/* convert turns the value in MCAC (and MCHI) of type from into type to. */
static void convert(unsigned char from, unsigned char to)
{
    if (tkind[to] == KIND_VOID || isagg(to) || isarr(to)) {
        return;
    }
    if (tbytes[to] == 4) {
        if (tbytes[from] < 4) {
            g_helper(isuns(from) ? "MCWU" : "MCWS");
        }
    } else if (tbytes[to] == 1 && tbytes[from] != 1) {
        g_helper(tflag[to] ? "MCSEXT" : "MCLOW");
    } else if (tbytes[to] == 1 && tflag[to] != tflag[from]) {
        g_helper(tflag[to] ? "MCSEXT" : "MCLOW");
    }
}

/* test reads an expression used as a condition and leaves it in MCAC as
 * zero or not. */
static void test(void)
{
    expr();
    if (islong(etype)) {
        g_helper("MCLBOOL");
    }
}

static unsigned char usens(const char* sfx)
{
    return (unsigned char)(strstr("DIV MOD SHR LT LE GT GE", sfx) != 0);
}

/* binop combines the pushed left operand (type lt) with MCAC (type rt) and
 * returns the type of the result. It scales for pointers, converts both
 * sides to the common type, and picks the helper. */
static unsigned char binop(unsigned char lv, int t, unsigned char lt, unsigned char rt)
{
    unsigned char lp = isptr(lt);
    unsigned char rp = isptr(rt);
    unsigned char ct;
    unsigned char lng;
    const char* sfx = opname(lv, t);

    if (lv == 2 && (lp || rp)) {
        if (t == '+') {
            if (lp && rp) {
                fail("cannot add two pointers");
            }
            if (lp) {
                g_scale(pointee(lt));
                g_helper("MCADD");
                return lt;
            }
            g_helper("MCXCH");
            g_scale(pointee(rt));
            g_helper("MCADD");
            return rt;
        }
        if (lp && rp) {
            g_helper("MCSUB");
            g_unscale(pointee(lt));
            return TY_INT;
        }
        if (!lp) {
            fail("cannot subtract a pointer from an integer");
        }
        g_scale(pointee(lt));
        g_helper("MCSUB");
        return lt;
    }
    ct = lv == 3 ? promote(lt) : usual(lt, rt);
    lng = islong(ct);
    if (lng) {
        if (!islong(lt)) {
            g_helper(isuns(lt) ? "MCLWU" : "MCLWS");
        }
        if (lv != 3 && !islong(rt)) {
            g_helper(isuns(rt) ? "MCWU" : "MCWS");
        }
    }
    strcpy(opbuf, lng ? "MCL" : "MC");
    if (isuns(ct) && usens(sfx)) {
        strcat(opbuf, "U");
    }
    strcat(opbuf, sfx);
    g_helper(opbuf);
    return lv == 4 || lv == 5 ? TY_INT : ct;
}

/* An lvalue being assigned to is of kind 1, a local; 2, at an address that was
 * pushed; or 3, at the address in h. target gets it out of the way. */
static unsigned char target(struct hold* h)
{
    if (lvk == 2) {
        if (tbytes[etype] <= 2 && !isagg(etype) && g_hold(h)) {
            return 3;
        }
        g_push(TY_UINT);
    }
    return lvk;
}

/* reread loads the present value of that lvalue. */
static void reread(unsigned char k, struct hold* h)
{
    lvk = k;
    if (k == 3) {
        pnd = *h;
        lvk = 2;
    }
    rvalue();
}

/* constop is binop for a left side that is the constant left and was not
 * pushed; the right side is at hand. With a constant there too it is worked out
 * here. Else the sides change places, which only -, /, % and the shifts must
 * undo when the program runs. */
static unsigned char constop(unsigned char lv, int t, unsigned char lt, unsigned left)
{
    unsigned char rt = etype;
    unsigned char ct;

    if (pend == PEND_CONST && tkind[rt] == KIND_INT && !islong(rt) && (lv != 1 || pendv != 0)) {
        ct = lv == 3 ? promote(lt) : usual(lt, rt);
        pendv = (unsigned)cop(t, ccast(ct, left), ccast(lv == 3 ? TY_INT : ct, pendv));
        return lv == 4 || lv == 5 ? TY_INT : ct;
    }
    if (lv == 3 && islong(rt)) {
        rt = TY_INT; /* the low word of a count is enough */
    }
    g_push(rt);
    g_const(left);
    if (lv == 4) {
        t = t == '<' ? '>' : t == '>' ? '<' : t == T_LE ? T_GE : T_LE;
    } else if (lv == 3 || t == '-' || t == '/' || t == '%') {
        if (islong(rt)) {
            convert(lt, TY_LONG);
            lt = TY_LONG;
            g_helper("MCLXCH");
        } else {
            g_helper("MCXCH");
        }
        return binop(lv, t, lt, rt);
    }
    return binop(lv, t, rt, lt);
}

static void store(unsigned char k, unsigned char v, unsigned char t, struct hold* h)
{
    if (k == 3) {
        g_storeat(h, tbytes[t]);
        return;
    }
    if (k == 1) {
        g_store(v);
        return;
    }
    if (tbytes[t] == 1) {
        g_helper("MCSTB");
        if (tflag[t]) {
            g_helper("MCSEXT");
        }
    } else {
        g_helper(tbytes[t] == 4 ? "MCSTL" : "MCSTW");
    }
}

/* ---- expressions ---- */

static void call(const char* name)
{
    int f = findfunc(name);
    unsigned char fpt[MAXPARAMS]; /* the parameter types of the callee; local, because an argument may call too */
    unsigned char n = 0;
    unsigned char pt;
    unsigned bytes = 0;

    if (f < 0) {
        fail2("call to undeclared function ", name);
    }
    higet(fpt, HI_PTYS + f * MAXPARAMS, MAXPARAMS);
    next();
    if (tok != ')') {
        for (;;) {
            expr1();
            if (isagg(etype)) {
                fail("unsupported: struct by value");
            }
            pt = n < FNPARAMS(f) ? fpt[n] : promote(etype);
            convert(etype, pt);
            g_push(pt);
            bytes += pushsize(pt);
            if (++n > 100 || bytes > 250) {
                fail("too many arguments");
            }
            if (tok != ',') {
                break;
            }
            next();
        }
    }
    expect(')', "')'");
    if (FVARIADIC(f) ? n < FNPARAMS(f) : n != FNPARAMS(f)) {
        fail2("wrong number of arguments to ", name);
    }
    g_call(name, bytes);
    etype = FRTYPE(f);
    lvk = 0;
}

static void primary(void)
{
    char name[MAXNAME];
    unsigned char t;
    int v;
    int g;

    unsupported();
    lvk = 0;
    if (tok == T_NUM) {
        if (tbytes[toktype] == 4) {
            g_constl(tokl);
        } else {
            g_const(tokval);
        }
        etype = toktype;
        next();
    } else if (tok == T_STR) {
        g_str(tokval);
        etype = mkptr(TY_CHAR);
        next();
    } else if (tok == '(' && !havepend) {
        next();
        if (istype()) {
            t = typename();
            expect(')', "')'");
            unary();
            rvalue();
            if (isagg(t) || isarr(t) || isagg(etype)) {
                fail("bad cast");
            }
            convert(etype, t);
            etype = t;
        } else {
            commaexpr();
            expect(')', "')'");
        }
    } else if (tok == T_ID || havepend) {
        if (havepend) {
            strcpy(name, pendname);
            havepend = 0;
        } else {
            strcpy(name, tokname);
            next();
        }
        if (tok == '(') {
            call(name);
            return;
        }
        v = findvar(name);
        g = -1;
        if (v >= 0 && vglob[v]) {
            g = vglob[v] - 1;
        } else if (v < 0) {
            g = findglobal(name);
        }
        if (g >= 0) {
            g_gaddr(GNAME(g));
            lvk = 2;
            etype = GTYPE(g);
        } else if (v >= 0) {
            etype = vtype[v];
            if (isarr(etype) || isagg(etype)) {
                g_addr((unsigned char)v);
                lvk = 2;
            } else {
                lvk = 1;
                lvv = (unsigned char)v;
            }
        } else if ((g = findenum(name)) >= 0) {
            g_const((unsigned)EVALUE(g));
            etype = TY_INT;
        } else {
            fail2("undeclared: ", name);
        }
    } else {
        fail("expected an expression");
    }
}

/* incdec applies ++ or -- to the pending lvalue and leaves the new value in
 * MCAC; a postfix form then turns it back into the old value. */
static void incdec(int op, unsigned char post)
{
    struct hold h;
    unsigned char k;
    unsigned char v = lvv;
    unsigned char t = etype;
    unsigned char r;

    if (lvk == 0 || isarr(t) || isagg(t)) {
        fail("invalid assignment");
    }
    k = target(&h);
    reread(k, &h);
    g_push(t);
    g_const(1);
    r = binop(2, op == T_INC ? '+' : '-', t, TY_INT);
    convert(r, t);
    store(k, v, t, &h);
    if (post) {
        g_push(t);
        g_const(1);
        r = binop(2, op == T_INC ? '-' : '+', t, TY_INT);
        convert(r, t);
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
        if (istype()) {
            t = typename();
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
    g_const(tbytes[t]);
    etype = TY_INT;
}

/* postfix handles e[i], e.m, e->m, e++ and e--. */
static void postfix(void)
{
    struct hold h;
    unsigned char held;
    unsigned char t;
    int op;
    int m;

    for (;;) {
        if (tok == '[') {
            rvalue();
            t = etype;
            held = g_hold(&h);
            if (!held) {
                g_push(t);
            }
            next();
            expr();
            expect(']', "']'");
            g_scale(pointee(t));
            if (held) {
                g_index(&h);
            } else {
                g_helper("MCADD");
            }
            etype = ttarget[t];
            lvk = 2;
        } else if (tok == '.' || tok == T_ARROW) {
            op = tok;
            next();
            if (tok != T_ID) {
                fail("expected a member name");
            }
            if (op == T_ARROW) {
                rvalue();
                if (!isptr(etype) || !isagg(ttarget[etype])) {
                    fail("not a pointer to a struct");
                }
                t = ttarget[etype];
            } else {
                if (lvk != 2 || !isagg(etype)) {
                    fail("not a struct");
                }
                t = etype;
            }
            m = findmember(t, tokname);
            if (m < 0) {
                fail2("no such member: ", tokname);
            }
            next();
            g_addoff(MOFF(m));
            lvk = 2;
            etype = mtype[m];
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

    if (havepend) {
        primary();
        postfix();
    } else if (op == '-' || op == '!' || op == '~' || op == '+') {
        next();
        unary();
        if (op == '!') {
            rvalue();
            if (islong(etype)) {
                g_helper("MCLBOOL");
            }
            g_helper("MCLNOT");
            etype = TY_INT;
            return;
        }
        rvalue();
        if (op == '-') {
            g_helper(islong(etype) ? "MCLNEG" : "MCNEG");
        } else if (op == '~') {
            g_helper(islong(etype) ? "MCLCOM" : "MCCOM");
        }
        etype = promote(etype);
    } else if (op == '*') {
        next();
        unary();
        rvalue();
        pointee(etype);
        etype = ttarget[etype];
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
        etype = mkptr(etype);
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

/* levelof is the level of the binary operator t, as opname has them, or 0. */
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

/* level reads operands and the binary operators up to level lv between them. It
 * calls itself only for a right side that binds tighter, because the 6502's
 * stack has room for some 100 calls inside one another. */
static void level(unsigned char lv)
{
    unsigned left;
    unsigned char lt;
    unsigned char at;
    int t;

    deeper(NLEVEL);
    unary();
    while ((at = levelof(tok)) != 0 && at <= lv) {
        t = tok;
        rvalue();
        lt = etype;
        next();
        if (!dry && pend == PEND_CONST && tkind[lt] == KIND_INT && !islong(lt)) {
            left = pendv;
            pend = PEND_NONE;
            level((unsigned char)(at - 1));
            rvalue();
            etype = constop(at, t, lt, left);
            continue;
        }
        g_push(lt);
        level((unsigned char)(at - 1));
        rvalue();
        etype = binop(at, t, lt, etype);
    }
    nested -= NLEVEL;
}

/* condval makes the value a truth value in MCAC. */
static void condval(void)
{
    rvalue();
    if (islong(etype)) {
        g_helper("MCLBOOL");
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
    condval();
    f = newlabel();
    while (tok == T_ANDAND) {
        g_jumpfalse(f);
        next();
        level(8);
        condval();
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
    condval();
    t = newlabel();
    while (tok == T_OROR) {
        g_jumptrue(t);
        next();
        land();
        condval();
    }
    g_label(t);
    g_helper("MCBOOL");
    etype = TY_INT;
}

/* The type of the second arm is not known when the first is written, so a
 * first arm that has to become a long does so behind the second. */
static void cond(void)
{
    unsigned f;
    unsigned e;
    unsigned char t;
    unsigned char u;

    lor();
    if (tok != '?') {
        return;
    }
    condval();
    f = newlabel();
    e = newlabel();
    g_jumpfalse(f);
    next();
    expr();
    expect(':', "':'");
    t = etype;
    g_jump(e);
    g_label(f);
    cond();
    rvalue();
    u = etype;
    if (isint(t) && isint(u)) {
        etype = usual(t, u);
        convert(u, etype);
        if (islong(etype) && !islong(t)) {
            f = newlabel();
            g_jump(f);
            g_label(e);
            convert(t, etype);
            e = f;
        }
    } else if (isptr(t) && (isint(u) || tkind[ttarget[t]] == KIND_VOID)) {
        etype = t;
    }
    g_label(e);
}

/* The compound assignments, in the order of T_PLUSEQ: the level and the
 * operator token of each. */
static const unsigned char coplv[] = {2, 2, 1, 1, 1, 6, 8, 7, 3, 3};
static const char coptok[] = "+-*/%&|^";

/* assign handles = and the compound forms, right to left. For a memory
 * target the address waits on the soft stack under the value. */
static void assign(void)
{
    struct hold h;
    unsigned char k;
    unsigned char v;
    unsigned char t;
    unsigned char ct;
    int op;
    int ot;

    cond();
    if (tok != '=' && (tok < T_PLUSEQ || tok > T_SHREQ)) {
        return;
    }
    if (lvk == 0 || isarr(etype)) {
        fail("invalid assignment");
    }
    op = tok;
    v = lvv;
    t = etype;
    next();
    k = target(&h);
    if (op == '=') {
        assign();
        rvalue();
        if (isagg(t)) {
            if (etype != t) {
                fail("incompatible types");
            }
            g_copy(tbytes[t]);
            etype = t;
            lvk = 0;
            return;
        }
        convert(etype, t);
    } else {
        reread(k, &h);
        g_push(t);
        assign();
        rvalue();
        if (op - T_PLUSEQ < 8) {
            ot = coptok[op - T_PLUSEQ];
        } else if (op == T_SHLEQ) {
            ot = T_SHL;
        } else {
            ot = T_SHR;
        }
        ct = binop(coplv[op - T_PLUSEQ], ot, t, etype);
        convert(ct, t);
    }
    store(k, v, t, &h);
    etype = t;
    lvk = 0;
}

static void commaexpr(void)
{
    deeper(NEXPR);
    assign();
    while (tok == ',') {
        rvalue();
        next();
        assign();
    }
    nested -= NEXPR;
}

static void expr1(void)
{
    deeper(NEXPR);
    assign();
    rvalue();
    nested -= NEXPR;
}

static void expr(void)
{
    commaexpr();
    rvalue();
}

/* ---- initializers ---- */

static void ebyte(unsigned char b)
{
    if (ibufmode) {
        if (ilen >= IBUFSZ) {
            fail("too many variables for one function");
        }
        ibuf[ilen++] = b;
    } else {
        fprintf(outf, "  .byte $%02X\n", b);
    }
}

static void epad(unsigned long n)
{
    while (n > 0) {
        ebyte(0);
        --n;
    }
}

static void eaddr(const char* prefix, unsigned n, const char* name)
{
    if (ibufmode) {
        fail("not a constant");
    }
    if (name != 0) {
        fprintf(outf, "  .byte <GV_%s, >GV_%s\n", name, name);
    } else {
        fprintf(outf, "  .byte <%s%u, >%s%u\n", prefix, n, prefix, n);
    }
}

static void ginit(unsigned char t);

/* initarray reads the initializer of an array of elem, a { list } or a string
 * for a char array, and returns the number of elements written. A limit of 0
 * means the length is not fixed. */
static unsigned initarray(unsigned char elem, unsigned limit)
{
    unsigned n = 0;
    unsigned i;
    unsigned char buf[1];

    if (tok == T_STR && tbytes[elem] == 1) {
        n = toklen;
        if (limit != 0 && n > limit) {
            if (n - 1 != limit) {
                fail("too many initializers");
            }
            n = limit;
        }
        for (i = 0; i < n; ++i) {
            pool_read(buf, tokoff + i, 1);
            ebyte(buf[0]);
        }
        next();
        return n;
    }
    expect('{', "'{'");
    while (tok != '}') {
        if (limit != 0 && n >= limit) {
            fail("too many initializers");
        }
        ginit(elem);
        ++n;
        if (tok != ',') {
            break;
        }
        next();
    }
    expect('}', "'}'");
    return n;
}

/* ginit writes the initial bytes of one object of type t. */
static void ginit(unsigned char t)
{
    unsigned char braces = 0;
    unsigned char amp = 0;       /* 1 after an & */
    unsigned char m;
    unsigned wrote = 0;
    unsigned n;
    int g;
    long v;

    if (isarr(t)) {
        n = initarray(ttarget[t], TCOUNT(t));
        epad((unsigned long)(TCOUNT(t) - n) * tbytes[ttarget[t]]);
        return;
    }
    if (isagg(t)) {
        expect('{', "'{'");
        for (m = 0; m < nmem; ++m) {
            if (mowner[m] != t) {
                continue;
            }
            if (tok == '}') {
                break;
            }
            ginit(mtype[m]);
            wrote += tbytes[mtype[m]];
            if (tok == ',') {
                next();
            } else {
                break;
            }
            if (tflag[t] & T_ISUNION) {
                break;
            }
        }
        expect('}', "'}'");
        epad(tbytes[t] - wrote);
        return;
    }
    if (tok == '{') {
        braces = 1;
        next();
    }
    if (tok == T_STR && isptr(t)) {
        eaddr("S_", tokval, 0);
        next();
    } else {
        if (tok == '&' && isptr(t)) {
            next();
            amp = 1;
        }
        if (tok == T_ID && isptr(t) && (g = findglobal(tokname)) >= 0 && (amp || isarr(GTYPE(g)))) {
            eaddr(0, 0, GNAME(g));
            next();
        } else {
            v = amp ? caddr() : cexpr();
            for (n = 0; n < tbytes[t]; ++n) {
                ebyte((unsigned char)v);
                v >>= 8;
            }
        }
    }
    if (braces) {
        if (tok == ',') {
            next();
        }
        expect('}', "'}'");
    }
}

/* ---- declarations ---- */

/* globaldef defines the global name of type t, with an initializer if tok is
 * '='. A zeroed global gets an address after the program (MCEND). */
static void globaldef(const char* name, unsigned char t, unsigned char extrn)
{
    unsigned n;

    if (tok == '=') {
        next();
        g_datastart();
        fprintf(outf, "GV_%s:\n", name);
        if (dunsized) {
            n = initarray(t, 0);
            t = mkarr(t, n);
        } else {
            ginit(t);
        }
        g_dataend();
        addglobal(name, t, 1);
        datasize += tbytes[t];
    } else {
        if (dunsized) {
            fail("array length required");
        }
        if (extrn) {
            addglobal(name, t, 0);
            return;
        }
        SETGOFF(addglobal(name, t, 1), (unsigned)bssoff + 1);
        bssoff += tbytes[t];
        datasize += tbytes[t];
    }
    if (datasize > 40000UL) {
        fail("program too large");
    }
}

/* localinit reads the initializer of a local and defines it. */
static unsigned char localinit(const char* name, unsigned char t)
{
    unsigned char v;
    unsigned i;
    unsigned n;

    if (isarr(t) || isagg(t) || dunsized) {
        if (tok == '{' || (tok == T_STR && (isarr(t) || dunsized))) {
            ibufmode = 1;
            ilen = 0;
            if (dunsized) {
                n = initarray(t, 0);
                t = mkarr(t, n);
            } else {
                ginit(t);
            }
            ibufmode = 0;
            v = addvar(name, 0, t);
            for (i = 0; i < ilen; ++i) {
                g_initbyte(vpos[v] + i, ibuf[i]);
            }
            return v;
        }
        if (isagg(t)) {
            v = addvar(name, 0, t);
            g_addr(v);
            g_push(TY_UINT);
            expr1();
            if (etype != t) {
                fail("incompatible types");
            }
            g_copy(tbytes[t]);
            return v;
        }
        fail("expected an initializer list");
    }
    v = addvar(name, 0, t);
    expr1();
    convert(etype, t);
    g_store(v);
    return v;
}

/* declaration reads `specifiers declarator [= init] {, declarator [= init]} ;`
 * inside a function. */
static void declaration(void)
{
    unsigned char base = typespec();
    unsigned char sc = sclass;
    char name[MAXNAME];
    char sname[4]; /* a static local's global: its number, in letters after a 0 */
    unsigned char t;
    unsigned lab = 0;
    unsigned char skip;

    if (tok == ';') {
        next();
        return;
    }
    for (;;) {
        t = declarator(base, name);
        if (name[0] == 0) {
            fail("expected a name");
        }
        if (sc == 3) {
            addtypedef(name, t);
        } else if (sc == 2) {
            fail("unsupported: extern in a function");
        } else if (sc == 1) {
            sname[0] = '0';
            sname[1] = (char)('A' + (nglobs >> 4));
            sname[2] = (char)('A' + (nglobs & 15));
            sname[3] = 0;
            skip = (unsigned char)(tok == '=');
            if (skip) {
                lab = newlabel(); /* the data sits in the code: jump over it */
                g_jump(lab);
            }
            globaldef(sname, t, 0);
            if (skip) {
                g_label(lab);
            }
            addalias(name, (unsigned char)(nglobs - 1));
        } else if (tok == '=') {
            next();
            localinit(name, t);
        } else {
            if (dunsized) {
                fail("array length required");
            }
            addvar(name, 0, t);
        }
        if (tok != ',') {
            break;
        }
        next();
    }
    expect(';', "';'");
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

    deeper(NSTMT);
    g_fits();
    unsupported();
    if (istype()) {
        declaration();
    } else if (tok == '{') {
        next();
        block();
    } else if (tok == T_RETURN) {
        next();
        if (tok != ';') {
            expr();
            convert(etype, currtype);
        }
        g_return(curfunc);
        expect(';', "';'");
    } else if (tok == T_IF) {
        next();
        expect('(', "'('");
        test();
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
        test();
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
        test();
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
        if (istype()) {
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
            test();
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
    } else if (tok == T_GOTO) {
        next();
        if (tok != T_ID) {
            fail("expected a label");
        }
        g_jump(llab[findlabel(tokname)]);
        next();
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
        g_store(v);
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
        if (nsw == 0) {
            fail("case outside a switch");
        }
        next();
        a = (unsigned)cexpr();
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
        if (tok == T_ID) {
            strcpy(pendname, tokname);
            next();
            if (tok == ':') {
                next();
                i = findlabel(pendname);
                if (ldef[i]) {
                    fail2("duplicate label: ", pendname);
                }
                ldef[i] = 1;
                g_label(llab[i]);
                nested -= NSTMT;
                return;
            }
            havepend = 1;
        }
        expr();
        pend = PEND_NONE; /* the value is not used */
        expect(';', "';'");
    }
    nested -= NSTMT;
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
        if (!istype()) {
            fail("expected a parameter type");
        }
        t = typespec();
        t = declarator(t, name);
        if (dunsized) {
            t = mkptr(t);
        } else if (isarr(t)) {
            t = mkptr(ttarget[t]);
        }
        if (t == TY_VOID && curparams == 0 && tok == ')') {
            return; /* (void) */
        }
        if (tkind[t] == KIND_VOID) {
            fail("a parameter cannot be void");
        }
        addvar(name, 1, t);
        if (tok != ',') {
            return;
        }
        next();
    }
}

static void function(unsigned char rtype, const char* name)
{
    unsigned char variadic;
    unsigned char i;

    if (isagg(rtype)) {
        fail("unsupported: struct by value");
    }
    next();
    resetvars();
    params(&variadic);
    expect(')', "')'");
    if (tok == ';') {
        declfunc(name, variadic, 0, rtype);
        next();
        return;
    }
    if (tok != '{') {
        fail("expected ';' or '{'");
    }
    if (variadic) {
        fail("unsupported: variadic definition");
    }
    declfunc(name, variadic, 1, rtype);
    next();
    strcpy(curfunc, name);
    currtype = rtype;
    g_funcstart(name);
    g_prologue(name);
    while (tok != '}') {
        if (tok == T_EOF) {
            fail("expected '}'");
        }
        statement();
    }
    for (i = 0; i < nlabs; ++i) {
        if (!ldef[i]) {
            fail2("undefined label: ", LNAME(i));
        }
    }
    next();
    g_epilogue(name, curlocals);
}

/* external reads one declaration at file scope. */
static void external(void)
{
    unsigned char base;
    unsigned char sc;
    unsigned char t;
    char name[MAXNAME];

    unsupported();
    if (!istype()) {
        fail("expected a declaration");
    }
    base = typespec();
    sc = sclass;
    if (tok == ';') {
        next();
        return;
    }
    for (;;) {
        t = declarator(base, name);
        if (name[0] == 0) {
            fail("expected a name");
        }
        if (tok == '(' && !dunsized) {
            if (sc == 3) {
                fail("unsupported: function typedef");
            }
            function(t, name);
            return;
        }
        if (sc == 3) {
            addtypedef(name, t);
        } else {
            globaldef(name, t, (unsigned char)(sc == 2));
        }
        if (tok != ',') {
            break;
        }
        next();
    }
    expect(';', "';'");
}

static void program(void)
{
    unsigned char i;

    inittypes();
    next();
    while (tok != T_EOF) {
        external();
    }
    for (i = 0; i < nglobs; ++i) {
        if (!GDEFINED(i)) {
            fail2("undefined: ", GNAME(i));
        }
    }
}
