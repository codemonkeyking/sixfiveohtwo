/* scene.c: draws the scene of xmas and writes it to the file scene beside this
 * one, which xmas reads (ADR 0132).
 *
 * Run it from the OS shell after a change to the scene, as
 * ./lib/xmas/scene.c, and run xmas to see it. Drawing takes some seconds, or
 * twenty when mcc has built it, because the boughs and the mountains choose a
 * color for every pixel. A viewer of xmas should not wait for that.
 *
 * The scene has no moving parts: the stars, the smoke, Santa and the curtain
 * are the work of xmas, and so are the colors. */

#include <stdio.h>
#include <string.h>
#include <six.h>
#include "scene.h"

/* The fast kind of locals for cc65, as in xmas.c. */
#pragma static-locals (push, on)

#define MMFILLUP 2      /* MMCMD: fill in a bank */
#define BAREAT  0x9300u /* the drivers without them */
#define CX      160
#define AXLE    186     /* row of the drivers' axles */

/* Tiers from the bottom up, so each hangs over the one below: first row,
 * last row, and half the width at the first row. The sides go out 5 columns
 * every 8 rows. */
#define TIERS   3
#define SHADE   3       /* rows of EDGE */
static const unsigned char tiers[TIERS][3] = {
    { 100, 150, 22 }, { 64, 112, 10 }, { 40, 76, 2 }
};

/* Garlands hang from side to side: row at the sides, half the width of the
 * tree there, and how far the middle hangs down. */
#define SWAGS   4
static const unsigned char swag[SWAGS][3] = {
    { 137, 45, 8 }, { 122, 35, 8 }, { 88, 25, 7 }, { 56, 12, 5 }
};
#define FRINGE  5       /* longest strand of tinsel, at the foot of a tier */

/* Balls: middle column and row, and sprite and kind. */
#define BALLS   14
static const unsigned char hung[BALLS][4] = {
    { 161,  64, BALL, 0 }, { 150,  77, BALL + 1, 2 }, { 171,  80, BALL, 1 },
    { 162,  93, BALL + 1, 0 }, { 145, 103, BALL, 1 }, { 171, 106, BALL, 2 },
    { 153, 120, BALL + 1, 1 }, { 187, 125, BALL, 0 }, { 135, 132, BALL, 2 },
    { 160, 134, BALL, 0 }, { 125, 144, BALL + 1, 0 }, { 147, 142, BALL, 1 },
    { 173, 145, BALL + 1, 2 }, { 195, 145, BALL, 1 }
};

/* The lights are small long bulbs that dangle from their string, each its own
 * way. For each angle, the rows from the socket down: columns left of the
 * middle, and width. */
#define BULB    5
#define ANGLES  5
static const unsigned char bulb[ANGLES][2 * BULB] = {
    { 0, 1, 1, 3, 1, 3, 1, 3, 0, 1 },   /* straight down */
    { 1, 2, 1, 3, 1, 3, 0, 3, 0, 2 },   /* a little to the right */
    { 0, 2, 1, 3, 1, 3, 2, 3, 1, 2 },   /* and to the left */
    { 2, 2, 2, 3, 1, 3, 0, 2, 0, 0 },   /* far to the right */
    { 255, 2, 0, 3, 1, 3, 1, 2, 0, 0 }  /* and to the left */
};

/* Lights: middle column and row, group and angle. */
#define LAMPS   20
static const unsigned char lamp[LAMPS][4] = {
    { 160,  54, 0, 1 }, { 151,  67, 1, 3 }, { 170,  68, 2, 0 },
    { 160,  82, 3, 4 }, { 144,  91, 0, 2 }, { 177,  92, 1, 1 },
    { 134, 104, 2, 0 }, { 161, 103, 0, 3 }, { 186, 105, 3, 4 },
    { 143, 118, 1, 1 }, { 176, 119, 2, 2 }, { 124, 131, 3, 3 },
    { 149, 131, 0, 1 }, { 170, 133, 1, 4 }, { 195, 131, 0, 0 },
    { 115, 143, 2, 2 }, { 137, 144, 1, 4 }, { 160, 145, 2, 1 },
    { 183, 144, 3, 3 }, { 205, 143, 1, 0 }
};

/* The train heads left: locomotive, tender, three flatcars and a caboose.
 * Each part is a box: left column, top row less TRAINY, width, height and
 * color. Later parts cover earlier ones. */
#define BOXES   39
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
    /* whistle */
    {  38, 163,   2,  5, GOLD },
    /* cylinder */
    {  18, 181,  10,  5, IRON },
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

/* The cars of the last train, in their place in it (ADR 0147). */
#define CARBOXES 28
static const unsigned carbox[CARBOXES][5] = {
    /* couplings */
    { CARX, 184, CARS * CARW, 2, BLACK },
    /* mail car: frame, body, stripes, doors and roof */
    { 109, 182,  42,  4, BLACK }, { 110, 163,  40, 19, GREEN },
    { 110, 165,  40,  1, GOLD }, { 110, 179,  40,  1, GOLD },
    { 111, 167,   2, 11, EDGE }, { 147, 167,   2, 11, EDGE },
    { 109, 160,  42,  3, BLACK },
    /* passenger car: frame, body, stripe, windows and roof */
    { 155, 182,  42,  4, BLACK }, { 156, 163,  40, 19, GIFTBLU },
    { 156, 180,  40,  1, GOLD }, { 158, 167,   7,  8, GOLD },
    { 187, 167,   7,  8, GOLD }, { 167, 164,  18, 14, WHITE },
    { 168, 165,  16, 12, GOLD }, { 155, 160,  42,  3, BLACK },
    /* stock car: frame, slats with gaps between them, opening, posts and roof */
    { 201, 182,  42,  4, BLACK }, { 202, 163,  40, 19, WOOD },
    { 202, 176,  40,  1, BLACK }, { 202, 179,  40,  1, BLACK },
    { 203, 163,  38, 11, BLACK },
    { 202, 163,   1, 19, TRUNK }, { 241, 163,   1, 19, TRUNK },
    { 211, 174,   1,  8, TRUNK }, { 221, 174,   1,  8, TRUNK }, { 231, 174,   1,  8, TRUNK },
    { 202, 181,  40,  1, TRUNK },
    { 201, 160,  42,  3, BLACK }
};

/* Santa at his window, and a reindeer that looks out. */
#define RIDER   PICTURES        /* free sprites */
static const unsigned char riders[2][128] = {
    {
        0x00, 0x00, 0x00, 0x22, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x22, 0x22, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x22, 0x22, 0x22, 0x20, 0x33, 0x00,
        0x00, 0x00, 0x22, 0x22, 0x22, 0x22, 0x23, 0x30,
        0x00, 0x03, 0x33, 0x33, 0x33, 0x33, 0x33, 0x00,
        0x00, 0x03, 0x33, 0x33, 0x33, 0x33, 0x33, 0x00,
        0x00, 0x00, 0x44, 0x74, 0x44, 0x74, 0x40, 0x00,
        0x00, 0x00, 0x44, 0x44, 0x24, 0x44, 0x40, 0x00,
        0x00, 0x03, 0x33, 0x44, 0x44, 0x43, 0x33, 0x00,
        0x00, 0x03, 0x33, 0x32, 0x22, 0x33, 0x33, 0x00,
        0x00, 0x00, 0x33, 0x33, 0x33, 0x33, 0x30, 0x00,
        0x00, 0x22, 0x23, 0x33, 0x33, 0x33, 0x22, 0x20,
        0x02, 0x22, 0x22, 0x33, 0x33, 0x32, 0x22, 0x20,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    {
        0x00, 0x30, 0x30, 0x30, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x33, 0x03, 0x30, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x03, 0x33, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x02, 0x22, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x21, 0x22, 0x20, 0x00, 0x00, 0x00, 0x00,
        0x02, 0x22, 0x22, 0x20, 0x00, 0x00, 0x00, 0x00,
        0x55, 0x22, 0x22, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x55, 0x20, 0x22, 0x20, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x22, 0x20, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x44, 0x40, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    }
};

/* Presents on the flatcars: left column, top row, width, height and paper.
 * Each stands on its deck. */
#define GIFTS   6
static const unsigned gift[GIFTS][5] = {
    { 111, 163, 21, 19, GIFTRED }, { 134, 169, 15, 13, GIFTBLU },
    { 157, 168, 15, 14, GIFTBLU }, { 174, 161, 21, 21, GIFTPUR },
    { 203, 164, 21, 18, GIFTBLU }, { 226, 169, 15, 13, GIFTRED }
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
static const unsigned char core[RAYS] = { 12, 7, 4, 3, 2, 2, 1, 1, 0, 0, 0 };

/* Fill len pixels from column x of row y, on the page of BANKSEL. */
static void bar(unsigned x, unsigned char y, unsigned char len, unsigned char color)
{
    MMOFF = y * WIDTH + x;
    MMBANK = BANKSEL;
    MMLEN = len;
    MMFILL = color;
    MMCMD = MMFILLUP;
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

/* Two rows of beads, in turn of either color, four columns each. */
static void draw_garlands(void)
{
    unsigned char i, x, y, half, sag, dx, color;

    for (i = 0; i < SWAGS; ++i) {
        half = swag[i][1];
        sag = swag[i][2];
        for (dx = 0; dx <= half; ++dx) {
            y = swag[i][0] + sag - (unsigned)(dx * dx) * sag / (unsigned)(half * half);
            color = BEADS + ((dx >> 2) & 1);
            for (x = 0; x < 2; ++x) {
                bar(CX - dx, y + x, 1, color);
                bar(CX + dx, y + x, 1, color);
            }
        }
    }
}

/* Strands at the foot of each tier, of three lengths. */
static void draw_tinsel(void)
{
    unsigned char i, n, x, y, last, half, right;

    for (i = 0; i < TIERS; ++i) {
        last = tiers[i][1];
        half = tiers[i][2] + (unsigned char)(last - FRINGE + 1 - tiers[i][0]) * 5u / 8u;
        right = CX + half;
        n = 0;
        for (x = CX - half; x <= right; x += 3) {
            for (y = last - 2 - n % 3; y <= last; ++y) {
                bar(x, y, 1, TINSEL + (n & 1));
            }
            ++n;
        }
    }
}

/* The string sags a little from each light to the next beside it. */
static void draw_string(void)
{
    unsigned char i, y, mid;
    const unsigned char* a;

    for (i = 1; i < LAMPS; ++i) {
        a = lamp[i - 1];
        if (a[0] < a[4]) {
            mid = a[0] + (a[4] - a[0]) / 2;
            y = (a[1] > a[5] ? a[1] : a[5]) - 1;
            k_line(a[0], a[1] - 3, mid, y, BLACK);
            k_line(mid, y, a[4], a[5] - 3, BLACK);
        }
    }
}

/* A bulb below its socket. */
static void draw_lamp(const unsigned char* l)
{
    unsigned char y, len;
    const unsigned char* row;

    k_hplot(l[0], l[1] - 3, BLACK);
    row = bulb[l[3]];
    for (y = l[1] - 2; y != l[1] - 2 + BULB; ++y) {
        len = row[1];
        if (len) {
            bar(l[0] - (signed char)row[0], y, len, LIGHTS + l[2]);
        }
        row += 2;
    }
}

/* A row of a tier. The boughs droop from the trunk to the sides, one below the
 * other: light where they catch the light, dark where the next one starts. How
 * far the needles hang down differs from column to column and side to side. */
#define TRUNKAT 64      /* the middle column in the tables */
static void draw_boughs(unsigned char y, unsigned char half)
{
    static const unsigned char needles[32] = {
        0, 2, 1, 3, 0, 1, 4, 2, 0, 3, 1, 0, 2, 4, 1, 3,
        1, 0, 3, 2, 4, 0, 1, 2, 0, 4, 2, 1, 3, 0, 2, 1
    };
    static unsigned char line[256], hang[256], shade[256];
    static unsigned char band;
    unsigned char i, dx, at, shift, end;

    if (shade[0] == 0) {
        i = 0;
        at = 0;
        do {
            shade[i] = at < 3 ? TIP : at > 7 ? GLOOM : GREEN;
            if (++at == 11) {
                at = 0;
            }
        } while (++i);
    }
    /* The columns' part of the pattern stays for eight rows. */
    if (band != (y >> 3)) {
        band = y >> 3;
        shift = band * 5;
        for (dx = 0; dx < TRUNKAT; ++dx) {
            at = 60 - (dx >> 1) + (dx >> 3);
            i = (shift + dx) & 31;
            hang[TRUNKAT + dx] = at - needles[i];
            i = (shift - dx) & 31;
            hang[TRUNKAT - dx] = at - needles[i];
        }
    }
    end = TRUNKAT + half;
    for (i = TRUNKAT - half; i <= end; ++i) {
        at = hang[i] + y;
        line[i] = shade[at];
    }
    k_hline(CX - half, y, line + TRUNKAT - half, 2 * half + 1);
}

/* Snow on the mountains comes down to a ragged line, and the side away from the
 * light is in the shade. Ridges run down from the top, so they lean outward. */
static const unsigned char ragged[16] = { 3, 5, 9, 6, 2, 0, 4, 8, 11, 7, 3, 1, 5, 10, 6, 2 };
static const unsigned char ridge[16] = { 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 1, 0 };

/* A row of a mountain from column left to column right, both inside the page.
 * Its snow line is at row snow, and peak is its middle column. */
static void draw_slope(unsigned char y, int left, int right, int peak, unsigned char snow)
{
    static unsigned char line[256];
    unsigned char i, n, col, lean, crest;

    if (left < 0) {
        left = 0;
    }
    if (right >= (int)WIDTH) {
        right = WIDTH - 1;
    }
    n = right - left + 1;
    if (y >= (unsigned char)(snow + 11)) {
        bar(left, y, n, ROCK);      /* below the last of the snow */
        return;
    }
    crest = peak - left + ragged[y & 15] / 4;
    lean = y >> 1;
    col = left;
    for (i = 0; i < n; ++i) {
        if (y >= (unsigned char)(snow + ragged[col & 15])) {
            line[i] = ROCK;
        } else if (i < crest) {
            line[i] = ridge[(col + lean) & 15] ? SHADED : SNOWCAP;
        } else {
            line[i] = ridge[(col - lean) & 15] ? SNOWCAP : SHADED;
        }
        ++col;
    }
    k_hline(left, y, line, n);
}

/* Mt. St. Helens on the left, wide, with the crater in its flat top, and Mt.
 * Hood on the right, steep and sharp. They stay below the shooting stars. A
 * dark row of firs stands at their feet. */
#define HELENSX 50
#define HELENSY 113
#define HOODX   262
#define HOODY   103
#define FIRW    32
#define FIRH    8
static void draw_mountains(void)
{
    static const unsigned char height[FIRW] = {
        2, 4, 6, 4, 3, 5, 7, 8, 6, 4, 2, 3, 5, 3, 2, 4,
        5, 7, 5, 3, 4, 6, 4, 2, 3, 5, 6, 8, 5, 3, 4, 3
    };
    static unsigned char firs[FIRH][FIRW];
    unsigned char y, d, x;
    unsigned wide;

    for (y = HELENSY; y < GROUND; ++y) {
        d = y - HELENSY;
        wide = 12 + d + d * d / 70;
        if (d < 4) {
            draw_slope(y, HELENSX - wide, HELENSX - 7 + d, HELENSX, HELENSY + 14);
            draw_slope(y, HELENSX + 6 - d, HELENSX + wide - 2, HELENSX, HELENSY + 14);
        } else {
            draw_slope(y, HELENSX - wide, HELENSX + wide, HELENSX, HELENSY + 14);
        }
    }
    for (y = HOODY; y < GROUND; ++y) {
        d = y - HOODY;
        wide = d * 3 / 4 + d * d / 90;
        draw_slope(y, HOODX - wide - d / 8, HOODX + wide, HOODX, HOODY + 20);
    }
    for (x = 0; x < FIRW; ++x) {
        for (y = FIRH - height[x]; y < FIRH; ++y) {
            firs[y][x] = FIR;
        }
    }
    for (wide = 0; wide < WIDTH; wide += FIRW) {
        mm_rectkey(0, (unsigned)firs, FIRW, BANKP2, (GROUND - FIRH) * WIDTH + wide, WIDTH, FIRW, FIRH, 0);
    }
}

static void draw_tree(void)
{
    unsigned char i, y, last, half;

    for (y = 148; y < BAND; ++y) {
        middle(y, 8, TRUNK);
    }
    for (i = 0; i < TIERS; ++i) {
        last = tiers[i][1];
        for (y = tiers[i][0]; y <= last; ++y) {
            half = tiers[i][2] + (unsigned char)(y - tiers[i][0]) * 5u / 8u;
            if (y > last - SHADE) {
                middle(y, half, EDGE);
            } else {
                draw_boughs(y, half);
            }
        }
    }
    draw_string();
    draw_garlands();
    draw_tinsel();
    for (i = 0; i < BALLS; ++i) {
        k_sprdraw(hung[i][2], hung[i][0] - 8, hung[i][1] - 9, A_BALL + (hung[i][3] << 4));
    }
    k_sprdraw(TOPSTAR, CX - 8, 24, A_STAR);
    for (i = 0; i < LAMPS; ++i) {
        draw_lamp(lamp[i]);
    }
}

static void draw_box(const unsigned* b)
{
    unsigned char rows;
    unsigned at;

    at = (b[1] + TRAINY) * WIDTH + b[0];
    MMBANK = BANKSEL;
    MMLEN = b[2];
    MMFILL = (unsigned char)b[4];
    for (rows = (unsigned char)b[3]; rows != 0; --rows) {
        MMOFF = at;
        MMCMD = MMFILLUP;
        at += WIDTH;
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
    unsigned part[5];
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

/* Rail and ties, below the rows the train covers. */
static void draw_track(void)
{
    unsigned x;

    mm_fill(BANKP2, RAIL * WIDTH, 2 * WIDTH, IRON);
    for (x = 11; x < WIDTH - 8; x += 27) {
        bar(x, RAIL + 2, 8, WOOD);
        bar(x, RAIL + 3, 8, WOOD);
    }
}

/* Where the crank pins are, right of and below the axles. They go round to the
 * left, as wheels that roll to the left do. */
static const signed char pin[TURNS][2] = {
    {  3,  0 }, {  3, -1 }, {  2, -2 }, {  1, -3 }, {  0, -3 }, { -1, -3 }, { -2, -2 }, { -3, -1 },
    { -3,  0 }, { -3,  1 }, { -2,  2 }, { -1,  3 }, {  0,  3 }, {  1,  3 }, {  2,  2 }, {  3,  1 }
};

/* One rod joins the pins of the three drivers. Another comes from the cylinder,
 * where it slides to and fro, and turns the middle one. */
static void make_rods(void)
{
    unsigned char i, x, y;
    unsigned at;

    mm_rect(BANKP2, RODAT, WIDTH, BANKTX, BAREAT, RODW, RODW, RODH);
    at = RODSAT;
    for (i = 0; i < TURNS; ++i) {
        mm_rect(BANKTX, BAREAT, RODW, BANKP2, RODAT, WIDTH, RODW, RODH);
        x = 47 + pin[i][0];
        y = AXLE + TRAINY + pin[i][1];
        k_line(x - 15, AXLE - 2 + TRAINY, x, y, STEEL);
        bar(x - 12, y, 25, STEEL);
        bar(x - 12, y + 1, 25, STEEL);
        k_hplot(x - 12, y, GOLD);
        k_hplot(x, y, GOLD);
        k_hplot(x + 12, y, GOLD);
        mm_rect(BANKP2, RODAT, WIDTH, BANKTX, at, RODW, RODW, RODH);
        at += RODSIZE;
    }
}

/* Put the train on snow in the rows of the track. */
static void draw_train(void)
{
    unsigned char i;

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
    make_rods();
    BANKSEL = BANKP1;
}

/* Put the cars of the last train in place of the flatcars and their presents. */
static void draw_cars(void)
{
    static unsigned wheel[4] = { 0, 188, 3, BLACK };
    unsigned char i, n;
    unsigned x;
    const char* s;

    BANKSEL = BANKP2;
    mm_rect(BANKP2, BAND * WIDTH + CARX, 0, BANKP2, BAND * WIDTH + CARX, WIDTH, CARS * CARW, BANDROWS);
    for (i = 0; i < CARBOXES; ++i) {
        draw_box(carbox[i]);
    }
    x = 115;
    for (i = 0; i < CARS; ++i, x += CARW) {
        for (n = 0; n < 4; ++n) {
            wheel[0] = x + (n & 1 ? 7 : 0) + (n & 2 ? 23 : 0);
            draw_disk(wheel);
        }
    }
    HCHINK = WHITE;
    HCHFLAG = 0;
    x = 114;
    for (s = "MAIL"; *s; ++s, x += 8) {
        k_hchar(x, 168 + TRAINY, *s);
    }
    k_sprput(RIDER, riders[0]);
    k_sprput(RIDER + 1, riders[1]);
    k_sprdraw(RIDER, 168, 165 + TRAINY, A_SANTA);
    for (i = 0; i < 4; ++i) {
        k_sprdraw(RIDER + 1, 204 + 9 * i, 164 + TRAINY, i ? A_DEER : A_LEAD);
    }
    BANKSEL = BANKP1;
}

/* The hem of the curtain: a fringe of gold that hangs in swags. */
#define FOLDW   20      /* columns in a fold */
#define SWAGW   40      /* and in a swag of the hem */
static void make_curtain(void)
{
    static const unsigned char fold[FOLDW] = {
        1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 5, 4, 4, 3, 3, 2, 2, 1, 1, 1
    };
    static unsigned char line[SWAGW];
    unsigned char x, y, n, down;
    unsigned at, end;

    at = HEMAT;
    for (y = 0; y < HEMH; ++y) {
        n = 0;
        for (x = 0; x < SWAGW; ++x) {
            down = x < SWAGW / 2 ? x : SWAGW - 1 - x;
            down = down > 13 ? HEMH : HEMH - 5 + down / 3;  /* the swag's lower edge */
            line[x] = y >= down ? 0 : y >= down - 4 ? FRINGES + ((x ^ (y == down - 4)) & 1) : A_CLOTH + fold[n];
            if (++n == FOLDW) {
                n = 0;
            }
        }
        for (end = at + WIDTH; at != end; at += SWAGW) {    /* the swags are the same */
            mm_stash(line, BANKTX, at, SWAGW);
        }
    }
}

/* Write len bytes from an offset of a bank. Returns 0 when that fails. */
static unsigned char save(FILE* f, unsigned char bank, unsigned at, unsigned len)
{
    static unsigned char buf[256];
    unsigned n;

    for (; len; len -= n) {
        n = len > 256 ? 256 : len;
        mm_fetch(buf, bank, at, n);
        if (fwrite(buf, 1, n, f) != n) {
            return 0;
        }
        at += n;
    }
    return 1;
}

int main(void)
{
    FILE* f;
    unsigned char i, good;

    for (i = BALL; i <= TOPSTAR; ++i) {
        k_sprput(i, art[i]);
    }
    make_curtain();
    BANKSEL = BANKP2;
    mm_fill(BANKP2, 0, GROUND * WIDTH, SKY);
    mm_fill(BANKP2, GROUND * WIDTH, (ROWS - GROUND) * WIDTH, SNOW);
    draw_mountains();
    draw_shine();
    greet(2, "Merry Christmas and Happy New Year,", WHITE);
    greet(12, "Great Northern JJ", GOLD);
    draw_tree();
    draw_track();
    draw_train();
    f = fopen(SCENEFILE, "w");
    good = 0;
    if (f != NULL) {
        good = save(f, BANKTX, HEMAT, HEMSIZE) && save(f, BANKP2, 0, PAGESIZE) && save(f, BANKTX, RODSAT, RODSSIZE);
        draw_cars();
        for (i = 0; i < CARS; ++i) {
            mm_rect(BANKP2, CARAT + i * CARW, WIDTH, BANKTX, BAREAT, CARW, CARW, CARH);
            good = good && save(f, BANKTX, BAREAT, CARSIZE);
        }
        fclose(f);
    }
    puts(good ? "scene: done" : "scene: cannot write the file");
    return !good;
}

#pragma static-locals (pop)
