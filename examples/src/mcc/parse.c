/* parse.c: recursive descent over the mini-C subset, emitting as it goes
 * (ADR 0086-0089). File scope: functions, variables, typedefs, structs and
 * enums. Statements: expression, declaration, if/else, while, do, for,
 * switch, break, continue, goto, return, block, empty. Expressions, loosest
 * first: comma, assignment (= and the compound forms), ?:, ||, &&, | ^ &,
 * == !=, < <= > >=, << >>, + -, * / %, unary - + ! ~ * & ++ -- sizeof and
 * casts, postfix [] . -> ++ --, calls, names, and literals.
 *
 * A name, *e, e[i], e.m or e->m leaves a place at hand (lvk). rvalue() loads
 * it; assignment and ++/-- store to it. What is written is the intermediate form
 * (ir.c). */

static unsigned char etype;    /* the type of the expression just parsed */
static unsigned char lvk;      /* the place at hand: 0 none, 1 the variable lvv, 2 another */
static unsigned char lvv;
static unsigned char sclass;   /* the storage class a declaration gave: 0, 1 static, 2 extern, 3 typedef */
static unsigned char sregister; /* it said register */
static unsigned char dunsized; /* the declarator had an empty first [] */
static unsigned char currtype; /* the return type of the function being compiled */
static unsigned char fundecl;  /* the declarator to come may declare a function */
static unsigned char dfunc;    /* it did, and its parameters are variables now */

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
#if ALIGNMENT > 1
    if (iseven(t)) {
        tbytes[t] = EVEN(tbytes[t]); /* for the next one in an array */
    }
#endif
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
                scopestart = 0;
                nlabs = 0;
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
    if (lvk != 0) {
        if (isarr(etype)) {
            etype = mkptr(ttarget[etype]);
        } else if (isfunc(etype)) {
            etype = mkptr(etype);
        } else if (!isagg(etype)) {
            e_type(IR_LOAD, etype);
        }
    }
    lvk = 0;
}

/* convert turns the value at hand of type from into type to. */
static void convert(unsigned char from, unsigned char to)
{
    unsigned char was = k;

    if (tkind[to] == KIND_VOID || isagg(to) || isarr(to)
        || (tbytes[to] == tbytes[from] && isptr(to) == isptr(from) && (tbytes[to] != 1 || tflag[to] == tflag[from]))) {
        return;
    }
    if (was && !islong(to)) {
        e_fold((unsigned)ccast(to, (long)kval));
        ktype = to;
        if (was == K_HELD) {
            return;
        }
    }
    if (e_op(IR_CONVERT)) {
        wtype(from);
        wtype(to);
        k = islong(to) ? 0 : was;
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
    if (!dry && k && !islong(etype)) {
        fits((unsigned char)tbytes[t], tflag[etype] || kval >= 0xFF80u ? (long)(int)kval : (long)kval);
    }
    convert(etype, t);
}

/* wbinary writes a binary operator, whose left side has been pushed. */
static void wbinary(unsigned char op, int t, unsigned char lt, unsigned char rt)
{
    if (e_op(op)) {
        wb(opof(t));
        wtype(lt);
        wtype(rt);
    }
}

/* pstep is the size of the steps in which the operator t at level lv counts when one
 * side is a pointer, or else 0. */
static unsigned pstep(unsigned char lv, int t, unsigned char lt, unsigned char rt)
{
    if (lv != 2 || !(isptr(lt) || isptr(rt))) {
        return 0;
    }
    if (t == '+' && isptr(lt) && isptr(rt)) {
        fail("cannot add two pointers");
    }
    if (t == '-' && !isptr(lt)) {
        fail("cannot subtract a pointer from an integer");
    }
    return pointee(isptr(lt) ? lt : rt);
}

/* bintype is the type of what a binary operator gives. */
static unsigned char bintype(unsigned char lv, unsigned char lt, unsigned char rt)
{
    if (lv == 4 || lv == 5) {
        return TY_INT;
    }
    if (lv == 2 && (isptr(lt) || isptr(rt))) {
        return isptr(lt) ? isptr(rt) ? TY_INT : lt : rt;
    }
    return lv == 3 ? promote(lt) : usual(lt, rt);
}

/* binop writes the operator between the pushed left operand (type lt) and the
 * value at hand (type rt), and returns the type of the result. */
static unsigned char binop(unsigned char lv, int t, unsigned char lt, unsigned char rt)
{
    unsigned step = pstep(lv, t, lt, rt);

    wbinary(step ? IR_WITHPTR : IR_BINARY, t, lt, rt);
    if (step && !dry) {
        ww(step);
    }
    return bintype(lv, lt, rt);
}

/* constop is binop for a left side that is the constant left and was not
 * pushed; the right side is at hand. With a constant there too it is worked out
 * here. */
static unsigned char constop(unsigned char lv, int t, unsigned char lt, unsigned left)
{
    unsigned char rt = etype;
    unsigned char ct = bintype(lv, lt, rt);
    unsigned v;

    if (k && tkind[rt] == KIND_INT && !islong(rt) && (lv != 1 || kval != 0)) {
        ct = lv == 3 ? promote(lt) : usual(lt, rt);
        v = (unsigned)cop(t, ccast(ct, left), ccast(lv == 3 ? TY_INT : ct, kval));
        ct = bintype(lv, lt, rt);
        e_drop();
        e_const(ct, v);
        return ct;
    }
    if (isptr(rt) && lv == 2) {
        e_type(IR_PUSH, rt);
        e_const(lt, left);
        return binop(lv, t == '-' ? t : '+', t == '-' ? lt : rt, t == '-' ? rt : lt);
    }
    wbinary(IR_KBINARY, t, lt, rt);
    ww(left);
    return ct;
}

/* e_store stores the value at hand to the place set aside. A constant stays one. */
static void e_store(unsigned char t)
{
    unsigned char was = k;

    e_type(IR_STORE, t);
    if (was && !dry && tbytes[t] <= 2 && !isagg(t)) {
        k = K_WRITTEN;
    }
}

/* ---- expressions ---- */

/* args reads the arguments of a call to a function that is called as sig says,
 * after the '('. */
static void args(const unsigned char* sig, const char* name)
{
    unsigned char n = 0;
    unsigned char np = (unsigned char)(sig[0] & 15);
    unsigned char pt;

    deeper(NARGS);
    e_op(IR_ARGS);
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
            e_type(IR_ARG, pt);
            if (++n > 100) {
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
    args(sig, name);
    e_byte(IR_CALL, (unsigned char)f);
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
    e_type(IR_PUSH, etype);
    args(sig, "a pointer");
    e_op(IR_CALLPTR);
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
            if (e_op(IR_CONST)) {
                wvalue(toktype, tokl);
            }
        } else {
            e_const(toktype, tokval);
        }
        etype = toktype;
        next();
    } else if (tok == T_STR) {
        e_word(IR_STRING, tokval);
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
            e_byte(IR_GPLACE, (unsigned char)g);
            lvk = 2;
            etype = GTYPE(g);
        } else if (v >= 0) {
            etype = vtype[v];
            e_byte(IR_VPLACE, (unsigned char)v);
            lvk = 1;
            lvv = (unsigned char)v;
        } else if ((g = findenum(name)) >= 0) {
            e_const(TY_INT, (unsigned)EVALUE(g));
            etype = TY_INT;
        } else if (tok == '(') {
            call(name);
        } else if ((g = findfunc(name)) >= 0) {
            e_byte(IR_FPLACE, (unsigned char)g);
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

/* incdec applies ++ or -- to the place at hand and leaves the new value, or with
 * post the old one. */
static void incdec(int op, unsigned char post)
{
    unsigned step;

    if (lvk == 0 || isarr(etype) || isagg(etype) || isfunc(etype)) {
        fail("invalid assignment");
    }
    step = isptr(etype) ? pointee(etype) : 1;
    if (e_op(IR_COUNT)) {
        wtype(etype);
        ww(op == T_INC ? step : -step);
        wb(post);
    }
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
    e_const(TY_INT, tbytes[t]);
    etype = TY_INT;
}

/* postfix handles e[i], e.m, e->m, e++ and e--. */
static void postfix(void)
{
    unsigned char t;
    unsigned bound;
    unsigned size;
    int op;
    int m;

    for (;;) {
        if (tok == '[') {
            bound = isarr(etype) ? tbytes[etype] : 0;
            rvalue();
            t = etype;
            e_op(IR_INDEX);
            next();
            expr();
            expect(']');
            size = pointee(t);
            if (e_op(IR_ELEM)) {
                wtype(etype);
                ww(size);
                ww(bound);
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
                    e_byte(IR_TEMP, addvar("", 0, t));
                }
            }
            m = findmember(t, tokname);
            if (m < 0) {
                fail2("no such member: ", tokname);
            }
            next();
            size = MOFF(m);
            if (k == K_HELD) {
                e_fold(kval + size);
            } else if (size != 0) {
                e_word(IR_OFFSET, size);
            }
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
    unsigned char was;

    if (op == '-' || op == '!' || op == '~' || op == '+') {
        next();
        unary();
        rvalue();
        was = k;
        if (op == '!') {
            if (was) {
                e_fold(kval == 0);
            }
        } else if (op != '+') {
            if (was) {
                e_fold(op == '-' ? -kval : ~kval);
            }
        }
        if (op != '+' && was != K_HELD) {
            e_type(op == '!' ? IR_NOT : op == '-' ? IR_NEGATE : IR_INVERT, etype);
            k = was;
        }
        etype = op == '!' ? TY_INT : promote(etype);
        ktype = etype;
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
            if (vreg[lvv] && !dry) {
                fail2("address of register variable: ", VNAME(lvv));
            }
            e_op(IR_ADDRESS);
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
        if (!dry && k && tkind[lt] == KIND_INT && !islong(lt)) {
            left = kval;
            e_drop();
            level((unsigned char)(at - 1));
            rvalue();
            etype = constop(at, t, lt, left);
            continue;
        }
        e_type(IR_PUSH, lt);
        level((unsigned char)(at - 1));
        rvalue();
        etype = binop(at, t, lt, etype);
    }
    nested -= NLEVEL;
}

/* && and || skip the right side by way of a label. */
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
        e_jump(IR_ANDALSO, etype, f);
        next();
        level(8);
        rvalue();
    }
    e_jump(IR_JOIN, etype, f);
    if (!dry) {
        wb(0);
    }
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
        e_jump(IR_ORELSE, etype, t);
        next();
        land();
        rvalue();
    }
    e_jump(IR_JOIN, etype, t);
    if (!dry) {
        wb(1);
    }
    etype = TY_INT;
}

/* The type of the second arm is not known when the first is written, so the
 * record at the end tells both. */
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
    rvalue();
    f = newlabel();
    e = newlabel();
    e_jump(IR_IF, etype, f);
    next();
    expr();
    expect(':');
    t = etype;
    if (e_op(IR_ELSE)) {
        ww(e);
        ww(f);
    }
    cond();
    rvalue();
    u = etype;
    if (isint(t) && isint(u)) {
        etype = usual(t, u);
    } else if (isptr(t) && (isint(u) || tkind[ttarget[t]] == KIND_VOID)) {
        etype = t;
    }
    if (e_op(IR_CHOICE)) {
        wtype(t);
        wtype(u);
        wtype(isint(t) && isint(u) ? etype : TY_VOID);
        ww(e);
    }
}

/* The compound assignments, in the order of T_PLUSEQ: the level and the
 * operator token of each. */
static const unsigned char coplv[] = {2, 2, 1, 1, 1, 6, 8, 7, 3, 3};
static const char coptok[] = "+-*/%&|^";

/* assign handles = and the compound forms, right to left. */
static void assign(void)
{
    unsigned char t;
    unsigned char lv;
    unsigned step;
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
    t = etype;
    next();
    e_type(IR_ASIDE, t);
    if (op == '=') {
        assign();
        rvalue();
        into(t);
        e_store(t);
    } else {
        e_type(IR_FETCH, t);
        assign();
        rvalue();
        if (op - T_PLUSEQ < 8) {
            ot = coptok[op - T_PLUSEQ];
        } else if (op == T_SHLEQ) {
            ot = T_SHL;
        } else {
            ot = T_SHR;
        }
        lv = coplv[op - T_PLUSEQ];
        step = pstep(lv, ot, t, etype);
        wbinary(IR_ASSIGN, ot, t, etype);
        if (!dry) {
            ww(step);
        }
    }
    etype = t;
    lvk = 0;
}

static void commaexpr(void)
{
    deeper(NEXPR);
    assign();
    while (tok == ',') {
        rvalue();
        e_drop();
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

static void epad(unsigned n)
{
    if (n > 0) {
        e_datum(IR_ZEROS);
        ww(n);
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
            e_data(buf[0]);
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

    SETGDEFINED(g, GDEFINED(g) | G_USED);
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
    e_datum(IR_ATGLOB);
    wb((unsigned char)g);
    ww(off);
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
        epad((TCOUNT(t) - n) * tbytes[ttarget[t]]);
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
            epad(MOFF(m) - wrote);
            ginit(mtype[m], 1);
            wrote = MOFF(m) + tbytes[mtype[m]];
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
        e_datum(IR_ATSTR);
        ww(tokval);
        next();
    } else {
        if (tok == '&' && isptr(t)) {
            next();
            amp = 1;
        }
        if (tok == T_ID && isptr(t) && (g = findglobal(tokname)) >= 0 && (amp || isarr(GTYPE(g)) || isagg(GTYPE(g)))) {
            gplace(g, amp);
        } else if (tok == T_ID && isptr(t) && (g = findfunc(tokname)) >= 0) {
            e_datum(IR_ATFUNC);
            wb((unsigned char)g);
            next();
        } else {
            v = amp ? caddr() : cexpr();
            fits(tbytes[t], v);
            if (tbytes[t] == 1) {
                e_data((unsigned char)v);
            } else {
                e_datum(IR_VALUE);
                wvalue(t, (unsigned long)v);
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
 * '='. A zeroed global gets its place at the end. */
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
        wb(IR_GDATA);
        wtext(name);
        if (dunsized) {
            n = initarray(t, 0, 0);
            t = mkarr(t, n);
        } else {
            ginit(t, 0);
        }
        e_datum(IR_DATAEND);
        addglobal(name, t, G_INIT);
        datasize += tbytes[t];
    } else {
        if (dunsized) {
            fail("array length required");
        }
        addglobal(name, t, (unsigned char)(extrn ? 0 : G_ZERO));
    }
    if (datasize > MAXDATA) {
        fail("program too large");
    }
}

/* localinit reads the initializer of a local and defines it. The values of an
 * array or struct are data, which is copied. */
static void localinit(const char* name, unsigned char t, unsigned char reg)
{
    unsigned char v;
    unsigned lab;

    if (dunsized || isarr(t) || (isagg(t) && tok == '{')) {
        if (tok != '{' && tok != T_STR) {
            fail("expected an initializer list");
        }
        lab = newlabel();
        wb(IR_LDATA);
        ww(lab);
        if (dunsized) {
            t = mkarr(t, initarray(t, 0, 0));
        } else {
            ginit(t, 0);
        }
        e_datum(IR_DATAEND);
        datasize += tbytes[t];
        wantreg = reg;
        e_byte(IR_VPLACE, addvar(name, 0, t));
        e_type(IR_ASIDE, t);
        e_word(IR_DPLACE, lab);
        e_type(IR_STORE, t);
        return;
    }
    wantreg = reg;
    v = addvar(name, 0, t);
    if (isagg(t)) {
        e_byte(IR_VPLACE, v);
        e_type(IR_ASIDE, t);
        expr1();
        into(t);
        e_type(IR_STORE, t);
        return;
    }
    expr1();
    into(t);
    e_byte(IR_SETVAR, v);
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
            globaldef(sname, t, 0);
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

/* mark writes the line of the source that the code after it is made from, and
 * the file when that is another. */
static void mark(unsigned line)
{
    static char file[MAXPATH];

    if (!dry) {
        if (strcmp(file, ins[depth - 1].name) != 0) {
            strcpy(file, ins[depth - 1].name);
            wb(IR_FILE);
            wtext(file);
        }
        wb(IR_LINE);
        ww(line);
    }
}

/* wnumber writes a number as text. */
static void wnumber(unsigned v)
{
    char s[6];

    sprintf(s, "%u", v);
    ws(s);
}

/* notetype writes a name and its type for a debugger, or nothing without -g or for
 * what has no name. A type is a letter for each step to its end: * for a pointer,
 * [n] for an array, f for a function, and {n} for the struct or union with that
 * number (ADR 0191). */
static void notetype(const char* name, unsigned char type)
{
    if (!marks || name[0] == 0) {
        return;
    }
    ws(name);
    wb(' ');
    for (;;) {
        if (isptr(type)) {
            wb('*');
        } else if (isarr(type)) {
            wb('[');
            wnumber(TCOUNT(type));
            wb(']');
        } else if (isfunc(type)) {
            wb('f');
        } else {
            break;
        }
        type = ttarget[type];
    }
    if (isagg(type)) {
        wb('{');
        wnumber(type);
        wb('}');
    } else {
        wb((unsigned char)"icvualm"[type]);
    }
}

/* note writes a comment about a name that has no place in a frame: its kind, a
 * slot, name, type, and a number. */
static void note(char kind, unsigned char slot, const char* name, unsigned char type, unsigned pos)
{
    if (!marks || name[0] == 0) {
        return;
    }
    wb(IR_NOTE);
    wb((unsigned char)kind);
    wb(' ');
    wnumber(slot);
    wb(' ');
    notetype(name, type);
    wb(' ');
    wnumber(pos);
    wb(0);
}

/* noteagg writes the number, tag and size of a struct or union, 0 until it is
 * defined, and its members. */
static void noteagg(unsigned char t)
{
    unsigned char i;

    if (!marks) {
        return;
    }
    e_rowend(); /* it may be in the middle of data */
    wb(IR_NOTE);
    ws("s ");
    wnumber(t);
    wb(' ');
    ws(TTAG(t));
    wb(' ');
    wnumber(tbytes[t]);
    wb(0);
    for (i = 0; i < nmem; ++i) {
        if (mowner[i] == t) {
            note('m', 0, MNAME(i), mtype[i], MOFF(i));
        }
    }
}

/* scope tells that the variables from nvars on have ended. */
static void scope(void)
{
    wb(IR_SCOPE);
    wb(nvars);
}

/* endless says whether the test at hand is a constant other than 0. */
#define endless() (k && kval != 0)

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

/* forloop and switching read these statements for statement, which would be too large
 * with them. */
static void forloop(unsigned line)
{
    unsigned a;
    unsigned b;
    unsigned c;
    unsigned char v;
    unsigned char saved = nvars;
    unsigned char sscope = scopestart;
    unsigned d;

    deeper(2);
    next();
    expect('(');
    scopestart = nvars;
    if (istype()) {
        declaration();
    } else if (tok == ';') {
        next();
    } else {
        expr();
        e_drop();
        expect(';');
    }
    a = newlabel(); /* test */
    b = newlabel(); /* step */
    c = newlabel(); /* body */
    d = newlabel(); /* end */
    e_word(IR_LABEL, a);
    v = 1;
    if (tok != ';') {
        expr();
        v = endless();
        e_jump(IR_JFALSE, etype, d);
    }
    expect(';');
    e_word(IR_JUMP, c);
    e_word(IR_LABEL, b);
    if (tok != ')') {
        expr();
        e_drop();
    }
    expect(')');
    e_word(IR_JUMP, a);
    e_word(IR_LABEL, c);
    pushloop(d, b, 1);
    statement();
    dead = v && !(lleft[nloop] & 1);
    --nloop;
    mark(line);
    e_word(IR_JUMP, b);
    e_word(IR_LABEL, d);
    unused(saved);
    nvars = saved;
    scopestart = sscope;
    scope();
    nested -= 2;
}

static void switching(unsigned line)
{
    unsigned a;
    unsigned b;
    unsigned char i;
    unsigned char v;
    unsigned char first = ncase;

    deeper(2);
    next();
    expect('(');
    expr();
    expect(')');
    if (nsw == MAXSW) {
        fail("switches nested too deeply");
    }
    v = addvar("", 0, TY_INT);
    convert(etype, TY_INT);
    e_byte(IR_SETVAR, v);
    a = newlabel();
    b = newlabel();
    e_word(IR_JUMP, a);
    swbase[nsw] = ncase;
    swhasdef[nsw] = 0;
    ++nsw;
    pushloop(b, 0, 0);
    statement();
    dead &= swhasdef[nsw - 1] && !lleft[nloop];
    --nloop;
    --nsw;
    mark(line);
    e_word(IR_JUMP, b);
    e_word(IR_LABEL, a);
    e_byte(IR_VPLACE, v);
    e_type(IR_LOAD, TY_INT);
    e_word(IR_CASES, swhasdef[nsw] ? swdef[nsw] : b);
    wb((unsigned char)(ncase - first));
    for (i = first; i < ncase; ++i) {
        ww(cval[i]);
        ww(clab[i]);
    }
    e_word(IR_LABEL, b);
    ncase = first;
    nested -= 2;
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
    mark(line);
    unsupported();
    if (tok == T_ID && peek() == ':') {
        i = findlabel(tokname);
        if (ldef[i]) {
            fail2("duplicate label: ", tokname);
        }
        ldef[i] = 1;
        dead = 0;
        e_word(IR_LABEL, llab[i]);
        next();
        next();
    } else if (istype()) {
        declaration();
    } else if (tok == '{') {
        next();
        block(nvars);
        scope();
        next();
    } else if (tok == T_RETURN) {
        next();
        i = TY_VOID;
        if (tok != ';') {
            expr();
            if (isagg(currtype) || isagg(etype)) {
                into(currtype);
            } else {
                convert(etype, currtype);
            }
            i = currtype;
        }
        e_type(IR_RETURN, i);
        dead = 1;
        expect(';');
    } else if (tok == T_IF) {
        next();
        expect('(');
        expr();
        expect(')');
        a = newlabel();
        e_jump(IR_JFALSE, etype, a);
        statement();
        if (tok == T_ELSE) {
            v = dead;
            dead = 0;
            b = newlabel();
            mark(line);
            e_word(IR_JUMP, b);
            e_word(IR_LABEL, a);
            next();
            statement();
            e_word(IR_LABEL, b);
            dead &= v;
        } else {
            e_word(IR_LABEL, a);
            dead = 0;
        }
    } else if (tok == T_WHILE) {
        next();
        expect('(');
        a = newlabel();
        b = newlabel();
        e_word(IR_LABEL, a);
        expr();
        expect(')');
        v = endless();
        e_jump(IR_JFALSE, etype, b);
        pushloop(b, a, 1);
        statement();
        dead = v && !(lleft[nloop] & 1);
        --nloop;
        mark(line);
        e_word(IR_JUMP, a);
        e_word(IR_LABEL, b);
    } else if (tok == T_DO) {
        next();
        a = newlabel();
        b = newlabel();
        c = newlabel();
        e_word(IR_LABEL, a);
        pushloop(c, b, 1);
        statement();
        --nloop;
        mark(errline);
        expect(T_WHILE);
        expect('(');
        e_word(IR_LABEL, b);
        expr();
        expect(')');
        expect(';');
        dead = (dead || endless()) && !lleft[nloop + 1];
        e_jump(IR_JTRUE, etype, a);
        e_word(IR_LABEL, c);
    } else if (tok == T_FOR) {
        forloop(line);
    } else if (tok == T_BREAK) {
        next();
        if (nloop == 0) {
            fail("break outside a loop or switch");
        }
        e_word(IR_JUMP, lbrk[nloop - 1]);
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
        e_word(IR_JUMP, lcont[i - 1]);
        lleft[i] |= 2;
        dead = 1;
        expect(';');
    } else if (tok == T_GOTO) {
        next();
        if (tok != T_ID) {
            fail("expected a label");
        }
        e_word(IR_JUMP, llab[findlabel(tokname)]);
        dead = 1;
        next();
        expect(';');
    } else if (tok == T_SWITCH) {
        switching(line);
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
        e_word(IR_LABEL, clab[ncase]);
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
        e_word(IR_LABEL, swdef[nsw - 1]);
        dead = 0;
        expect(':');
    } else if (tok == ';') {
        next();
    } else {
        if (tok == T_ID && strcmp(tokname, "exit") == 0) {
            dead = 1;
        }
        expr();
        e_drop();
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
    wb(IR_BEGIN);
    wb((unsigned char)findfunc(name));
    mark(line);
    for (i = 0; i < nvars; ++i) {
        wvar(IR_PARAM, i);
    }
    wb(IR_BODY);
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
    wb(IR_FINISH);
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
