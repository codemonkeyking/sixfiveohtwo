/* names.c: the compiler's name tables, kept in aux bank 2 behind the strings
 * (ADR 0090), so main memory holds only the numbers that go with them. The names
 * of functions and most about globals is in the RAM under the ROM (ADR 0158).
 * Each table is a row of slots at a fixed bank offset, MAXNAME bytes a name. A
 * static local's global is named by its number, which no C name can be. A name comes
 * back into one of four buffers that are reused in turn, so a few may be in
 * use at once, as in strcmp(VNAME(i), name). */

#define NM_VARS  0x2000 /* 32 locals and parameters */
#define NM_MEMS  0x2400 /* 96 members */
#define NM_ENUMS 0x3000 /* 64 enum constants */
#define NM_TDEFS 0x3800 /* 32 typedef names */
#define NM_LABS  0x3C00 /* 16 goto labels */
#define NM_TAGS  0x3E00 /* a tag for each of 160 types */
#define NM_GLOBS 0x5200 /* 254 globals, to 0x71C0 */

#define NM_TCNT  0x7220 /* 160 types, 2 bytes each, to 0x7360: the length of an array */
#define NM_FTYS  0x7360 /* 160 types, 10 bytes each, to 0x79A0: how a function type is called */
#define NM_EVAL  0x7C40 /* 64 enum constants, 4 bytes each, to 0x7D40 */
#define NM_MOFF  0x7D40 /* 96 members, 2 bytes each, to 0x7E00: the offset of a member */

/* The RAM under the ROM, 0xD000 to 0xFFFF. Stores always go there: main turns
 * that on. Loads do so only between LCRDO and LCRDF, where nothing may be
 * called, because the kernal is gone. */
#define LCRDF   (*(volatile unsigned char*)0x0808)
#define LCRDO   (*(volatile unsigned char*)0x0809)
#define LCWRO   (*(volatile unsigned char*)0x080B)
#define MMMAIN  (*(volatile unsigned*)0x0880)
#define MMLEN   (*(volatile unsigned*)0x0885)
#define MMCMD   (*(volatile unsigned char*)0x0887)
#define MMDST   (*(volatile unsigned*)0x0889)
#define MMMAINM 5

#define HI_FNAMES 0xD000u /* 254 functions */
#define HI_PTYS   0xEFC0u /* 254 functions, 9 parameter types each */
#define HI_FSIG   0xF8AEu /* a byte for each function: see sym.c */
#define HI_FRTYPE 0xF9ACu
#define HI_GTYPE  0xFAAAu /* the type of each global */
#define HI_GDEF   0xFBA8u /* 1 for a global that is defined */
#define HI_GOFF   0xFCA6u /* 2 bytes each, to 0xFEA2: 1 + the offset after MCEND of a zeroed global, else 0 */

static void hiput(const void* from, unsigned at, unsigned len)
{
    MMMAIN = (unsigned)from;
    MMDST = at;
    MMLEN = len;
    MMCMD = MMMAINM;
}

static void higet(void* to, unsigned at, unsigned len)
{
    MMMAIN = at;
    MMDST = (unsigned)to;
    MMLEN = len;
    LCRDO = 0;
    MMCMD = MMMAINM;
    LCRDF = 0;
}

static unsigned char hibyte(unsigned at)
{
    unsigned char c;

    LCRDO = 0;
    c = *(volatile unsigned char*)at;
    LCRDF = 0;
    return c;
}

#define SETHIBYTE(at, v) (*(volatile unsigned char*)(at) = (v))

static char nmbuf[4][MAXNAME];
static unsigned char nmnext;

static void nmput(unsigned at, const char* name)
{
    bankput(name, at, strlen(name) + 1);
}

static char* nmslot(void)
{
    nmnext = (unsigned char)((nmnext + 1) & 3);
    return nmbuf[nmnext];
}

static char* nmget(unsigned at)
{
    char* b = nmslot();

    bankget(b, at, MAXNAME);
    return b;
}

static char* higetname(unsigned at)
{
    char* b = nmslot();

    higet(b, at, MAXNAME);
    return b;
}

/* hash is a byte that differs for most names. Those of functions, globals and
 * variables are kept in main memory, so that a search copies few names. */
static unsigned char hash(const char* s)
{
    unsigned char h = 0;

    while (*s != 0) {
        h = (unsigned char)((h << 1) + *s);
        ++s;
    }
    return h;
}

/* Macros, because mcc itself may have only 254 functions. */
#define NMSLOT(table, i) ((table) + (unsigned)(i) * MAXNAME)
#define VNAME(i)     nmget(NMSLOT(NM_VARS, i))
#define SETVNAME(i, s) nmput(NMSLOT(NM_VARS, i), s)
#define TTAG(i)      nmget(NMSLOT(NM_TAGS, i))
#define SETTTAG(i, s) nmput(NMSLOT(NM_TAGS, i), s)
#define MNAME(i)     nmget(NMSLOT(NM_MEMS, i))
#define SETMNAME(i, s) nmput(NMSLOT(NM_MEMS, i), s)
#define ENAME(i)     nmget(NMSLOT(NM_ENUMS, i))
#define SETENAME(i, s) nmput(NMSLOT(NM_ENUMS, i), s)
#define TDNAME(i)    nmget(NMSLOT(NM_TDEFS, i))
#define SETTDNAME(i, s) nmput(NMSLOT(NM_TDEFS, i), s)
#define LNAME(i)     nmget(NMSLOT(NM_LABS, i))
#define SETLNAME(i, s) nmput(NMSLOT(NM_LABS, i), s)
#define GNAME(i)     nmget(NMSLOT(NM_GLOBS, i))
#define SETGNAME(i, s) nmput(NMSLOT(NM_GLOBS, i), s)

static char* FNAME(unsigned i)
{
    return higetname(HI_FNAMES + i * MAXNAME);
}

static void SETFNAME(unsigned i, const char* s)
{
    hiput(s, HI_FNAMES + i * MAXNAME, strlen(s) + 1);
}

/* The numbers a name keeps are in the bank as well, so mcc fits below the
 * resident shell (ADR 0110). */
static unsigned nmword(unsigned at)
{
    unsigned v;

    bankget(&v, at, 2);
    return v;
}

static void setnmword(unsigned at, unsigned v)
{
    bankput(&v, at, 2);
}

static unsigned GOFF(unsigned i)
{
    unsigned v;

    higet(&v, HI_GOFF + i * 2, 2);
    return v;
}

static void SETGOFF(unsigned i, unsigned v)
{
    hiput(&v, HI_GOFF + i * 2, 2);
}

static long EVALUE(unsigned i)
{
    long v;

    bankget(&v, NM_EVAL + i * 4, 4);
    return v;
}

static void SETEVALUE(unsigned i, long v)
{
    bankput(&v, NM_EVAL + i * 4, 4);
}

static unsigned MOFF(unsigned i)
{
    return nmword(NM_MOFF + i * 2);
}

static void SETMOFF(unsigned i, unsigned v)
{
    setnmword(NM_MOFF + i * 2, v);
}

/* TCOUNT is the length of the array type i. */
static unsigned TCOUNT(unsigned i)
{
    return nmword(NM_TCNT + i * 2);
}

static void SETTCOUNT(unsigned i, unsigned v)
{
    setnmword(NM_TCNT + i * 2, v);
}
