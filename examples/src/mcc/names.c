/* names.c: the compiler's name tables, kept in aux bank 2 beside the macro
 * text (ADR 0090), so main memory holds only the numbers that go with them.
 * All about functions and globals is in the RAM under the ROM (ADR 0158).
 * Each table is a row of slots at a fixed bank offset, 16 bytes a name. A
 * static local's global is named by its number, which no C name can be. A name comes
 * back into one of four buffers that are reused in turn, so a few may be in
 * use at once, as in strcmp(VNAME(i), name). */

#define NM_VARS  0x3000 /* 32 locals and parameters */
#define NM_TAGS  0x6820 /* a tag for each of 160 types, to 0x7220 */
#define NM_MEMS  0x3600 /* 96 members */
#define NM_ENUMS 0x3C00 /* 64 enum constants */
#define NM_TDEFS 0x4000 /* 32 typedef names */
#define NM_LABS  0x4200 /* 16 goto labels */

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

#define HI_FNAMES 0xD000u /* 254 functions, 16 bytes each */
#define HI_GNAMES 0xDFE0u /* 254 globals, 16 bytes each */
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

static char* VNAME(unsigned i)
{
    return nmget(NM_VARS + i * 16);
}

static void SETVNAME(unsigned i, const char* s)
{
    nmput(NM_VARS + i * 16, s);
}

static char* TTAG(unsigned i)
{
    return nmget(NM_TAGS + i * 16);
}

static void SETTTAG(unsigned i, const char* s)
{
    nmput(NM_TAGS + i * 16, s);
}

static char* MNAME(unsigned i)
{
    return nmget(NM_MEMS + i * 16);
}

static void SETMNAME(unsigned i, const char* s)
{
    nmput(NM_MEMS + i * 16, s);
}

static char* ENAME(unsigned i)
{
    return nmget(NM_ENUMS + i * 16);
}

static void SETENAME(unsigned i, const char* s)
{
    nmput(NM_ENUMS + i * 16, s);
}

static char* TDNAME(unsigned i)
{
    return nmget(NM_TDEFS + i * 16);
}

static void SETTDNAME(unsigned i, const char* s)
{
    nmput(NM_TDEFS + i * 16, s);
}

static char* LNAME(unsigned i)
{
    return nmget(NM_LABS + i * 16);
}

static void SETLNAME(unsigned i, const char* s)
{
    nmput(NM_LABS + i * 16, s);
}

static char* FNAME(unsigned i)
{
    return higetname(HI_FNAMES + i * 16);
}

static void SETFNAME(unsigned i, const char* s)
{
    hiput(s, HI_FNAMES + i * 16, strlen(s) + 1);
}

static char* GNAME(unsigned i)
{
    return higetname(HI_GNAMES + i * 16);
}

static void SETGNAME(unsigned i, const char* s)
{
    hiput(s, HI_GNAMES + i * 16, strlen(s) + 1);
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
