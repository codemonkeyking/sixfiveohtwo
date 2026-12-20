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
#define NM_MACS  0x4300 /* 112 macros */
#define NM_FUNCS 0x4B00 /* 256 functions */
#define NM_PTYS  0x7300 /* 192 functions, 8 parameter types each, to 0x7900 */
#define NM_GLOBS 0x5B00 /* 192 globals, 32 bytes each, to 0x7300: bank 2 from $8000 holds an overlay (ADR 0091) */
#define MACORG   0x2000 /* the macro text, 4 KB, follows the string pool (bank.c) */
#define NM_TEXT  0x3000 /* ... and ends where the tables begin */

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

static char* DNAME(unsigned i)
{
    return nmget(NM_MACS + i * 16, 16);
}

static void SETDNAME(unsigned i, const char* s)
{
    nmput(NM_MACS + i * 16, s);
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
