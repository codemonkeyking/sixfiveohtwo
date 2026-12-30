/* sym.c: the symbol table (ADR 0096).
 *
 * Labels and constants live in two aux banks, so the table takes no main
 * memory. Its 1024 chain heads are in the RAM under the ROM (ADR 0158). Bank 2 holds up to 8191 entries of 8 bytes:
 * next entry (2), name offset in bank 3 (2), value (2), the low 5 bits of the name's length (1) and
 * the high byte of the name's hash (1), which skips most name comparisons. The
 * length has three flags: WANTED while a name is used but not defined (ADR
 * 0164), KNOWN when it is defined, and LONGONE when an address used it above
 * its definition (ADR 0171).
 * Bank 3 holds the names, each with its NUL. An entry number of 0 means none. */

#define SYMBANK 2
#define NAMEBANK 3
#define NBUCKET 1024
#define MAXSYM 39 /* FSEG_ and the 31 characters of a C name, and some */
#define MAXENT 8191
#define WANTED 128
#define LONGONE 64
#define KNOWN 32

/* Stores to the RAM under the ROM always go there: initsym turns that on. Loads do
 * only between LCRDO and LCRDF, where nothing may be called. */
#define LCRDF (*(volatile unsigned char*)0x0808)
#define LCRDO (*(volatile unsigned char*)0x0809)
#define LCWRO (*(volatile unsigned char*)0x080B)
#define HEADS ((unsigned*)0xD000u)

static unsigned nent;
static unsigned namefill;
static unsigned char ebuf[8];
static unsigned symidx; /* the entry that symfind found or symput made */

static void initsym(void)
{
    LCWRO = 0;
    memset(HEADS, 0, NBUCKET * 2);
}

static unsigned head(unsigned b)
{
    unsigned idx;

    LCRDO = 0;
    idx = HEADS[b];
    LCRDF = 0;
    return idx;
}

static unsigned symhash(register const char* s)
{
    register unsigned h;

    h = 0;
    while (*s != 0) {
        h = h * 31 + (unsigned char)*s;
        ++s;
    }
    return h;
}

static void fetchent(unsigned idx)
{
    if (mm_fetch(ebuf, SYMBANK, idx * 8, 8) != 0) {
        die("cannot use aux bank 2", "");
    }
}

static void putent(unsigned idx)
{
    if (mm_stash(ebuf, SYMBANK, idx * 8, 8) != 0) {
        die("cannot use aux bank 2", "");
    }
}

/* symfind returns the entry number of name, or 0 when it is not defined. On
 * a hit ebuf holds the entry. */
static unsigned symfind(const char* name, unsigned char len, unsigned h)
{
    unsigned idx;
    char nb[MAXSYM + 1];

    idx = head(h & (NBUCKET - 1));
    while (idx != 0) {
        fetchent(idx);
        if ((ebuf[6] & 31) == (len & 31) && ebuf[7] == (unsigned char)(h >> 8)) {
            if (mm_fetch(nb, NAMEBANK, (unsigned)ebuf[2] | ((unsigned)ebuf[3] << 8), len + 1) != 0) {
                die("cannot use aux bank 3", "");
            }
            if (memcmp(nb, name, len + 1) == 0) {
                symidx = idx;
                return idx;
            }
        }
        idx = (unsigned)ebuf[0] | ((unsigned)ebuf[1] << 8);
    }
    ebuf[6] = 0;
    return 0;
}

/* symput defines name, whose value may not change after that. With WANTED or
 * LONGONE it only sets these flags, on a name that is not defined yet. */
static void symput(const char* name, unsigned v, unsigned char flags)
{
    unsigned char len;
    unsigned h;
    unsigned idx;
    unsigned b;

    if (strlen(name) > MAXSYM) {
        die("name too long: ", name);
    }
    len = (unsigned char)strlen(name);
    h = symhash(name);
    idx = symfind(name, len, h);
    if (idx != 0) {
        if (flags != KNOWN) {
            ebuf[6] |= flags;
        } else {
            if ((ebuf[6] & KNOWN) && (ebuf[4] != (unsigned char)v || ebuf[5] != (unsigned char)(v >> 8))) {
                die("defined twice: ", name);
            }
            ebuf[6] = (len & 31) | KNOWN | (ebuf[6] & LONGONE);
            ebuf[4] = (unsigned char)v;
            ebuf[5] = (unsigned char)(v >> 8);
        }
        putent(idx);
        return;
    }
    if (nent >= MAXENT) {
        die("too many symbols", "");
    }
    if (namefill > 65534 - len) {
        die("symbol names do not fit", "");
    }
    if (mm_stash(name, NAMEBANK, namefill, len + 1) != 0) {
        die("cannot use aux bank 3", "");
    }
    b = h & (NBUCKET - 1);
    ++nent;
    symidx = nent;
    idx = head(b);
    ebuf[0] = (unsigned char)idx;
    ebuf[1] = (unsigned char)(idx >> 8);
    ebuf[2] = (unsigned char)namefill;
    ebuf[3] = (unsigned char)(namefill >> 8);
    ebuf[4] = (unsigned char)v;
    ebuf[5] = (unsigned char)(v >> 8);
    ebuf[6] = (len & 31) | flags;
    ebuf[7] = (unsigned char)(h >> 8);
    putent(nent);
    HEADS[b] = nent;
    namefill += len + 1;
}

/* symget sets *v to the value of name and returns 1, or returns 0 when name is
 * not defined. ebuf[6] has its flags, or 0 if there is no such name. */
static int symget(const char* name, unsigned* v)
{
    unsigned idx;

    ebuf[6] = 0;
    if (strlen(name) > MAXSYM) {
        return 0;
    }
    idx = symfind(name, (unsigned char)strlen(name), symhash(name));
    if (idx == 0 || (ebuf[6] & KNOWN) == 0) {
        return 0;
    }
    *v = (unsigned)ebuf[4] | ((unsigned)ebuf[5] << 8);
    return 1;
}
