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
 * those rows to page 1 a column further left, and a puff of smoke is erased by
 * copying the scene back over it. */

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
    static unsigned char row;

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
    MMBANK = BANKP2;
    MMDBANK = BANKP1;
    MMLEN = len;
    for (row = BANDROWS; row != 0; --row) {
        MMOFF = from;
        MMDST = to;
        MMCMD = MMCOPY;
        from += WIDTH;
        to += WIDTH;
    }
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
        /* The train and the smoke take turns, so neither delays a tick. */
        if (++turn & 1) {
            move_train();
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
