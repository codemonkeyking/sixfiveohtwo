/* emit.c: writes the intermediate form (ir.c) for the parser.
 *
 * A constant is held back, so that the parser can work with it. */

static unsigned char dry; /* set while the operand of sizeof is parsed: nothing is written */

/* The value at hand is the constant kval, of type ktype: it is not written yet, or
 * it has been and a store left it at hand. */
#define K_HELD    1
#define K_WRITTEN 2
static unsigned char k;
static unsigned kval;
static unsigned char ktype;

static void wflush(void)
{
    if (irpos != 0) {
        fwrite(irbuf, 1, irpos, irf);
        irpos = 0;
    }
}

static void wb(unsigned char b)
{
    irbuf[irpos] = b;
    if (++irpos == IRBLOCK) {
        wflush();
    }
}

static void ww(unsigned v)
{
    wb((unsigned char)v);
    wb((unsigned char)(v >> 8));
}

static void ws(register const char* s)
{
    while (*s != 0) {
        wb((unsigned char)*s);
        ++s;
    }
}

static void wtext(const char* s)
{
    ws(s);
    wb(0);
}

/* wtype writes a type of types.c as one of ir.c. */
static void wtype(unsigned char t)
{
    if (t < TY_FIXED) {
        wb(t);
    } else if (isptr(t) || isfunc(t)) {
        wb(IR_POINTER);
    } else {
        wb(IR_BLOCK);
        ww(tbytes[t]);
    }
}

/* wvalue writes a value with as many bytes as its type has. */
static void wvalue(unsigned char t, unsigned long v)
{
    unsigned char n;

    wtype(t);
    for (n = (unsigned char)tbytes[t]; n != 0; --n) {
        wb((unsigned char)v);
        v >>= 8;
    }
}

/* e_op begins a record that takes or makes a value, and returns 0 when nothing is
 * to be written. */
static unsigned char e_op(unsigned char op)
{
    if (dry) {
        return 0;
    }
    if (k == K_HELD) {
        wb(IR_CONST);
        wvalue(ktype, kval);
    }
    k = 0;
    wb(op);
    return 1;
}

static void e_byte(unsigned char op, unsigned char b)
{
    if (e_op(op)) {
        wb(b);
    }
}

static void e_word(unsigned char op, unsigned v)
{
    if (e_op(op)) {
        ww(v);
    }
}

static void e_type(unsigned char op, unsigned char t)
{
    if (e_op(op)) {
        wtype(t);
    }
}

/* e_jump writes a test of the value of type t, and its label. */
static void e_jump(unsigned char op, unsigned char t, unsigned label)
{
    if (e_op(op)) {
        wtype(t);
        ww(label);
    }
}

static void e_const(unsigned char t, unsigned v)
{
    if (!dry) {
        k = K_HELD;
        kval = v;
        ktype = t;
    }
}

/* e_drop forgets the value at hand. */
static void e_drop(void)
{
    if (k == K_HELD) {
        k = 0;
    } else {
        e_op(IR_DROP);
    }
}

/* e_fold notes that the constant at hand is v now. When it has been written, the
 * caller writes the record that makes it so. */
#define e_fold(v) kval = (v)

static unsigned newlabel(void)
{
    static unsigned nlabels;

    return nlabels++;
}

/* The bytes of data and strings are gathered in rows. */
#define ROW 32
static unsigned char row[ROW];
static unsigned char rowlen;

static void e_rowend(void)
{
    unsigned char i;

    if (rowlen != 0) {
        wb(IR_BYTES);
        wb(rowlen);
        for (i = 0; i < rowlen; ++i) {
            wb(row[i]);
        }
        rowlen = 0;
    }
}

static void e_data(unsigned char b)
{
    row[rowlen] = b;
    if (++rowlen == ROW) {
        e_rowend();
    }
}

/* e_datum begins a record of data that is not bytes. */
static void e_datum(unsigned char op)
{
    e_rowend();
    wb(op);
}

/* g_pragma takes what follows #pragma (ADR 0131). */
static void g_pragma(const char* word)
{
    unsigned char paged = (unsigned char)(strcmp(word, "paged") == 0);

    if (paged || strcmp(word, "resident") == 0) {
        wb(IR_PRAGMA);
        wb((unsigned char)(2 - paged));
        ww(errline);
    }
}
