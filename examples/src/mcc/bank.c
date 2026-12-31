/* bank.c: aux bank 2, where both halves of the compiler keep names (ADR 0090).
 * Each table is a row of slots, MAXNAME bytes a name. A name comes back into one of four
 * buffers that are reused in turn. */

#define POOLBANK 2

static void bankget(void* to, unsigned at, unsigned len)
{
    if (mm_fetch(to, POOLBANK, at, len) != 0) {
        fail("cannot use aux bank 2");
    }
}

static void bankput(const void* from, unsigned at, unsigned len)
{
    if (mm_stash(from, POOLBANK, at, len) != 0) {
        fail("cannot use aux bank 2");
    }
}

#define NMSLOT(table, i) ((table) + (unsigned)(i) * MAXNAME)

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
