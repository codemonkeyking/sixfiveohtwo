/* xmas.c: a Christmas tree with blinking lights, a train and music, from C
 * (ADR 0115).
 *
 * Run it from the OS shell as `xmas`. It draws the scene on hires page 1, then
 * plays the songs of carols.h until a key, in a new random order each time
 * round. The lights are in four color groups, each with its own palette slot,
 * so they blink by k_setpal and nothing is drawn again.
 *
 * Hires page 2 is never shown. It holds a clean copy of the scene, and in the
 * rows of the track the whole train on plain snow. The train moves by copying
 * those rows to page 1 as one rectangle, a column further left, and a puff of
 * smoke is erased by copying the scene back over it. Shooting stars are drawn
 * over the sky with a see-through copy and erased the same way. The Christmas
 * star shines by palette, as the lights do. */

#include <string.h>
#include <go65.h>
#include "carols.h"

#define MMSTASH 0       /* MMCMD: main memory to a bank */
#define MMCOPY  4       /* MMCMD: bank to bank */
#define BANKP1  2       /* BANKSEL: hires page 1, shown */
#define BANKP2  3       /* hires page 2, the clean copy */
#define WIDTH   320u
#define ROWS    200u
#define CX      160
#define GROUND  154     /* first row of snow */
#define RAIL    196     /* top row of the rail */
#define PAUSE   40      /* ticks of silence between songs, more than SONGS */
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
#define BLACK   27
#define IRON    28      /* boiler, tender and rail */
#define RED     29      /* cab and caboose */
#define SMOKE   30
#define WOOD    31      /* flatcar decks and ties */
#define LIGHTS  32      /* one slot a group */
#define METEOR  36      /* four shades, head to tail */
#define HALO    40      /* the Christmas star: outer glow, */
#define GLOW    41      /* inner glow, */
#define RAY     42
#define CORE    43      /* and white middle */

#define COLORS  16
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
    { 250, 250, 250, 255 },     /* WHITE */
    {  24,  26,  34, 255 },     /* BLACK */
    {  84,  92, 112, 255 },     /* IRON */
    { 188,  24,  30, 255 },     /* RED */
    { 178, 184, 200, 255 },     /* SMOKE */
    { 134,  86,  44, 255 }      /* WOOD */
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
    { 100, 150, 22 }, { 64, 112, 10 }, { 40, 76, 2 }
};

/* Half the width of each row of the star. */
#define STARTOP 22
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
    { 160,  54, 0 },
    { 151,  67, 1 }, { 170,  68, 2 },
    { 160,  82, 3 },
    { 144,  91, 0 }, { 177,  92, 1 },
    { 134, 104, 2 }, { 161, 103, 0 }, { 186, 105, 3 },
    { 143, 118, 1 }, { 176, 119, 2 },
    { 124, 131, 3 }, { 149, 131, 0 }, { 170, 133, 1 }, { 195, 131, 0 },
    { 115, 143, 2 }, { 137, 144, 1 }, { 160, 145, 2 }, { 183, 144, 3 },
    { 205, 143, 1 }
};

/* The train heads left: locomotive, tender, three flatcars and a caboose.
 * Each part is a box: left column, top row less TRAINY, width, height and
 * color. Later parts cover earlier ones. */
#define TRAINY  4
#define TRAINW  292     /* columns, with one of snow behind to erase the tail */
#define BAND    158     /* first row the train covers, all snow behind it */
#define BANDROWS 38
#define TRAINX  11      /* its column at the start: all of it shows */
#define BOXES   37
static const unsigned box[BOXES][5] = {
    /* couplings, the length of the train */
    {  70, 184, 180,  2, BLACK },
    /* locomotive: cowcatcher */
    {  13, 180,   4,  3, RED }, {  10, 183,   7,  3, RED }, {   7, 186,  10,  4, RED },
    /* smokebox, headlight, boiler and its bands */
    {  16, 168,   9, 14, BLACK }, {  13, 169,   3,  5, GOLD },
    {  25, 168,  28, 14, IRON }, {  33, 168,   2, 14, GOLD }, {  43, 168,   2, 14, GOLD },
    /* chimney and its cap, steam dome and bell */
    {  18, 160,   6,  8, BLACK }, {  16, 157,  10,  3, BLACK },
    {  29, 164,   8,  4, GOLD }, {  42, 165,   4,  3, GOLD },
    /* cab, roof and window, then the frame */
    {  52, 160,  18, 23, RED }, {  49, 157,  23,  3, BLACK }, {  56, 164,  10,  8, GOLD },
    {  16, 182,  55,  3, BLACK },
    /* tender: coal, tank, stripe and frame */
    {  80, 165,  16,  3, BLACK }, {  77, 168,  23,  3, BLACK },
    {  74, 171,  30, 12, IRON }, {  74, 176,  30,  2, GOLD }, {  73, 183,  32,  3, BLACK },
    /* flatcar decks */
    { 109, 182,  42,  4, WOOD }, { 155, 182,  42,  4, WOOD }, { 201, 182,  42,  4, WOOD },
    /* caboose: body, roof, cupola and its roof */
    { 249, 166,  38, 17, RED }, { 246, 163,  44,  3, BLACK },
    { 260, 157,  16,  6, RED }, { 258, 154,  20,  3, BLACK },
    /* windows, platform and end rails */
    { 253, 170,   7,  6, GOLD }, { 264, 170,   8,  6, GOLD }, { 276, 170,   7,  6, GOLD },
    { 263, 158,   4,  4, GOLD }, { 269, 158,   4,  4, GOLD },
    { 246, 183,  44,  3, BLACK }, { 246, 175,   1,  8, BLACK }, { 289, 175,   1,  8, BLACK }
};

/* Wheels: middle column, row less TRAINY, radius and color. */
#define DISKS   17
static const unsigned disk[DISKS][4] = {
    /* locomotive: a small leading wheel and three drivers with hubs */
    {  23, 188, 3, BLACK },
    {  35, 186, 5, BLACK }, {  47, 186, 5, BLACK }, {  59, 186, 5, BLACK },
    {  35, 186, 1, GOLD }, {  47, 186, 1, GOLD }, {  59, 186, 1, GOLD },
    /* tender */
    {  81, 188, 3, BLACK }, {  97, 188, 3, BLACK },
    /* flatcars */
    { 117, 188, 3, BLACK }, { 143, 188, 3, BLACK },
    { 163, 188, 3, BLACK }, { 189, 188, 3, BLACK },
    { 209, 188, 3, BLACK }, { 235, 188, 3, BLACK },
    /* caboose */
    { 256, 188, 3, BLACK }, { 280, 188, 3, BLACK }
};

/* Presents on the flatcars: left column, top row, width, height and paper.
 * Each stands on its deck. */
#define GIFTS   6
static const unsigned gift[GIFTS][5] = {
    { 111, 163, 21, 19, GIFTRED }, { 134, 169, 15, 13, GIFTBLU },
    { 157, 168, 15, 14, GIFTBLU }, { 174, 161, 21, 21, GIFTPUR },
    { 203, 164, 21, 18, GIFTBLU }, { 226, 169, 15, 13, GIFTRED }
};

/* Stars in the sky: column and row, on both sides of the tree. */
#define SPARKS  18
static const unsigned spark[SPARKS][2] = {
    {  14,  34 }, {  40,  58 }, {  66,  30 }, {  88,  84 }, { 108,  34 },
    {  22, 104 }, {  58, 132 }, {  76,  46 }, { 120,  70 }, { 206,  36 },
    { 228,  62 }, { 246, 110 }, { 262,  30 }, { 284,  78 }, { 304,  30 },
    { 298, 126 }, { 216,  92 }, { 310,  52 }
};

/* The Christmas star: middle column and row, and half the width of each row
 * from the middle, of the rays and of the white in them. The ray that points
 * down is DOWN rows longer than the one that points up. */
#define SHINEX  290
#define SHINEY  52
#define RAYS    23
#define COREROWS 11
#define DOWN    8
static const unsigned char rays[RAYS] = {
    24, 15, 10, 7, 5, 4, 4, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0
};
static const unsigned char core[COREROWS] = { 12, 7, 4, 3, 2, 2, 1, 1, 0, 0, 0 };

/* Its glow swells and fades through these colors: halo, glow and rays. */
#define PULSES  5
static const unsigned char shine[PULSES][3][4] = {
    { { 18, 26,  62, 255 }, { 34, 46,  88, 255 }, { 176, 190, 226, 255 } },
    { { 21, 30,  70, 255 }, { 44, 57, 102, 255 }, { 196, 208, 236, 255 } },
    { { 25, 35,  79, 255 }, { 56, 70, 118, 255 }, { 216, 226, 244, 255 } },
    { { 29, 41,  88, 255 }, { 69, 84, 136, 255 }, { 236, 242, 250, 255 } },
    { { 33, 47,  98, 255 }, { 82, 99, 154, 255 }, { 252, 253, 255, 255 } }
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

/* Write a line of the hires font, centered, with its top at row y. */
static void greet(unsigned char y, const char* s, unsigned char color)
{
    unsigned x = (WIDTH - 8 * strlen(s)) / 2;

    HCHINK = color;
    HCHFLAG = 0;        /* clear pixels stay sky */
    for (; *s; ++s, x += 8) {
        k_hchar(x, y, *s);
    }
}

static void draw_tree(void)
{
    unsigned char i, y, last, half, color;

    for (y = 148; y < BAND; ++y) {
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

static void draw_box(const unsigned* b)
{
    unsigned char y;

    for (y = 0; y < (unsigned char)b[3]; ++y) {
        bar(b[0], (unsigned char)b[1] + TRAINY + y, (unsigned char)b[2], (unsigned char)b[4]);
    }
}

/* A disk with its middle TRAINY rows below d[1]. */
static void draw_disk(const unsigned* d)
{
    unsigned char r = (unsigned char)d[2];
    unsigned char dy, half = r;

    for (dy = 0; dy <= r; ++dy) {
        while (half * half + dy * dy > r * r + r) {
            --half;
        }
        bar(d[0] - half, (unsigned char)d[1] + TRAINY - dy, 2 * half + 1, (unsigned char)d[3]);
        bar(d[0] - half, (unsigned char)d[1] + TRAINY + dy, 2 * half + 1, (unsigned char)d[3]);
    }
}

/* Paper, a ribbon each way, and a bow of two loops. */
static void draw_gift(const unsigned* g)
{
    static unsigned part[5];
    unsigned char wide = (unsigned char)g[2], high = (unsigned char)g[3];

    draw_box(g);
    part[4] = GOLD;
    part[0] = g[0] + wide / 2 - 1;
    part[1] = g[1];
    part[2] = 3;
    part[3] = high;
    draw_box(part);
    part[0] = g[0];
    part[1] = g[1] + high / 2 - 1;
    part[2] = wide;
    part[3] = 3;
    draw_box(part);
    part[0] = g[0] + wide / 2 - 4;
    part[1] = g[1] - 3;
    part[2] = 3;
    draw_box(part);
    part[0] += 6;
    draw_box(part);
}

/* The Christmas star: a halo, a glow, four long rays, four short ones and the
 * white middle. */
static void draw_shine(void)
{
    static const unsigned halo[4] = { SHINEX, SHINEY - TRAINY, 16, HALO };
    static const unsigned glow[4] = { SHINEX, SHINEY - TRAINY, 10, GLOW };
    unsigned char i, half;

    draw_disk(halo);
    draw_disk(glow);
    for (i = 3; i < 10; ++i) {
        k_hplot(SHINEX - i, SHINEY - i, RAY);
        k_hplot(SHINEX + i, SHINEY - i, RAY);
        k_hplot(SHINEX - i, SHINEY + i, RAY);
        k_hplot(SHINEX + i, SHINEY + i, RAY);
    }
    for (i = 0; i < RAYS + DOWN; ++i) {
        half = i < RAYS ? rays[i] : 0;
        if (i < RAYS) {
            bar(SHINEX - half, SHINEY - i, 2 * half + 1, RAY);
        }
        bar(SHINEX - half, SHINEY + i, 2 * half + 1, RAY);
    }
    for (i = 0; i < COREROWS; ++i) {
        half = core[i];
        bar(SHINEX - half, SHINEY - i, 2 * half + 1, CORE);
        bar(SHINEX - half, SHINEY + i, 2 * half + 1, CORE);
    }
}

/* Set the glow for a step: up through the colors, then down again. */
static void pulse(unsigned char step)
{
    static const unsigned char wave[8] = { 0, 1, 2, 3, 4, 3, 2, 1 };
    static unsigned char i, at;

    at = wave[step & 7];
    for (i = 0; i < 3; ++i) {
        k_setpal(HALO + i, shine[at][i]);
    }
}

/* Rail and ties, below the rows the train covers. */
static void draw_track(void)
{
    unsigned x;

    mm_fill(BANKP1, RAIL * WIDTH, 2 * WIDTH, IRON);
    for (x = 11; x < WIDTH - 8; x += 27) {
        bar(x, RAIL + 2, 8, WOOD);
        bar(x, RAIL + 3, 8, WOOD);
    }
}

/* Copy the scene to page 2 and put the train on snow there. */
static void draw_train(void)
{
    unsigned char i;

    k_bcopy();
    BANKSEL = BANKP2;
    mm_fill(BANKP2, BAND * WIDTH, BANDROWS * WIDTH, SNOW);
    for (i = 0; i < BOXES; ++i) {
        draw_box(box[i]);
    }
    for (i = 0; i < DISKS; ++i) {
        draw_disk(disk[i]);
    }
    for (i = 0; i < GIFTS; ++i) {
        draw_gift(gift[i]);
    }
    BANKSEL = BANKP1;
}

static int train = TRAINX;      /* the train's left column, below 0 as it leaves */

/* Show the train where it is: every row it covers, clipped to the page. */
static void show_train(void)
{
    static unsigned from, to, len;

    from = to = BAND * WIDTH;
    if (train < 0) {
        from -= train;
        len = TRAINW + train;
    } else {
        to += train;
        len = WIDTH - train;
        if (len > TRAINW) {
            len = TRAINW;
        }
    }
    if (len == 0) {
        return;
    }
    mm_rect(BANKP2, from, WIDTH, BANKP1, to, WIDTH, len, BANDROWS);
}

/* Move a column left, and come back on the right once out of sight. */
static void move_train(void)
{
    if (--train < -TRAINW) {
        train = WIDTH;
    }
    show_train();
}

/* Smoke: puffs leave the chimney in turn, then hang where they were let go
 * while the train drives on, rising and growing until they fade. */
#define PUFFS   3
#define AGES    15      /* steps in a puff's life */
#define APART   5       /* steps between puffs, AGES / PUFFS */
#define CHIMNEY 21      /* column of the chimney on the train */
#define PUFFTOP 152     /* middle row of a new puff */
#define PUFFR   5       /* largest radius */
static int puff_x[PUFFS];
static unsigned char puff_age[PUFFS];
static unsigned char puff_on[PUFFS];
static unsigned char soot[2 * PUFFR + 1];

/* Half the width of each row of a puff, top to bottom, by radius less 2. */
static const unsigned char round[PUFFR - 1][2 * PUFFR + 1] = {
    { 1, 2, 2, 2, 1 },
    { 1, 2, 3, 3, 3, 2, 1 },
    { 1, 3, 3, 4, 4, 4, 3, 3, 1 },
    { 1, 3, 4, 4, 5, 5, 5, 4, 4, 3, 1 }
};

/* Draw a puff, or put back the scene where it was. */
static void puff(unsigned char n, unsigned char draw)
{
    static unsigned char r, rows, half;
    static unsigned at, left;
    static const unsigned char* width;

    r = puff_age[n] >> 2;
    width = round[r];
    r += 2;
    rows = 2 * r + 1;
    at = (unsigned)(PUFFTOP - 2 * puff_age[n] - r) * WIDTH + puff_x[n];
    MMMAIN = (unsigned)soot;
    MMBANK = draw ? BANKP1 : BANKP2;
    MMDBANK = BANKP1;
    for (; rows != 0; --rows) {
        half = *width;
        ++width;
        left = at - half;
        MMLEN = (unsigned char)(half + half + 1);
        MMOFF = left;
        if (draw) {
            MMCMD = MMSTASH;
        } else {
            MMDST = left;
            MMCMD = MMCOPY;
        }
        at += WIDTH;
    }
}

/* Age one puff a step. An old one starts again at the chimney, unless the
 * chimney is off the page. */
static void move_puff(unsigned char n)
{
    if (puff_on[n]) {
        puff(n, 0);
    }
    if (++puff_age[n] == AGES) {
        puff_age[n] = 0;
        puff_x[n] = train + CHIMNEY;
        puff_on[n] = puff_x[n] >= PUFFR && puff_x[n] < (int)WIDTH - PUFFR;
    }
    if (puff_on[n]) {
        puff(n, 1);
    }
}

/* The puffs a train that has been driving for a while has left behind. */
static void start_puffs(void)
{
    unsigned char n;

    memset(soot, SMOKE, sizeof soot);
    for (n = 0; n < PUFFS; ++n) {
        puff_age[n] = n * APART;
        puff_x[n] = TRAINX + CHIMNEY + 15 * n;
        puff_on[n] = 1;
        puff(n, 1);
    }
}

/* Shooting stars: one picture, its head at the bottom left and its tail
 * thinning out behind it, that crosses the sky in turn from each of these
 * places: left column, top row, steps, and steps of dark sky before it. They
 * keep clear of the greeting, the tree, the Christmas star and the smoke. */
#define TAILW   36
#define TAILH   17
#define FALLX   5       /* columns and rows a step */
#define FALLY   2
#define FLIGHTS 6
#define FADES   3
static const unsigned char flight[FLIGHTS][4] = {
    {  82, 24, 14,  60 }, { 232, 23, 10,  90 }, {  70, 60, 12,  25 },
    { 246, 66,  9, 110 }, {  84, 44, 13,  75 }, { 226, 34,  9,  20 }
};
static const unsigned char meteor[FADES][4][4] = {
    { { 110, 118, 146, 255 }, {  78,  88, 122, 255 }, {  48,  58,  94, 255 }, {  24,  32,  66, 255 } },
    { { 190, 198, 220, 255 }, { 132, 144, 182, 255 }, {  76,  88, 130, 255 }, {  34,  43,  82, 255 } },
    { { 255, 255, 255, 255 }, { 190, 204, 240, 255 }, { 110, 124, 172, 255 }, {  46,  56, 100, 255 } }
};
static unsigned char tail[TAILW * TAILH];       /* 0 is see-through */
static unsigned sky_at;                         /* where the star is on the page */
static unsigned char fly, left_to_fly, dark = 45;

static void draw_tail(void)
{
    unsigned char x, shade;
    unsigned char* p;

    for (x = 0; x < TAILW; ++x) {
        shade = METEOR + (x < 4 ? 0 : x < 12 ? 1 : x < 23 ? 2 : 3);
        p = tail + (unsigned)(TAILH - 2 - x * 2 / 5) * TAILW + x;
        *p = shade;
        if (x < 12) {
            *(p - TAILW) = shade;       /* thicker near the head */
        }
        if (x == 1 || x == 2) {
            *(p + TAILW) = shade;
        }
    }
}

/* Its brightness: it flares up, and burns out at the end. */
static void burn(unsigned char fade)
{
    static unsigned char i;

    for (i = 0; i < 4; ++i) {
        k_setpal(METEOR + i, meteor[fade][i]);
    }
}

static void move_meteor(void)
{
    static const unsigned char* f;

    if (dark != 0) {
        if (--dark != 0) {
            return;
        }
        f = flight[fly];
        sky_at = f[1] * WIDTH + f[0];
        left_to_fly = f[2];
        burn(1);
    } else {
        mm_rect(BANKP2, sky_at, WIDTH, BANKP1, sky_at, WIDTH, TAILW, TAILH);
        if (--left_to_fly == 0) {
            if (++fly == FLIGHTS) {
                fly = 0;
            }
            dark = flight[fly][3];
            return;
        }
        sky_at += FALLY * WIDTH - FALLX;
        if (left_to_fly < 3) {
            burn(left_to_fly - 1);
        } else {
            burn(2);
        }
    }
    mm_rectkey(0, (unsigned)tail, TAILW, BANKP1, sky_at, WIDTH, TAILW, TAILH, 0);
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
    k_setpal(CORE, colors[WHITE - SKY]);
    blink(0);
    pulse(0);
    draw_tail();
    BANKSEL = BANKP1;
    mm_fill(BANKP1, 0, GROUND * WIDTH, SKY);
    mm_fill(BANKP1, GROUND * WIDTH, (ROWS - GROUND) * WIDTH, SNOW);
    for (i = 0; i < SPARKS; ++i) {
        k_hplot(spark[i][0], (unsigned char)spark[i][1], WHITE);
    }
    draw_shine();
    greet(2, "Merry Christmas and Happy New Year,", WHITE);
    greet(12, "Great Northern JJ", GOLD);
    draw_tree();
    draw_track();
    draw_train();
    show_train();
    start_puffs();
    k_graph();
}

int main(void)
{
    unsigned char at = 0, pause = 0, ticks = 0, step = 0, turn = 0;

    draw();
    carol_open();
    carol_start(order[0]);
    do {
        TMRHALT = 0;
        TMRSTAT = 0;
        if (pause) {
            if (--pause == 0) {
                carol_start(order[at]);
            } else if (at == 0 && pause < SONGS) {
                carol_mix(pause);       /* a new round is next */
            }
        } else if (carol_tick()) {
            if (++at == SONGS) {
                at = 0;
            }
            pause = PAUSE;
        }
        if (++ticks == STEP) {
            ticks = 0;
            blink(++step);
        }
        /* The sky and the train take turns with the smoke, so neither delays
         * a tick. */
        if (++turn & 1) {
            move_train();
            move_meteor();
            if ((turn & 7) == 1) {
                pulse(turn >> 3);
            }
        } else {
            move_puff((turn >> 1) % PUFFS);
        }
        k_frame();
    } while (!(KEYLAT & 0x80));
    carol_close();
    KEYLAT = 0;
    k_text();
    return 0;
}
