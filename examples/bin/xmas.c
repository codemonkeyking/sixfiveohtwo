/* xmas.c: a Christmas tree with blinking lights, presents and music, from C
 * (ADR 0115).
 *
 * Run it from the OS shell as `xmas`. It draws the scene once on hires page
 * 1, then plays the songs of carols.h over and over until a key. The lights
 * are in four color groups, each with its own palette slot, so they blink by
 * k_setpal and nothing is drawn again. */

#include <string.h>
#include <go65.h>
#include "carols.h"

#define BANKP1  2       /* BANKSEL: hires page 1 */
#define WIDTH   320u
#define ROWS    200u
#define CX      160
#define GROUND  168     /* first row of snow */
#define PAUSE   40      /* ticks of silence between songs */
#define STEP    20      /* ticks between changes of the lights */
#define GROUPS  4

/* Palette slots from 16 up, so the text colors stay as they are. */
#define SKY     16
#define SNOW    17
#define GREEN   18
#define EDGE    19      /* shaded lower edge of a tier */
#define TRUNK   20
#define STAR    21
#define GIFTRED 22
#define GIFTBLU 23
#define GIFTPUR 24
#define GOLD    25
#define WHITE   26
#define LIGHTS  32      /* one slot a group */

#define COLORS  11
static const unsigned char colors[COLORS][4] = {
    {  10,  16,  48, 255 },     /* SKY */
    { 225, 235, 250, 255 },     /* SNOW */
    {  16, 110,  40, 255 },     /* GREEN */
    {   8,  74,  28, 255 },     /* EDGE */
    { 104,  64,  30, 255 },     /* TRUNK */
    { 255, 224,  80, 255 },     /* STAR */
    { 200,  28,  40, 255 },     /* GIFTRED */
    {  36,  84, 210, 255 },     /* GIFTBLU */
    { 140,  50, 170, 255 },     /* GIFTPUR */
    { 240, 190,  50, 255 },     /* GOLD */
    { 250, 250, 250, 255 }      /* WHITE */
};

/* Each group's dim and bright color. */
static const unsigned char lamps[GROUPS][2][4] = {
    { {  80,  12,  16, 255 }, { 255,  60,  60, 255 } },
    { {  84,  66,  10, 255 }, { 255, 230,  70, 255 } },
    { {  14,  40,  90, 255 }, {  90, 180, 255, 255 } },
    { {  84,  30,  70, 255 }, { 255, 130, 230, 255 } }
};

/* Tiers from the bottom up, so each hangs over the one below: first row,
 * last row, and half the width at the first row. The sides go out 5 columns
 * every 8 rows. */
#define TIERS   3
#define SHADE   3       /* rows of EDGE */
static const unsigned char tiers[TIERS][3] = {
    { 94, 150, 24 }, { 56, 108, 14 }, { 26, 70, 2 }
};

/* Half the width of each row of the star. */
#define STARTOP 8
#define STARROWS 18
static const unsigned char star[STARROWS] = {
    0, 0, 1, 1, 2, 2, 11, 9, 7, 5, 5, 5, 6, 6, 7, 6, 4, 2
};

/* Half the width of each row of a light: a small round bulb. */
#define BULB    7
static const unsigned char bulb[BULB] = { 1, 2, 3, 3, 3, 2, 1 };

/* Lights: middle column and row, and group. */
#define LAMPS   20
static const unsigned char lamp[LAMPS][3] = {
    { 160,  42, 0 },
    { 148,  58, 1 }, { 172,  60, 2 },
    { 160,  75, 3 },
    { 142,  84, 0 }, { 180,  85, 1 },
    { 132,  99, 2 }, { 162,  98, 0 }, { 188, 100, 3 },
    { 142, 114, 1 }, { 178, 115, 2 },
    { 122, 128, 3 }, { 150, 129, 0 }, { 170, 131, 1 }, { 198, 128, 0 },
    { 110, 142, 2 }, { 134, 143, 1 }, { 160, 144, 2 }, { 186, 143, 3 },
    { 212, 142, 1 }
};

/* Presents: left column, top row, width, height, paper and ribbon. */
#define GIFTS   5
static const unsigned char gift[GIFTS][6] = {
    {  72, 160, 36, 26, GIFTRED, GOLD },
    { 114, 168, 28, 20, GIFTBLU, WHITE },
    { 178, 166, 26, 23, GIFTPUR, GOLD },
    { 210, 159, 34, 27, GIFTBLU, GOLD },
    { 150, 174, 22, 16, GIFTRED, GOLD }
};

/* Stars in the sky: column and row, on both sides of the tree. */
#define SPARKS  18
static const unsigned spark[SPARKS][2] = {
    {  14,  20 }, {  40,  58 }, {  66,  12 }, {  88,  84 }, { 108,  34 },
    {  22, 104 }, {  58, 132 }, {  76,  46 }, { 120,  70 }, { 206,  16 },
    { 228,  62 }, { 246, 110 }, { 262,  30 }, { 284,  78 }, { 304,  14 },
    { 298, 126 }, { 216,  92 }, { 310,  52 }
};

/* Fill len pixels from column x of row y. */
static void bar(unsigned x, unsigned char y, unsigned char len, unsigned char color)
{
    static unsigned char line[256];

    memset(line, color, len);
    k_hline(x, y, line, len);
}

/* Fill a row half columns each way from the middle. */
static void middle(unsigned char y, unsigned char half, unsigned char color)
{
    bar(CX - half, y, 2 * half + 1, color);
}

static void draw_tree(void)
{
    unsigned char i, y, last, half, color;

    for (y = 148; y < GROUND + 5; ++y) {
        middle(y, 8, TRUNK);
    }
    for (i = 0; i < TIERS; ++i) {
        last = tiers[i][1];
        for (y = tiers[i][0]; y <= last; ++y) {
            half = tiers[i][2] + (unsigned char)(y - tiers[i][0]) * 5u / 8u;
            middle(y, half, y > last - SHADE ? EDGE : GREEN);
        }
    }
    for (i = 0; i < STARROWS; ++i) {
        middle(STARTOP + i, star[i], STAR);
    }
    for (i = 0; i < LAMPS; ++i) {
        color = LIGHTS + lamp[i][2];
        for (y = 0; y < BULB; ++y) {
            half = bulb[y];
            bar(lamp[i][0] - half, lamp[i][1] - BULB / 2 + y, 2 * half + 1, color);
        }
    }
}

static void draw_gifts(void)
{
    unsigned char i, y, x, top, wide, high, paper, ribbon, mid;

    for (i = 0; i < GIFTS; ++i) {
        x = gift[i][0];
        top = gift[i][1];
        wide = gift[i][2];
        high = gift[i][3];
        paper = gift[i][4];
        ribbon = gift[i][5];
        mid = x + wide / 2;
        for (y = 0; y < high; ++y) {
            bar(x, top + y, wide, paper);
            bar(mid - 2, top + y, 4, ribbon);
        }
        for (y = high / 2 - 2; y < high / 2 + 2; ++y) {
            bar(x, top + y, wide, ribbon);
        }
        k_foval(mid - 5, top - 2, 4, 2, ribbon);
        k_foval(mid + 4, top - 2, 4, 2, ribbon);
    }
}

/* Light the groups for a step: each is bright for two steps and dim for two,
 * one step behind the group before it. */
static void blink(unsigned char step)
{
    unsigned char g;

    for (g = 0; g < GROUPS; ++g) {
        k_setpal(LIGHTS + g, lamps[g][((step + g) & 2) ? 0 : 1]);
    }
}

static void draw(void)
{
    unsigned char i;

    for (i = 0; i < COLORS; ++i) {
        k_setpal(SKY + i, colors[i]);
    }
    blink(0);
    BANKSEL = BANKP1;
    mm_fill(BANKP1, 0, GROUND * WIDTH, SKY);
    mm_fill(BANKP1, GROUND * WIDTH, (ROWS - GROUND) * WIDTH, SNOW);
    for (i = 0; i < SPARKS; ++i) {
        k_hplot(spark[i][0], (unsigned char)spark[i][1], WHITE);
    }
    draw_tree();
    draw_gifts();
    k_graph();
}

int main(void)
{
    unsigned char song = 0, pause = 0, ticks = 0, step = 0;

    draw();
    carol_open();
    carol_start(0);
    do {
        TMRHALT = 0;
        TMRSTAT = 0;
        if (pause) {
            if (--pause == 0) {
                carol_start(song);
            }
        } else if (carol_tick()) {
            song = song + 1 < SONGS ? song + 1 : 0;
            pause = PAUSE;
        }
        if (++ticks == STEP) {
            ticks = 0;
            blink(++step);
        }
        k_frame();
    } while (!(KEYLAT & 0x80));
    carol_close();
    KEYLAT = 0;
    k_text();
    return 0;
}
