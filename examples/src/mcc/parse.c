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
static unsigned char sregister; /* it said register */
static unsigned char dunsized; /* the declarator had an empty first [] */
static unsigned char currtype; /* the return type of the function being compiled */
static unsigned char fundecl;  /* the declarator to come may declare a function */
static unsigned char dfunc;    /* it did, and its parameters are variables now */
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

/* What follows the last statement is not reached: for the warning about a
 * function that ends without a value. */
static unsigned char dead;
static unsigned char lleft[MAXLOOP + 1]; /* 1 after a break in it, 2 after a continue */

static void expr(void);
static void expr1(void);
static void commaexpr(void);
static void unary(void);
static void statement(void);
static unsigned char typespec(void);
static unsigned char declarator(unsigned char base, char* name);

/* The bytes of the 6502's stack that the expressions and statements being read
 * take. Past MAXNEST the functions they call could run over its 256. */
#define MAXNEST 208 /* function and block come before */
#define NLEVEL  4  /* level, unary */
#define NEXPR   14 /* primary or another, expr, commaexpr, assign, cond, lor, land */
#define NARGS   2  /* args */
#define NSTMT   6  /* statement and block, which may be in two segments: MCFAR has room for 85 calls */
#define NDECL   6  /* direct and declarator, or direct, params, typespec */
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
    expect('}');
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
        f = findtag(tag, isunion, (unsigned char)(tok == ';' ? typescope : 0));
        return f >= 0 ? (unsigned char)f : newagg(tag, isunion);
    }
    next();
    f = findtag(tag, isunion, typescope);
    if (f >= 0) {
        if (tflag[f] & T_ISDONE) {
            fail2(redefined, tag);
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
        expect(';');
    }
    next();
    tflag[t] |= T_ISDONE;
    noteagg(t);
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
    unsigned char reg = 0;
    unsigned char sc = 0; /* a struct's members set sclass too */
    int i;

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
            sc = 1;
        } else if (tok == T_EXTERN) {
            sc = 2;
        } else if (tok == T_TYPEDEF) {
            sc = 3;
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
        } else if (tok == T_REGISTER) {
            reg = 1;
        } else if (tok != T_QUAL) {
            break;
        }
        next();
    }
    sclass = sc;
    sregister = reg;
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

/* What a declarator says, from its name outward: an array of dnum, a pointer to,
 * or a function returning, whose parameters are at dsig + dnum. declarator then
 * goes back from the last to the first. A parameter's declarator uses the rest
 * of the tables. */
#define MAXDOPS 12
#define MAXDSIG 4
static unsigned char dop[MAXDOPS];
static unsigned dnum[MAXDOPS];
static unsigned char ndop;
static unsigned char dsig[MAXDSIG * SIGSIZE];
static unsigned char ndsig;

static void addop(unsigned char kind, unsigned n)
{
    if (ndop == MAXDOPS) {
        fail("declarator too long");
    }
    dop[ndop] = kind;
    dnum[ndop++] = n;
}

/* params reads parameters up to the ')'. sig gets how the function is called.
 * With define they become variables. */
static void params(unsigned char* sig, unsigned char define)
{
    char name[MAXNAME];
    unsigned char t;
    unsigned char n = 0;
    unsigned char more = 0;
    unsigned char reg;

    deeper(NDECL);
    if (tok == ')') {
        more = SIG_NONE;
    }
    while (tok != ')') {
        if (tok == T_ELL) {
            more = SIG_MORE;
            next();
            break;
        }
        unsupported();
        if (!istype()) {
            fail("expected a parameter type");
        }
        t = typespec();
        reg = sregister;
        t = declarator(t, name);
        if (dunsized) {
            t = mkptr(t);
        } else if (isarr(t)) {
            t = mkptr(ttarget[t]);
        } else if (isfunc(t)) {
            t = mkptr(t);
        }
        if (t == TY_VOID && n == 0 && tok == ')') {
            break; /* (void) */
        }
        if (tkind[t] == KIND_VOID) {
            fail("a parameter cannot be void");
        }
        if (n == MAXPARAMS) {
            fail("too many parameters");
        }
        sig[++n] = t;
        if (define) {
            wantreg = reg;
            addvar(name, 1, t);
        }
        if (tok != ',') {
            break;
        }
        next();
    }
    sig[0] = n | more;
    expect(')');
    nested -= NDECL;
}

/* direct reads a declarator into the tables. */
static void direct(char* name)
{
    unsigned char stars = 0;
    unsigned char sig[SIGSIZE];
    long c;

    deeper(NDECL);
    while (tok == '*' || tok == T_QUAL) {
        if (tok == '*') {
            ++stars;
        }
        next();
    }
    if (tok == T_ID && name != 0) {
        strcpy(name, tokname);
        next();
    } else if (tok == '(') {
        next();
        if (tok == ')' || istype()) {
            goto isfunction;
        }
        direct(name);
        expect(')');
    }
    for (;;) {
        if (tok == '[') {
            next();
            c = 0;
            if (tok != ']') {
                c = cexpr();
                if (c <= 0 || c > 0xFFFFL) {
                    fail("bad array length");
                }
            }
            addop(KIND_ARR, (unsigned)c);
            expect(']');
        } else if (tok == '(') {
            next();
            if (fundecl && ndop == 0 && name != 0 && name[0] != 0) {
                fundecl = 0;
                nvars = 0;
                curparams = 0;
                curpbytes = 0;
                curlocals = 0;
                curlarge = 0;
                scopestart = 0;
                nlabs = 0;
                mostregs = 0;
                params(sig, 1);
                memcpy(pty, sig, SIGSIZE);
                dfunc = 1;
                continue;
            }
isfunction:
            params(sig, 0);
            if (ndsig == MAXDSIG) {
                fail("declarator too long");
            }
            memcpy(dsig + ndsig * SIGSIZE, sig, SIGSIZE);
            addop(KIND_FUNC, ndsig++);
        } else {
            break;
        }
    }
    while (stars > 0) {
        addop(KIND_PTR, 0);
        --stars;
    }
    nested -= NDECL;
}

/* declarator reads a declarator, puts its name into name (if not null) and
 * returns the type. An array without a first length leaves dunsized set and
 * returns the element type. */
static unsigned char declarator(unsigned char base, char* name)
{
    unsigned char first = ndop;
    unsigned char firstsig = ndsig;
    unsigned char i;
    unsigned char k;

    if (name != 0) {
        name[0] = 0;
    }
    direct(name);
    for (i = ndop; i > first; ) {
        --i;
        k = dop[i];
        if (k == KIND_PTR) {
            base = mkptr(base);
        } else if (k == KIND_FUNC) {
            if (isarr(base) || isfunc(base)) {
                fail("a function cannot return that type");
            }
            base = mkfunc(base, dsig + dnum[i] * SIGSIZE);
        } else if (dnum[i] != 0) {
            base = mkarr(base, dnum[i]);
        } else if (i != first) {
            fail("only the first length may be omitted");
        }
    }
    dunsized = (unsigned char)(ndop > first && dop[first] == KIND_ARR && dnum[first] == 0);
    ndop = first;
    ndsig = firstsig;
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
        } else if (isfunc(t)) {
            etype = mkptr(t);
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

/* into converts the value at hand for an object of type t, which is to have it,
 * and warns when that cuts a constant. */
static void into(unsigned char t)
{
    if (isagg(t) || isagg(etype)) {
        if (etype != t) {
            fail("incompatible types");
        }
        return;
    }
    if (!dry && pend == PEND_CONST && !islong(etype)) {
        fits((unsigned char)tbytes[t], tflag[etype] || pendv >= 0xFF80u ? (long)(int)pendv : (long)pendv);
    }
    convert(etype, t);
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

/* binop combines the pushed left operand (type lt) with MCAC (type rt) and
 * returns the type of the result. It scales for pointers, converts both
 * sides to the common type, and picks the helper. */
static unsigned char binop(unsigned char lv, int t, unsigned char lt, unsigned char rt)
{
    unsigned char lp = isptr(lt);
    unsigned char rp = isptr(rt);
    unsigned char ct;
    unsigned char lng;
    unsigned size;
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
            size = pointee(lt); /* the distance is in bytes */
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
    if (isuns(ct) && strstr("DIV MOD SHR LT LE GT GE", sfx) != 0) {
        strcat(opbuf, "U");
    }
    strcat(opbuf, sfx);
    compares = lv == 4 || lv == 5;
    g_helper(opbuf);
    compares = 0;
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
        pnd.post = 0;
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

/* args reads the arguments of a call to a function that is called as sig says,
 * after the '(', and returns how many bytes it pushed. */
static unsigned args(const unsigned char* sig, const char* name)
{
    unsigned char n = 0;
    unsigned char np = (unsigned char)(sig[0] & 15);
    unsigned char pt;
    unsigned bytes = 0;

    deeper(NARGS);
    next();
    if (tok != ')') {
        for (;;) {
            expr1();
            pt = n < np ? sig[n + 1] : isagg(etype) ? etype : promote(etype);
            if (isagg(pt) || isagg(etype)) {
                into(pt);
            } else {
                convert(etype, pt);
            }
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
    expect(')');
    if (n < np || (n > np && !(sig[0] & (SIG_MORE | SIG_NONE)))) {
        fail2("wrong number of arguments to ", name);
    }
    nested -= NARGS;
    lvk = 0;
    return bytes;
}

/* getsig reads how function f is called; its own (), unlike that of a type,
 * means that it takes nothing. */
static void getsig(unsigned char* sig, unsigned char f)
{
    sig[0] = FSIG(f) & 31;
    higet(sig + 1, HI_PTYS + f * MAXPARAMS, MAXPARAMS);
}

static void call(const char* name)
{
    int f = findfunc(name);
    unsigned char sig[SIGSIZE]; /* local, because an argument may call too */

    if (f < 0) {
        fail2("call to undeclared function ", name);
    }
    getsig(sig, (unsigned char)f);
    g_call(name, args(sig, name));
    etype = FRTYPE(f);
}

/* callptr calls through the pointer at hand. */
static void callptr(void)
{
    unsigned char sig[SIGSIZE];
    unsigned char t;

    rvalue();
    t = ttarget[etype];
    if (!isptr(etype) || !isfunc(t)) {
        fail("not a function");
    }
    bankget(sig, NM_FTYS + t * SIGSIZE, SIGSIZE);
    g_push(etype);
    g_callptr(args(sig, "a pointer"));
    etype = ttarget[t];
}

static void primary(void)
{
    char name[MAXNAME];
    unsigned char t;
    unsigned char sig[SIGSIZE];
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
        if (dry) { /* for sizeof it is an array; elsewhere that would fill the type table */
            etype = mkarr(TY_CHAR, toklen);
            lvk = 2;
        } else {
            etype = mkptr(TY_CHAR);
        }
        next();
    } else if (tok == '(') {
        next();
        if (istype()) {
            t = typename();
            expect(')');
            unary();
            rvalue();
            if (isagg(t) || isarr(t) || isfunc(t) || isagg(etype)) {
                fail("bad cast");
            }
            convert(etype, t);
            etype = t;
        } else {
            commaexpr();
            expect(')');
        }
    } else if (tok == T_ID) {
        strcpy(name, tokname);
        next();
        v = findvar(name);
        g = -1;
        if (v >= 0) {
            vused[v] = 1;
        }
        if (v >= 0 && vglob[v]) {
            g = vglob[v] - 1;
        } else if (v < 0) {
            g = findglobal(name);
        }
        if (g >= 0) {
            SETGDEFINED(g, GDEFINED(g) | G_USED);
            g_gaddr((unsigned char)g, 0);
            lvk = 2;
            etype = GTYPE(g);
        } else if (v >= 0) {
            etype = vtype[v];
            if (isarr(etype) || isagg(etype)) {
                g_addr((unsigned char)v);
                lvk = 2;
            } else if (vreg[v]) {
                g_gaddr(NOG, vreg[v]);
                lvk = 2;
            } else {
                lvk = 1;
                lvv = (unsigned char)v;
            }
        } else if ((g = findenum(name)) >= 0) {
            g_const((unsigned)EVALUE(g));
            etype = TY_INT;
        } else if (tok == '(') {
            call(name);
        } else if ((g = findfunc(name)) >= 0) {
            g_func((unsigned char)g);
            getsig(sig, (unsigned char)g);
            etype = mkfunc(FRTYPE(g), sig);
            lvk = 2;
        } else {
            fail2("undeclared: ", name);
        }
    } else {
        fail("expected an expression");
    }
}

/* g_count adds by, 1 or -1, to the variable whose address is at hand, in place, and
 * returns 1; or returns 0. The value is that of the variable, or with post what
 * it was. */
static unsigned char g_count(int by, unsigned char post, unsigned char t)
{
    unsigned char size = (unsigned char)tbytes[t];

    if (dry || lvk != 2 || pend != PEND_GLOB || !isplain(&pnd) || late || jlab || tbytes[t] > 2) {
        return 0;
    }
    if (isptr(t)) {
        if (tbytes[ttarget[t]] == 0 || tbytes[ttarget[t]] > 2) {
            return 0;
        }
        by *= (int)tbytes[ttarget[t]];
    }
    g_unlazy();
    pend = size == 1 ? PEND_GB : PEND_GW;
    truth = 0;
    if (post) {
        pnd.post = (signed char)by;
        pnd.pw = size;
    } else {
        g_bump(&pnd, (signed char)by, size);
    }
    if (size == 1 && tflag[t]) {
        late = LATE_SEXT;
    }
    return 1;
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

    if (lvk == 0 || isarr(t) || isagg(t) || isfunc(t)) {
        fail("invalid assignment");
    }
    if (g_count(op == T_INC ? 1 : -1, post, t)) {
        etype = t;
        lvk = 0;
        return;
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
            expect(')');
        } else {
            commaexpr();
            expect(')');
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
    unsigned bound;
    int op;
    int m;

    for (;;) {
        if (tok == '[') {
            bound = isarr(etype) ? tbytes[etype] : 0;
            rvalue();
            t = etype;
            held = (unsigned char)(!pnd.ix && !pnd.post && g_hold(&h));
            if (!held) {
                g_push(t);
            }
            next();
            expr();
            expect(']');
            if (!held || !g_direct(&h, pointee(t), bound)) {
                g_scale(pointee(t));
                if (held) {
                    g_index(&h);
                } else {
                    g_helper("MCADD");
                }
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
                t = etype;
                if (!isagg(t)) {
                    fail("not a struct");
                }
                if (lvk == 0 && !dry) { /* what a function returned */
                    g_temp(addvar("", 0, t));
                }
            }
            m = findmember(t, tokname);
            if (m < 0) {
                fail2("no such member: ", tokname);
            }
            next();
            g_addoff(MOFF(m));
            lvk = 2;
            etype = mtype[m];
        } else if (tok == '(') {
            callptr();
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
    unsigned char i;

    if (op == '-' || op == '!' || op == '~' || op == '+') {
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
        if (!isptr(etype) || !isfunc(ttarget[etype])) {
            pointee(etype);
        }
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
        } else if (!dry && pend == PEND_GLOB && pnd.g == NOG && isplain(&pnd)) {
            for (i = nvars - 1; vreg[i] != pendv; --i) {
            }
            fail2("address of register variable: ", VNAME(i));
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

/* && and || skip the right side: a false (true) left jumps to a label that a test
 * can take over; see jlab. */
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
        g_skip("JEQ", f);
        next();
        level(8);
        condval();
    }
    g_join(f, 0);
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
        g_skip("JNE", t);
        next();
        land();
        condval();
    }
    g_join(t, 1);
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
    expect(':');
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
    if (lvk == 0 || isarr(etype) || isfunc(etype)) {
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
        into(t);
        if (isagg(t)) {
            g_copy(tbytes[t]);
            lvk = 0;
            return;
        }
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
        if (lazy == 2 && k == 3 && pend == PEND_CONST && pendv == 1 && op - T_PLUSEQ < 2 && !h.post) {
            pnd = h; /* the same as ++ or -- */
            lvk = 2;
            lazy = 0;
            if (g_count(op == T_PLUSEQ ? 1 : -1, 0, t)) {
                etype = t;
                lvk = 0;
                return;
            }
            lazy = 2;
            g_new(PEND_CONST, 1);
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
        g_drop();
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

static void epad(unsigned long n)
{
    while (n > 0) {
        g_byte(0);
        --n;
    }
}

/* eaddr writes an address: a name with n added, or without one the label n. */
static void eaddr(const char* prefix, unsigned n, const char* name)
{
    g_endbytes();
    if (name != 0 && n != 0) {
        fprintf(outf, "  .byte <%s%s+%u, >%s%s+%u\n", prefix, name, n, prefix, name, n);
    } else if (name != 0) {
        fprintf(outf, "  .byte <%s%s, >%s%s\n", prefix, name, prefix, name);
    } else {
        fprintf(outf, "  .byte <%s%u, >%s%u\n", prefix, n, prefix, n);
    }
}

static void ginit(unsigned char t, unsigned char inner);

/* comma steps to the next value of a list, if there is one. */
static unsigned char comma(void)
{
    if (tok == ',') {
        next();
        return (unsigned char)(tok != '}');
    }
    return 0;
}

/* initarray reads the initializer of an array of elem, a list or a string
 * for a char array, and returns the number of elements written. A limit of 0
 * means the length is not fixed. A list inside another one may have no braces;
 * it takes the values that it needs. */
static unsigned initarray(unsigned char elem, unsigned limit, unsigned char inner)
{
    unsigned n = 0;
    unsigned i;
    unsigned char buf[1];
    unsigned char braces = 1;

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
            g_byte(buf[0]);
        }
        next();
        return n;
    }
    if (inner && tok != '{') {
        braces = 0;
    } else {
        expect('{');
    }
    if (tok != '}') {
        do {
            if (limit != 0 && n == limit) {
                fail("too many initializers");
            }
            ginit(elem, 1);
            ++n;
        } while ((braces || n != limit) && comma());
    }
    if (braces) {
        expect('}');
    }
    return n;
}

/* gplace reads a place in the global g, or its address, and writes that: the name
 * with [n] and .member behind it, and + n or - n behind those. After an & (amp) the
 * place may have any type, else it must be an array, which is an address too. */
static void gplace(int g, unsigned char amp)
{
    unsigned char t = GTYPE(g);
    unsigned off = 0;
    unsigned size;
    unsigned n;
    int m;
    int op;
    char name[MAXNAME];

    SETGDEFINED(g, GDEFINED(g) | G_USED);
    strcpy(name, tokname);
    next();
    while (tok == '[' || tok == '.') {
        op = tok;
        next();
        if (op == '[') {
            if (!isarr(t)) {
                fail(notconst);
            }
            n = (unsigned)cexpr();
            expect(']');
            t = ttarget[t];
            off += n * tbytes[t];
        } else {
            m = tok == T_ID ? findmember(t, tokname) : -1;
            if (m < 0) {
                fail2("no such member: ", tokname);
            }
            next();
            off += MOFF(m);
            t = mtype[m];
        }
    }
    if (!amp) {
        if (!isarr(t)) {
            fail(notconst);
        }
        t = ttarget[t];
    }
    size = tbytes[t];
    while (tok == '+' || tok == '-') {
        op = tok;
        next();
        n = (unsigned)cbin(1) * size;
        off = op == '+' ? off + n : off - n;
    }
    eaddr("GV_", off, name);
}

/* ginit writes the initial bytes of one object of type t, which is inner when it
 * is part of a list. */
static void ginit(unsigned char t, unsigned char inner)
{
    unsigned char braces = 0;
    unsigned char amp = 0;       /* 1 after an & */
    unsigned char m;
    unsigned wrote = 0;
    unsigned n;
    int g;
    long v;

    if (isarr(t)) {
        n = initarray(ttarget[t], TCOUNT(t), inner);
        epad((unsigned long)(TCOUNT(t) - n) * tbytes[ttarget[t]]);
        return;
    }
    if (isagg(t)) {
        if (!inner || tok == '{') {
            braces = 1;
            expect('{');
        }
        n = 0; /* 1 after a value */
        for (m = 0; m < nmem && tok != '}'; ++m) {
            if (mowner[m] != t) {
                continue;
            }
            if (n && !comma()) {
                break;
            }
            ginit(mtype[m], 1);
            wrote += tbytes[mtype[m]];
            n = 1;
            if (tflag[t] & T_ISUNION) {
                break;
            }
        }
        if (braces) {
            comma();
            expect('}');
        }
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
        if (tok == T_ID && isptr(t) && (g = findglobal(tokname)) >= 0 && (amp || isarr(GTYPE(g)) || isagg(GTYPE(g)))) {
            gplace(g, amp);
        } else if (tok == T_ID && isptr(t) && (g = findfunc(tokname)) >= 0) {
            eaddr(g_funcname((unsigned char)g), 0, tokname);
            next();
        } else {
            v = amp ? caddr() : cexpr();
            fits(tbytes[t], v);
            for (n = 0; n < tbytes[t]; ++n) {
                g_byte((unsigned char)v);
                v >>= 8;
            }
        }
    }
    if (braces) {
        if (tok == ',') {
            next();
        }
        expect('}');
    }
}

/* ---- declarations ---- */

/* declproto declares a function that got its type without parameters of its own. */
static void declproto(const char* name, unsigned char t)
{
    unsigned char sig[SIGSIZE];

    bankget(sig, NM_FTYS + t * SIGSIZE, SIGSIZE);
    declfunc(name, sig, 0, ttarget[t]);
}

/* globaldef defines the global name of type t, with an initializer if tok is
 * '='. A zeroed global gets an address after the program (MCEND). */
static void globaldef(const char* name, unsigned char t, unsigned char extrn)
{
    unsigned n;

    if (isfunc(t)) {
        declproto(name, t);
        return;
    }
    if (!isdata(t) && !extrn) {
        fail("a variable cannot have that type");
    }
    if (tok == '=') {
        next();
        g_datastart();
        fprintf(outf, "GV_%s:\n", name);
        if (dunsized) {
            n = initarray(t, 0, 0);
            t = mkarr(t, n);
        } else {
            ginit(t, 0);
        }
        g_endbytes();
        g_dataend();
        addglobal(name, t, G_INIT);
        datasize += tbytes[t];
    } else {
        if (dunsized) {
            fail("array length required");
        }
        addglobal(name, t, (unsigned char)(extrn ? 0 : G_ZERO));
    }
    if (datasize > 40000UL) {
        fail("program too large");
    }
}

/* localinit reads the initializer of a local and defines it. The values of an
 * array or struct are data, which is copied. */
static void localinit(const char* name, unsigned char t, unsigned char reg)
{
    unsigned char v;
    unsigned lab;
    unsigned skip;

    if (dunsized || isarr(t) || (isagg(t) && tok == '{')) {
        if (tok != '{' && tok != T_STR) {
            fail("expected an initializer list");
        }
        skip = newlabel();
        lab = newlabel();
        g_jump(skip);
        g_datastart();
        fprintf(outf, "L_%u:\n", lab);
        if (dunsized) {
            t = mkarr(t, initarray(t, 0, 0));
        } else {
            ginit(t, 0);
        }
        g_endbytes();
        g_dataend();
        g_label(skip);
        datasize += tbytes[t];
        g_addr(addvar(name, 0, t));
        g_push(TY_UINT);
        g_flush();
        segest += 8;
        fprintf(outf, "  LDA #<L_%u\n  STA MCAC\n  LDA #>L_%u\n  STA MCACH\n", lab, lab);
        g_copy(tbytes[t]);
        return;
    }
    wantreg = reg;
    v = addvar(name, 0, t);
    if (isagg(t)) {
        g_addr(v);
        g_push(TY_UINT);
        expr1();
        into(t);
        g_copy(tbytes[t]);
        return;
    }
    expr1();
    into(t);
    g_store(v);
    g_drop();
}

/* declaration reads `specifiers declarator [= init] {, declarator [= init]} ;`
 * inside a function. */
static void declaration(void)
{
    unsigned char base = typespec();
    unsigned char sc = sclass;
    unsigned char reg = sregister;
    char name[MAXNAME];
    char sname[4]; /* a static local's global: its number, in letters after a 0 */
    unsigned char t;
    unsigned lab = 0;
    unsigned char skip;
    unsigned char g;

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
        } else if (isfunc(t)) {
            declproto(name, t);
        } else if (sc == 2) {
            g = (unsigned char)addglobal(name, dunsized ? mkarr(t, 0) : t, 0);
            addalias(name, g);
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
            localinit(name, t, reg);
        } else {
            if (dunsized) {
                fail("array length required");
            }
            wantreg = reg;
            addvar(name, 0, t);
        }
        if (tok != ',') {
            break;
        }
        next();
    }
    expect(';');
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
    lleft[nloop] = 0;
}

/* mark writes the line of the source that the code after it is made from, as a
 * comment (mcc -g, ADR 0190). */
static void mark(unsigned line)
{
    if (marks && !dry) {
        fprintf(outf, ";@%u %s\n", line, ins[depth - 1].name);
    }
}

/* note writes what a debugger wants to know about a variable or a member, as a
 * comment (ADR 0191): ;@kind slot name type place. A type is a letter for each
 * step to its end: * for a pointer, [n] for an array, f for a function, and {n}
 * for the struct or union with that number. */
static void note(char kind, unsigned char slot, const char* name, unsigned char type, unsigned pos)
{
    if (!marks || name[0] == 0) {
        return;
    }
    fprintf(outf, ";@%c %u %s ", kind, slot, name);
    for (;;) {
        if (isptr(type)) {
            fputc('*', outf);
        } else if (isarr(type)) {
            fprintf(outf, "[%u]", TCOUNT(type));
        } else if (isfunc(type)) {
            fputc('f', outf);
        } else {
            break;
        }
        type = ttarget[type];
    }
    if (isagg(type)) {
        fprintf(outf, "{%u}", type);
    } else {
        fputc("icvualm"[type], outf);
    }
    fprintf(outf, " %u\n", pos);
}

/* noteagg writes the number, tag and size of a struct or union, 0 until it is
 * defined, and its members. */
static void noteagg(unsigned char t)
{
    unsigned char i;

    if (!marks) {
        return;
    }
    g_endbytes(); /* it may be in the middle of data */
    fprintf(outf, ";@s %u %s %u\n", t, TTAG(t), tbytes[t]);
    for (i = 0; i < nmem; ++i) {
        if (mowner[i] == t) {
            note('m', 0, MNAME(i), mtype[i], MOFF(i));
        }
    }
}

/* noteend tells that the variables from nvars on cannot be named any more. */
#define noteend() if (marks) fprintf(outf, ";@e %u\n", nvars)

/* endless says whether the test at hand is a constant other than 0. */
#define endless() (pend == PEND_CONST && pendv != 0 && !jlab)

/* block reads statements up to the closing brace; its names end there. first is
 * the first variable that no other in the block may be named like. */
static void block(unsigned char first)
{
    unsigned char saved = nvars;
    unsigned char sscope = scopestart;
    unsigned char stypes = ntypes;
    unsigned char stscope = typescope;
    unsigned char smem = nmem;
    unsigned char stds = ntypedefs;
    unsigned char stdscope = tdscope;
    unsigned char senums = nenums;
    unsigned char senscope = enumscope;

    scopestart = first;
    typescope = ntypes;
    tdscope = ntypedefs;
    enumscope = nenums;
    while (tok != '}') {
        if (tok == T_EOF) {
            fail("expected '}'");
        }
        statement();
    }
    unused(saved);
    nvars = saved;
    scopestart = sscope;
    ntypes = stypes;
    typescope = stscope;
    nmem = smem;
    ntypedefs = stds;
    tdscope = stdscope;
    nenums = senums;
    enumscope = senscope;
}

static void statement(void)
{
    unsigned a;
    unsigned b;
    unsigned c;
    unsigned char i;
    unsigned char v;
    unsigned line = errline; /* what is left to do after a statement in this one is of its line */

    deeper(NSTMT);
    if (curseg >= 0 && segest - funcest > FUNCMAX) { /* before segest can wrap round */
        fail2("function too large for an overlay: ", curfunc);
    }
    mark(line);
    unsupported();
    if (tok == T_ID && peek() == ':') {
        i = findlabel(tokname);
        if (ldef[i]) {
            fail2("duplicate label: ", tokname);
        }
        ldef[i] = 1;
        dead = 0;
        g_label(llab[i]);
        next();
        next();
    } else if (istype()) {
        declaration();
    } else if (tok == '{') {
        next();
        block(nvars);
        noteend();
        next();
    } else if (tok == T_RETURN) {
        next();
        if (tok != ';') {
            expr();
            if (isagg(currtype) || isagg(etype)) {
                into(currtype);
            } else {
                convert(etype, currtype);
            }
        }
        g_return(curfunc);
        dead = 1;
        expect(';');
    } else if (tok == T_IF) {
        next();
        expect('(');
        test();
        expect(')');
        a = newlabel();
        g_jumpfalse(a);
        statement();
        if (tok == T_ELSE) {
            v = dead;
            dead = 0;
            b = newlabel();
            mark(line);
            g_jump(b);
            g_label(a);
            next();
            statement();
            g_label(b);
            dead &= v;
        } else {
            g_label(a);
            dead = 0;
        }
    } else if (tok == T_WHILE) {
        next();
        expect('(');
        a = newlabel();
        b = newlabel();
        g_label(a);
        test();
        expect(')');
        v = endless();
        g_jumpfalse(b);
        pushloop(b, a, 1);
        statement();
        dead = v && !(lleft[nloop] & 1);
        --nloop;
        mark(line);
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
        mark(errline);
        expect(T_WHILE);
        expect('(');
        g_label(b);
        test();
        expect(')');
        expect(';');
        dead = (dead || endless()) && !lleft[nloop + 1];
        g_jumptrue(a);
        g_label(c);
    } else if (tok == T_FOR) {
        unsigned char saved = nvars;
        unsigned char sscope = scopestart;
        unsigned d;

        next();
        expect('(');
        scopestart = nvars;
        if (istype()) {
            declaration();
        } else if (tok == ';') {
            next();
        } else {
            expr();
            g_drop();
            expect(';');
        }
        a = newlabel(); /* test */
        b = newlabel(); /* step */
        c = newlabel(); /* body */
        d = newlabel(); /* end */
        g_label(a);
        v = 1;
        if (tok != ';') {
            test();
            v = endless();
            g_jumpfalse(d);
        }
        expect(';');
        g_jump(c);
        g_label(b);
        if (tok != ')') {
            expr();
            g_drop();
        }
        expect(')');
        g_jump(a);
        g_label(c);
        pushloop(d, b, 1);
        statement();
        dead = v && !(lleft[nloop] & 1);
        --nloop;
        mark(line);
        g_jump(b);
        g_label(d);
        unused(saved);
        nvars = saved;
        scopestart = sscope;
        noteend();
    } else if (tok == T_BREAK) {
        next();
        if (nloop == 0) {
            fail("break outside a loop or switch");
        }
        g_jump(lbrk[nloop - 1]);
        lleft[nloop] |= 1;
        dead = 1;
        expect(';');
    } else if (tok == T_CONTINUE) {
        next();
        for (i = nloop; i > 0 && !lloop[i - 1]; --i) {
        }
        if (i == 0) {
            fail("continue outside a loop");
        }
        g_jump(lcont[i - 1]);
        lleft[i] |= 2;
        dead = 1;
        expect(';');
    } else if (tok == T_GOTO) {
        next();
        if (tok != T_ID) {
            fail("expected a label");
        }
        g_jump(llab[findlabel(tokname)]);
        dead = 1;
        next();
        expect(';');
    } else if (tok == T_SWITCH) {
        unsigned char first = ncase;

        next();
        expect('(');
        expr();
        expect(')');
        if (nsw == MAXSW) {
            fail("switches nested too deeply");
        }
        v = addvar("", 0, TY_INT);
        g_store(v);
        g_drop();
        a = newlabel();
        b = newlabel();
        g_jump(a);
        swbase[nsw] = ncase;
        swhasdef[nsw] = 0;
        ++nsw;
        pushloop(b, 0, 0);
        statement();
        dead &= swhasdef[nsw - 1] && !lleft[nloop];
        --nloop;
        --nsw;
        mark(line);
        g_jump(b);
        g_label(a);
        g_load(v);
        g_cases(cval, clab, first, ncase, swhasdef[nsw] ? swdef[nsw] : b);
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
        dead = 0;
        ++ncase;
        expect(':');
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
        dead = 0;
        expect(':');
    } else if (tok == ';') {
        next();
    } else {
        if (tok == T_ID && strcmp(tokname, "exit") == 0) {
            dead = 1;
        }
        expr();
        g_drop();
        expect(';');
    }
    nested -= NSTMT;
}

/* function reads what follows the parameters of a function that returns rtype:
 * its body, or nothing when it is only declared. */
static void function(unsigned char rtype, const char* name)
{
    unsigned char i;
    unsigned line = errline;

    if (isarr(rtype) || isfunc(rtype)) {
        fail("a function cannot return that type");
    }
    if (tok != '{') {
        declfunc(name, pty, 0, rtype);
        return;
    }
    if (pty[0] & SIG_MORE) {
        fail("unsupported: variadic definition");
    }
    declfunc(name, pty, 1, rtype);
    next();
    strcpy(curfunc, name);
    currtype = rtype;
    g_funcstart(name);
    if (marks) {
        fputs(";@e 0\n", outf);
    }
    mark(line);
    for (i = 0; i < nvars; ++i) {
        if (vreg[i]) {
            note('q', i, VNAME(i), vtype[i], vreg[i]);
        } else {
            note('p', i, VNAME(i), vtype[i], 2 + curpbytes - vpos[i]);
        }
    }
    g_flush();
    segest += 5;
    fprintf(outf, "F_%s:\n  LDA #FS_%s\n  JSR EN_%s\n", name, name, name);
    dead = 0;
    block(0);
    if (!dead && tkind[rtype] != KIND_VOID && strcmp(name, "main") != 0) {
        warn(errline, "no return at the end of ", name);
    }
    for (i = 0; i < nlabs; ++i) {
        if (!ldef[i]) {
            fail2("undefined label: ", LNAME(i));
        }
    }
    mark(errline); /* of its last brace */
    next();
    g_epilogue(name, curlocals);
}

/* external reads one declaration at file scope. */
static void external(void)
{
    unsigned char base;
    unsigned char sc;
    unsigned char t;
    unsigned char i;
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
        dfunc = 0;
        fundecl = (unsigned char)(sc != 3);
        t = declarator(base, name);
        fundecl = 0;
        if (name[0] == 0) {
            fail("expected a name");
        }
        if (dfunc) {
            i = tok == '{';
            function(t, name);
            if (i) {
                return;
            }
        } else if (sc == 3) {
            addtypedef(name, t);
        } else {
            globaldef(name, t, (unsigned char)(sc == 2));
        }
        if (tok != ',') {
            break;
        }
        next();
    }
    expect(';');
}

static void program(void)
{
    unsigned char i;

    defint(TY_INT, KIND_INT, 2, 1);
    defint(TY_CHAR, KIND_INT, 1, 0);
    defint(TY_VOID, KIND_VOID, 0, 0);
    defint(TY_UINT, KIND_INT, 2, 0);
    defint(TY_SCHAR, KIND_INT, 1, 1);
    defint(TY_LONG, KIND_INT, 4, 1);
    defint(TY_ULONG, KIND_INT, 4, 0);
    ntypes = TY_FIXED;
    typescope = TY_FIXED;
    next();
    while (tok != T_EOF) {
        external();
    }
    for (i = 0; i < nglobs; ++i) {
        if (GDEFINED(i) == G_USED) {
            fail2("undefined: ", GNAME(i));
        }
    }
}
