/* names.c: the compiler's name tables, kept in aux bank 2 beside the macro
 * text (ADR 0090), so main memory holds only the numbers that go with them.
 * Each table is a row of slots at a fixed bank offset, 16 bytes a name (32
 * for globals, whose static locals are named function_name). A name comes
 * back into one of four buffers that are reused in turn, so a few may be in
 * use at once, as in strcmp(VNAME(i), name). */

#define NMBANK   2
#define NM_VARS  0x3000 /* 32 locals and parameters */
#define NM_TAGS  0x3200 /* 64 struct and union tags */
#define NM_MEMS  0x3600 /* 96 members */
#define NM_ENUMS 0x3C00 /* 64 enum constants */
#define NM_TDEFS 0x4000 /* 32 typedef names */
#define NM_LABS  0x4200 /* 16 goto labels */
#define NM_FUNCS 0x4B00 /* 256 functions */
#define NM_PTYS  0x4300 /* 250 functions, 8 parameter types each, to 0x4AD0 (the room the macro names had) */
#define NM_GLOBS 0x5B00 /* 250 globals, 32 bytes each, to 0x7A40: bank 2 from $8000 holds an overlay (ADR 0091) */

#define NM_GOFF  0x7A40 /* 250 globals, 2 bytes each, to 0x7C34: 1 + the offset after MCEND of a zeroed global, else 0 */
#define NM_EVAL  0x7C40 /* 64 enum constants, 4 bytes each, to 0x7D40 */
#define NM_MOFF  0x7D40 /* 96 members, 2 bytes each, to 0x7E00: the offset of a member */

static char nmbuf[4][2 * MAXNAME];
static unsigned char nmnext;

static void nmput(unsigned at, const char* name)
{
    if (mm_stash(name, NMBANK, at, strlen(name) + 1) != 0) {
        fail("cannot use aux bank 2");
    }
}

static char* nmget(unsigned at, unsigned char size)
{
    char* b = nmbuf[nmnext];

    nmnext = (unsigned char)((nmnext + 1) & 3);
    if (mm_fetch(b, NMBANK, at, size) != 0) {
        fail("cannot use aux bank 2");
    }
    return b;
}

static char* VNAME(unsigned i)
{
    return nmget(NM_VARS + i * 16, 16);
}

static void SETVNAME(unsigned i, const char* s)
{
    nmput(NM_VARS + i * 16, s);
}

static char* TTAG(unsigned i)
{
    return nmget(NM_TAGS + i * 16, 16);
}

static void SETTTAG(unsigned i, const char* s)
{
    nmput(NM_TAGS + i * 16, s);
}

static char* MNAME(unsigned i)
{
    return nmget(NM_MEMS + i * 16, 16);
}

static void SETMNAME(unsigned i, const char* s)
{
    nmput(NM_MEMS + i * 16, s);
}

static char* ENAME(unsigned i)
{
    return nmget(NM_ENUMS + i * 16, 16);
}

static void SETENAME(unsigned i, const char* s)
{
    nmput(NM_ENUMS + i * 16, s);
}

static char* TDNAME(unsigned i)
{
    return nmget(NM_TDEFS + i * 16, 16);
}

static void SETTDNAME(unsigned i, const char* s)
{
    nmput(NM_TDEFS + i * 16, s);
}

static char* LNAME(unsigned i)
{
    return nmget(NM_LABS + i * 16, 16);
}

static void SETLNAME(unsigned i, const char* s)
{
    nmput(NM_LABS + i * 16, s);
}

static char* FNAME(unsigned i)
{
    return nmget(NM_FUNCS + i * 16, 16);
}

static void SETFNAME(unsigned i, const char* s)
{
    nmput(NM_FUNCS + i * 16, s);
}

static char* GNAME(unsigned i)
{
    return nmget(NM_GLOBS + i * 32, 32);
}

static void SETGNAME(unsigned i, const char* s)
{
    nmput(NM_GLOBS + i * 32, s);
}

/* Two numbers a name keeps are in the bank as well, so mcc fits below the
 * resident shell (ADR 0110). */
static unsigned GOFF(unsigned i)
{
    unsigned v;

    if (mm_fetch(&v, NMBANK, NM_GOFF + i * 2, 2) != 0) {
        fail("cannot use aux bank 2");
    }
    return v;
}

static void SETGOFF(unsigned i, unsigned v)
{
    if (mm_stash(&v, NMBANK, NM_GOFF + i * 2, 2) != 0) {
        fail("cannot use aux bank 2");
    }
}

static long EVALUE(unsigned i)
{
    long v;

    if (mm_fetch(&v, NMBANK, NM_EVAL + i * 4, 4) != 0) {
        fail("cannot use aux bank 2");
    }
    return v;
}

static void SETEVALUE(unsigned i, long v)
{
    if (mm_stash(&v, NMBANK, NM_EVAL + i * 4, 4) != 0) {
        fail("cannot use aux bank 2");
    }
}

static unsigned MOFF(unsigned i)
{
    unsigned v;

    if (mm_fetch(&v, NMBANK, NM_MOFF + i * 2, 2) != 0) {
        fail("cannot use aux bank 2");
    }
    return v;
}

static void SETMOFF(unsigned i, unsigned v)
{
    if (mm_stash(&v, NMBANK, NM_MOFF + i * 2, 2) != 0) {
        fail("cannot use aux bank 2");
    }
}
