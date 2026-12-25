/* calls.c: the go65.h functions the other binding tests leave out. It keeps
 * each result in memory from $0310, two bytes each. */

#include <go65.h>

#define DONE (*(volatile unsigned char*)0x0301)
#define RESULT ((unsigned*)0x0310)

static const unsigned char teal[4] = {1, 2, 3, 255};
static unsigned char got[4];
static unsigned char row[8] = {9, 8, 7, 6, 5, 4, 3, 2};
static unsigned char back[8];

int main(void)
{
    unsigned char keep = 7;
    unsigned rem;
    int left;

    /* Text. */
    k_setcol(0x21);
    RESULT[0] = k_getcol();
    k_cls();
    k_plot(5, 3);
    k_chrout('P');
    k_cout('q');
    k_cout(0x0D);
    RESULT[1] = CURCOL * 256u + CURROW;
    k_wrap("one two three", 70, 10, 76);
    k_print("s");
    k_scroll();
    k_rscroll();
    k_plot(0, 23);
    k_chrout('Z');
    k_scroll();
    k_setpal(200, teal);
    k_getpal(200, got);
    RESULT[2] = got[0] + got[1] * 16u + got[2] * 256u + (got[3] == 255);
    RNDSEED = 0x1234;
    RESULT[3] = k_rnd();
    RESULT[4] = k_rnd();

    /* Hires. */
    k_graph();
    RESULT[5] = VIDMOD;
    BANKSEL = 2;
    k_bcls();
    k_hplot(319, 199, 5);
    k_hplot(256, 0, 6);
    k_hline(300, 2, row, 8);
    k_line(10, 10, 300, 10, 4);
    k_foval(270, 100, 12, 6, 3);
    k_bcopy();
    k_text();
    RESULT[6] = VIDMOD;

    /* Arithmetic. */
    RESULT[7] = (unsigned)(k_umul(65535u, 65535u) >> 16);
    RESULT[8] = (unsigned)k_umul(65535u, 65535u);
    RESULT[9] = (unsigned)(k_smul(-300, 400) >> 16);
    RESULT[10] = k_udiv(120001UL, 400, &rem);
    RESULT[11] = rem;
    RESULT[12] = k_udiv(100UL, 7, 0);
    rem = 77;
    RESULT[13] = k_udiv(100UL, 0, &rem);
    RESULT[14] = rem;
    RESULT[15] = (unsigned)k_sdiv(-100001L, 1000, &left);
    RESULT[16] = (unsigned)left;
    RESULT[17] = k_usqrt(65535u);

    /* The memory manager. */
    RESULT[18] = mm_stash(row, 3, 0xF000u, 8) + mm_move(3, 0xF000u, 0xF001u, 8)
        + mm_copy(3, 0xF001u, 2, 0xF100u, 8) + mm_fetch(back, 2, 0xF100u, 8);
    RESULT[19] = back[0] * 256u + back[7];
    RESULT[20] = mm_stash(row, 4, 0, 8);
    RESULT[21] = mm_move(4, 0, 1, 8);
    RESULT[22] = mm_copy(1, 0, 4, 0, 8);
    RESULT[23] = mm_fill(4, 0, 8, 1);

    DONE = keep == 7;
    return 0;
}
