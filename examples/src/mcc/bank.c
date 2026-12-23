/* bank.c: the string literal pool, kept in aux bank 2 (ADR 0086, 0091).
 *
 * String literals go to bank 2 through the memory manager as the lexer reads
 * them, so they take no main memory, and come back at the end to be written
 * after the code. Each string is its bytes and a NUL. At most 8 KiB. */

#define POOLBANK 2
#define POOLMAX  0x2000 /* the pool is bank 2 below $2000; the macro text and the name tables follow it */
#define POOLCHUNK 32

static unsigned char poolbuf[POOLCHUNK];
static unsigned poolfill;  /* bytes waiting in poolbuf */
static unsigned poolbase;  /* bank offset of poolbuf[0] */
static unsigned long poollen;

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

static void pool_flush(void)
{
    if (poolfill != 0) {
        bankput(poolbuf, poolbase, poolfill);
        poolbase += poolfill;
        poolfill = 0;
    }
}

static void pool_put(unsigned char c)
{
    if (poollen >= POOLMAX) {
        fail("string literals do not fit in 8 KiB");
    }
    if (poolfill == POOLCHUNK) {
        pool_flush();
    }
    poolbuf[poolfill++] = c;
    ++poollen;
}

/* pool_read copies up to len pool bytes starting at offset off into buf. */
static void pool_read(unsigned char* buf, unsigned off, unsigned len)
{
    pool_flush();
    bankget(buf, off, len);
}
