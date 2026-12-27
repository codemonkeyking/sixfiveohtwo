/* xmas.c: a Christmas tree with blinking lights, a train and music, from C
 * (ADR 0115).
 *
 * Run it from the OS shell as `xmas`, or as `xmas -n 3` for three of the songs,
 * by chance, instead of all twenty. It shows the scene and
 * plays whistle.mp3, a minute of a steam train coming near, while its own
 * train slowly pulls in. Then it plays the songs of carols.h in a random order.
 * A curtain lifts at the start and falls after the last song, which ends the
 * show. Any key ends it early.
 *
 * The lights are in four color groups, each with its own palette slot, so they
 * blink by k_setpal and nothing is drawn again. The garlands, the tinsel, the
 * star on the tree and the Christmas star in the sky shine the same way.
 *
 * The scene was drawn by lib/xmas/scene.c, and this reads it from a file,
 * because drawing it takes far longer (ADR 0132). Without the file there is no
 * show.
 *
 * Hires page 2 is never shown. It holds a clean copy of the scene, and in the
 * rows of the track the whole train on plain snow. The train moves by copying
 * those rows to page 1 as one rectangle, a column further left. As it rolls, the
 * driver rods in that picture are changed for the next of 16 small ones, and
 * steam comes from its whistle when the recording has one.
 * Shooting stars are drawn over the sky with a see-through copy and erased from
 * page 2. The other stars go slowly round the pole, on both pages.
 * For the last song Santa and his reindeer take the train: three other cars take
 * the place of those with the presents, while it is off the page (ADR 0147).
 *
 * Eleven sprites (ADR 0119) are the balls on the tree, its star, the smoke, and
 * Santa with his reindeer, who fly past the greeting. A palette row colors each
 * kind of ball and each gray of the smoke, so they share pictures. All the smoke is erased by one copy from page 2, and then
 * drawn again.
 *
 * What runs only at the start or at the end is paged: built by mcc, it stays in
 * the program's file until it is called (ADR 0131). The opening sets
 * the scene, and the curtain is for the start and the finale. What runs in
 * between stays in memory, so the show never waits for the file. */

#pragma resident

#include <string.h>
#include <six.h>
#include "carols.h"
#include "../lib/xmas/scene.h"

/* Ordinary locals are the fast kind for mcc. */
#define MMSTASH 0       /* MMCMD: main memory to a bank */
#define MMCOPY  4       /* MMCMD: bank to bank */
#define STEP    18      /* ticks between changes of the lights, a multiple of 6 */
#define GROUPS  4

#define COLORS  16
#define MORE    6       /* then those from STEEL up */
#define CLOTHS  7       /* and the curtain's: reds, and two golds */
static const unsigned char colors[COLORS + MORE + CLOTHS][4] = {
    {  10,  16,  48, 255 },     /* SKY */
    { 225, 235, 250, 255 },     /* SNOW */
    {  16, 110,  40, 255 },     /* GREEN */
    {   8,  74,  28, 255 },     /* EDGE */
    { 104,  64,  30, 255 },     /* TRUNK */
    {  46, 146,  58, 255 },     /* TIP */
    { 200,  28,  40, 255 },     /* GIFTRED */
    {  36,  84, 210, 255 },     /* GIFTBLU */
    { 140,  50, 170, 255 },     /* GIFTPUR */
    { 240, 190,  50, 255 },     /* GOLD */
    { 250, 250, 250, 255 },     /* WHITE */
    {  24,  26,  34, 255 },     /* BLACK */
    {  84,  92, 112, 255 },     /* IRON */
    { 188,  24,  30, 255 },     /* RED */
    {  10,  86,  44, 255 },     /* GLOOM */
    { 134,  86,  44, 255 },     /* WOOD */
    { 158, 168, 188, 255 },     /* STEEL */
    { 250, 250, 250, 255 },     /* NIGHT */
    {  46,  54,  84, 255 },     /* ROCK */
    { 206, 216, 238, 255 },     /* SNOWCAP */
    { 124, 138, 178, 255 },     /* SHADED */
    {  10,  34,  40, 255 },     /* FIR */
    {  74,   2,  12, 255 }, { 108,   6,  18, 255 }, { 146,  12,  24, 255 }, { 184,  20,  32, 255 },
    { 216,  34,  44, 255 }, { 250, 206,  84, 255 }, { 190, 134,  32, 255 }
};

/* Each group's dim and bright color. */
static const unsigned char lamps[GROUPS][2][4] = {
    { {  80,  12,  16, 255 }, { 255,  60,  60, 255 } },
    { {  84,  66,  10, 255 }, { 255, 230,  70, 255 } },
    { {  14,  40,  90, 255 }, {  90, 180, 255, 255 } },
    { {  84,  30,  70, 255 }, { 255, 130, 230, 255 } }
};

/* The bright and dim color of the garland and of the tinsel. Each has two
 * slots, which trade colors. */
static const unsigned char glitter[2][2][4] = {
    { { 255, 214, 90, 255 }, { 176, 120, 24, 255 } },
    { { 250, 252, 255, 255 }, { 132, 144, 166, 255 } }
};


/* Balls: dark side, color, shine, hook, and cap and stripe. */
static const unsigned char paint[KINDS][5][4] = {
    { { 128,  10,  30, 255 }, { 220,  30,  50, 255 }, { 255, 190, 190, 255 }, { 240, 220, 150, 255 }, { 255, 224, 130, 255 } },
    { {  16,  50, 140, 255 }, {  40, 110, 235, 255 }, { 200, 225, 255, 255 }, { 220, 225, 240, 255 }, { 226, 234, 250, 255 } },
    { { 150,  90,  10, 255 }, { 245, 180,  40, 255 }, { 255, 245, 200, 255 }, { 240, 220, 150, 255 }, { 200,  30,  40, 255 } }
};

/* Santa's palette rows. Reindeer: legs, coat, antlers and tail, harness and
 * nose. Sleigh: reins, red, white, skin, gold, sack and eyes. */
#define COATS   7
static const unsigned char coat[3][COATS][4] = {
    { {  92,  56,  30, 255 }, { 158, 104,  60, 255 }, { 222, 190, 140, 255 }, { 214,  40,  48, 255 },
      {  44,  28,  24, 255 }, {   0,   0,   0, 255 }, {   0,   0,   0, 255 } },
    { {  92,  56,  30, 255 }, { 176, 118,  68, 255 }, { 222, 190, 140, 255 }, { 214,  40,  48, 255 },
      { 255,  48,  40, 255 }, {   0,   0,   0, 255 }, {   0,   0,   0, 255 } },
    { { 214,  40,  48, 255 }, { 206,  24,  36, 255 }, { 250, 250, 250, 255 }, { 246, 196, 160, 255 },
      { 248, 200,  70, 255 }, { 132,  88,  50, 255 }, {  20,  18,  30, 255 } }
};

/* The star on the tree: edge, face and middle, in two glints. */
static const unsigned char gleam[2][3][4] = {
    { { 224, 160,  30, 255 }, { 255, 214,  70, 255 }, { 255, 240, 170, 255 } },
    { { 250, 200,  70, 255 }, { 255, 240, 140, 255 }, { 255, 255, 255, 255 } }
};

/* Smoke: the dark side, body and light side of each gray, young to old. */
static const unsigned char gray[GRAYS][3] = {
    { 206, 238, 255 }, { 166, 200, 224 }, { 126, 160, 186 }, { 90, 120, 146 }, { 58, 84, 108 }
};

/* Stars in the sky, right of and below the pole. The scene looks north from
 * Portland, Oregon, where the pole star stands 45.5 degrees up. At the scale of
 * this page that is where the star on the tree is. The stars go round it to the
 * left, about 40 times as fast as the real ones, and those that are now below
 * the ground or off the page come up in time. */
#define SPARKS  84
#define POLEX   160
#define POLEY   32
static const int spark[SPARKS][2] = {
    { -133,  -45 }, {  142,   -2 }, {  194,  -66 }, {   13,  -88 }, {   23,  122 }, { -100,  175 },
    {  -93, -161 }, {  -12,  -24 }, { -198,   11 }, {  142,  108 }, { -104,   32 }, {   18,  199 },
    {  105,  -80 }, { -168,   79 }, {  163,   60 }, {   68, -185 }, {   56,   33 }, {    7,   49 },
    {  -32,  115 }, { -135, -121 }, {  104,  148 }, { -186,  -87 }, {   37,   73 }, {  -78, -111 },
    {  -43,  -65 }, {  -12, -187 }, { -128,  126 }, {  -50,  190 }, {  -79,  -13 }, {   33,  -33 },
    {  147,  -52 }, {  136,  131 }, {   70,  -90 }, {   76,   93 }, {  183,   13 }, {   90, -134 },
    {  -34,   17 }, {  -66,   70 }, {  -68, -169 }, {  -38,   63 }, {  120,   68 }, {   75,  -20 },
    {  -32, -148 }, { -138,   96 }, {   90,   28 }, {  196,   62 }, {  183,  -20 }, {  108,  112 },
    {  -88,  -73 }, {   96,   57 }, {  174,   82 }, { -152,   22 }, {   22, -133 }, {  201,   35 },
    {   86,  -56 }, {  124, -158 }, {  -10,  -60 }, { -174,  -39 }, {  143, -107 }, {  -45,  160 },
    {   22, -168 }, {   12,  173 }, {  119, -116 }, { -136,   50 }, {   64,    2 }, { -102,  149 },
    { -140,  -96 }, {  -71,  140 }, {   64, -134 }, {   82,  151 }, {  121,   45 }, { -170,    3 },
    { -136,  -76 }, {  -44, -111 }, { -178,   41 }, {   54,  199 }, {  -66,  105 }, {  -93,   65 },
    {  -21,   90 }, {  -93,  -53 }, {   74, -163 }, {  -28,  189 }, { -192,   67 }, {  -12,   32 }
};

/* Its glow swells and fades through these colors: halo, glow and rays. */
#define PULSES  5
static const unsigned char shine[PULSES][3][4] = {
    { { 18, 26,  62, 255 }, { 34, 46,  88, 255 }, { 176, 190, 226, 255 } },
    { { 21, 30,  70, 255 }, { 44, 57, 102, 255 }, { 196, 208, 236, 255 } },
    { { 25, 35,  79, 255 }, { 56, 70, 118, 255 }, { 216, 226, 244, 255 } },
    { { 29, 41,  88, 255 }, { 69, 84, 136, 255 }, { 236, 242, 250, 255 } },
    { { 33, 47,  98, 255 }, { 82, 99, 154, 255 }, { 252, 253, 255, 255 } }
};

/* The curtain, as in a theater, lifts to the top before the train starts and
 * comes down after the last song. Its folds are the same in every row, so only
 * its hem moves: a fringe of gold that hangs in swags. Its lower edge is at
 * row edge, or SHUT when it hides everything, or 0 when it is up. */
#define SHUT    206
#define PULL    2       /* rows a step */
#define CLOSED  60      /* ticks before it lifts */
static unsigned char edge;

#pragma resident

/* Set the glow for a step: up through the colors, then down again. */
static void pulse(unsigned char step)
{
    static const unsigned char wave[8] = { 0, 1, 2, 3, 4, 3, 2, 1 };
    unsigned char i, at;

    at = wave[step & 7];
    for (i = 0; i < 3; ++i) {
        k_setpal(HALO + i, shine[at][i]);
    }
}

/* Let the garland, the tinsel and the star on the tree glitter. */
static void sparkle(unsigned char step)
{
    unsigned char i, on;

    on = step & 1;
    for (i = 0; i < 2; ++i) {
        k_setpal(BEADS + i, glitter[0][i ^ on]);
        k_setpal(TINSEL + i, glitter[1][i ^ on]);
    }
    for (i = 0; i < 3; ++i) {
        k_setpal(A_STAR + 1 + i, gleam[on][i]);
    }
}

/* The train's left column, below 0 as it leaves. It starts at the right edge
 * with the locomotive and the tender in view. */
#define TRAINX  214
static int train = TRAINX;

/* Its speed, in 1/2^32 columns a step, grows by gain. That starts at PUSH and
 * grows by HASTE until the locomotive is at the left edge, 1800 steps or a
 * minute later, when the recording ends. Each of the two takes the train half of
 * the way: PUSH is TRAINX * 2^32 / 1800^2 and HASTE 3 * TRAINX * 2^32 / 1800^3.
 * From there on gain grows by RUSH, and the train is up to a column a step
 * before it is out of sight. */
#define PUSH    283670
#define HASTE   473
#define RUSH    24000
static unsigned long speed, gain = PUSH;
static unsigned part;           /* of a column, in 1/65536 */

/* The last train has other cars, with Santa and his reindeer (ADR 0147). until
 * counts the ticks to the end of the song before the last one. A train that
 * leaves the page with fewer than LATE could be the last to be seen whole: the
 * next one comes PASS ticks later, and has to come 600 before the last song
 * ends, of which the shortest takes 1152. A flight is over in 450 ticks, so none
 * starts with fewer than LASTCALL. */
#define PASS    ((WIDTH + TRAINW) * 2)
#define LATE    (PASS - FADED - 1152 + 600)
#define LASTCALL 1000
#define NOTYET  0xFFFFu
static unsigned until = NOTYET;

/* With one song the curtain waits: the train with the presents drives off, then
 * the last train goes all the way round, also after the song. */
static unsigned char songs = SONGS;     /* how many to play */
static unsigned char over;              /* the last one is */
static unsigned char festive;           /* the cars have changed */
static unsigned char parked;            /* it left the page after the last song */
static unsigned char steady;

/* Show the train where it is: every row it covers, clipped to the page and to
 * what the curtain leaves open. */
static void show_train(void)
{
    unsigned char top;
    unsigned from, to, len;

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
    top = 0;
    if (edge > BAND + HEMH) {
        top = edge - HEMH - BAND;
        if (top >= BANDROWS) {
            return;
        }
        from += top * WIDTH;
        to += top * WIDTH;
    }
    mm_rect(BANKP2, from, WIDTH, BANKP1, to, WIDTH, len, BANDROWS - top);
}

/* The curtain, for the start and the finale. */
#pragma paged

/* Copy rows of the scene from page 2, with the track as snow: the train is
 * drawn after it. */
static void show_scene(unsigned char from, unsigned char to)
{
    unsigned char last;

    last = to < BAND ? to : BAND;
    if (from < last) {
        mm_rect(BANKP2, from * WIDTH, WIDTH, BANKP1, from * WIDTH, WIDTH, WIDTH, last - from);
    }
    last = to < RAIL ? to : RAIL;
    if (from < BAND) {
        from = BAND;
    }
    if (from < last) {
        mm_fill(BANKP1, from * WIDTH, (last - from) * WIDTH, SNOW);
    }
    if (from < RAIL) {
        from = RAIL;
    }
    if (from < to) {
        mm_rect(BANKP2, from * WIDTH, WIDTH, BANKP1, from * WIDTH, WIDTH, WIDTH, to - from);
    }
}

/* Draw the curtain down to a new edge: a strip of cloth, the scene behind and
 * below the hem, and the hem. */
static void hang(unsigned char to)
{
    unsigned char top, skip, rows, last;

    last = to > edge ? to : edge;
    if (last > ROWS) {
        last = ROWS;
    }
    edge = to;
    top = to > HEMH ? to - HEMH : 0;
    if (top != 0) {
        rows = top > 2 * PULL ? 2 * PULL : top;
        mm_rect(BANKTX, HEMAT, 0, BANKP1, (top - rows) * WIDTH, WIDTH, WIDTH, rows);
    }
    show_scene(top, last);
    if (last > BAND) {
        show_train();
    }
    if (to == 0) {
        return;
    }
    skip = to < HEMH ? HEMH - to : 0;
    rows = (to > ROWS ? ROWS : to) - top;
    mm_rectkey(BANKTX, HEMAT + skip * WIDTH, WIDTH, BANKP1, top * WIDTH, WIDTH, WIDTH, rows, 0);
}

#pragma resident

/* Put the rods where the wheels have them in the train's picture. */
static void set_rods(void)
{
    unsigned char n;

    n = (unsigned)(-train >> 1) & (TURNS - 1);
    mm_rect(BANKTX, RODSAT + n * RODSIZE, RODW, BANKP2, RODAT, WIDTH, RODW, RODH);
}

/* Change the flatcars of the train's picture for the cars of the last train. */
static void change_cars(void)
{
    mm_rect(BANKP1, TAILAT, CARW, BANKP2, CARAT, WIDTH, CARW, CARH);
    mm_rect(BANKP2, TAILAT, CARW, BANKP2, CARAT + CARW, WIDTH, CARW, CARH);
    mm_rect(BANKTX, ROOMAT, CARW, BANKP2, CARAT + 2 * CARW, WIDTH, CARW, CARH);
}

/* Move a column left when it is time, and come back on the right once out of
 * sight. */
static void move_train(void)
{
    unsigned old;

    if (!steady) {
        gain += train > 0 ? HASTE : RUSH;
        speed += gain;
        if (speed < gain) {
            steady = 1;         /* it went past a whole column */
        } else {
            old = part;
            part += (unsigned)(speed >> 16);
            if (part >= old) {
                return;
            }
        }
    }
    if (--train < -TRAINW) {
        train = WIDTH;
        if (over && festive) {
            parked = 1;
            return;
        }
        if (until < LATE) {
            /* the bows of the presents reach above the new pictures */
            mm_rect(BANKP2, BAND * WIDTH + CARX, 0, BANKP2, BAND * WIDTH + CARX, WIDTH, CARS * CARW, CARY + TRAINY - BAND);
            change_cars();
            festive = 1;
        }
    }
    if (!(train & (ROLL - 1))) {
        set_rods();
    }
    show_train();
}

/* The last song plays, or is over: nothing new crosses the sky. Then the curtain
 * falls, and the engine stops smoking. */
static unsigned char finale, falling;

/* Smoke: puffs leave the chimney in turn, then hang where they were let go
 * while the train drives on, rising, growing and going gray until they are
 * gone. They stay below the shooting stars and above the train. */
#define PUFFS   5
#define STEAMS  6       /* steps in the life of a puff of the whistle's steam, one a step */
#define AGES    15      /* steps in a puff's life */
#define APART   3       /* steps between puffs, AGES / PUFFS */
#define CHIMNEY 13      /* left column of a new puff on the train */
#define PUFFTOP 142     /* its top row */
#define PUFFW   16
#define RISE    2       /* rows a step */
#define HIGHEST (PUFFTOP - RISE * (AGES - 1))
/* Every puff is APART steps older than the next, so one age does for all. */
struct puff {
    int x;
    unsigned char on;
};
static struct puff puffs[PUFFS];
static unsigned char eldest = PUFFS - 1;        /* its number, */
static unsigned char eldest_age = AGES - APART; /* and age */

/* The whistle blows steam while it is heard in the recording. These are the
 * ticks from the start of whistle.mp3 to the start and end of each blast. The
 * timer counts them, not the frames, as a slow frame takes more than one: the
 * timer and the recording both go by the cycles of the processor, so they
 * stay together. */
#define BLASTS  5
static const unsigned blast[BLASTS][2] = {
    { 1077, 1359 }, { 1833, 2091 }, { 2325, 2355 }, { 2559, 2997 }, { 3309, 3339 }
};
#define SETTLE  60      /* ticks before the music, at least */
static unsigned char wait = SETTLE;     /* and those left, then 0 */
static unsigned began;                  /* the timer's count as the recording did */
static unsigned char blowing;           /* the whistle has steam */

/* At the whistle the steam is a jet, in two pictures by turns, that is part of
 * the train's picture. Above the train it is puffs that shoot up. */
#define JETW    8
#define JETH    9
#define JETX    35
#define JETAT   (BAND * WIDTH + JETX)
#define THIN1   (A_SMOKE + 0x11)
#define WISP    (A_SMOKE + 3)
static const unsigned char jet[3][JETH * JETW] = {
    { SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW,
      SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW,
      SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW,
      SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW,
      SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW, SNOW },
    { THIN1, WISP, WISP, WISP, WISP, WISP, THIN1, SNOW, SNOW, THIN1, WISP, WISP, WISP, WISP, WISP, THIN1,
      SNOW, THIN1, WISP, WISP, WISP, WISP, WISP, THIN1, THIN1, WISP, WISP, WISP, WISP, WISP, THIN1, SNOW,
      SNOW, THIN1, WISP, WISP, WISP, WISP, THIN1, SNOW, SNOW, SNOW, THIN1, WISP, WISP, WISP, THIN1, SNOW,
      SNOW, SNOW, THIN1, WISP, WISP, THIN1, SNOW, SNOW, SNOW, SNOW, THIN1, WISP, WISP, THIN1, SNOW, SNOW,
      SNOW, SNOW, SNOW, WISP, WISP, SNOW, SNOW, SNOW },
    { SNOW, THIN1, WISP, WISP, WISP, WISP, WISP, THIN1, THIN1, WISP, WISP, WISP, WISP, WISP, THIN1, SNOW,
      THIN1, WISP, WISP, WISP, WISP, WISP, THIN1, SNOW, SNOW, THIN1, WISP, WISP, WISP, WISP, WISP, THIN1,
      SNOW, THIN1, WISP, WISP, WISP, WISP, THIN1, SNOW, SNOW, THIN1, WISP, WISP, WISP, THIN1, SNOW, SNOW,
      SNOW, SNOW, THIN1, WISP, WISP, THIN1, SNOW, SNOW, SNOW, SNOW, THIN1, WISP, WISP, THIN1, SNOW, SNOW,
      SNOW, SNOW, SNOW, WISP, WISP, SNOW, SNOW, SNOW }
};
#define SHOOT   5       /* rows a step */
static struct puff steam[STEAMS];
static unsigned char steam_now;         /* the newest */

/* The picture at each age. */
static const unsigned char grown[AGES] = {
    PUFF, PUFF, PUFF, PUFF + 1, PUFF + 1, PUFF + 1, PUFF + 2, PUFF + 2,
    PUFF + 2, PUFF + 2, PUFF + 3, PUFF + 3, PUFF + 3, PUFF + 3, PUFF + 3
};

/* The columns that the smoke on the page covers, from left up to right. */
static int left = WIDTH, right;

/* Stretch those columns over a puff. */
static void cover(int x)
{
    if (x < left) {
        left = x;
    }
    x += PUFFW;
    if (x > right) {
        right = x;
    }
}

/* Put back the scene behind all the smoke, as one rectangle. */
static void clear_smoke(void)
{
    unsigned at;

    if (left < 0) {
        left = 0;
    }
    if (right > (int)WIDTH) {
        right = WIDTH;
    }
    if (left < right) {
        at = HIGHEST * WIDTH + left;
        mm_rect(BANKP2, at, WIDTH, BANKP1, at, WIDTH, right - left, BAND - HIGHEST);
    }
    left = WIDTH;
    right = 0;
}

/* The ticks the timer has counted. The low byte comes first: it holds the high
 * one still. */
static unsigned ticked(void)
{
    unsigned char low = TMRCNT;

    return low | (unsigned)TMRCNTH << 8;
}

/* Is the whistle heard now? */
static unsigned char whistling(void)
{
    static unsigned char n;
    unsigned played;

    if (!(SMPCTL & SMPBUSY)) {
        return 0;
    }
    played = ticked() - began;
    while (n < BLASTS && played >= blast[n][1]) {
        ++n;
    }
    return n < BLASTS && played >= blast[n][0];
}

/* A step of the whistle's steam: the jet, and a new puff in place of the oldest
 * while it blows. Only until the music starts. */
static void blow(void)
{
    unsigned char i, y, on;
    struct puff* p;

    on = whistling();
    if (on || blowing) {
        blowing = on ? (blowing == 1 ? 2 : 1) : 0;
        mm_rect(0, (unsigned)jet[blowing], JETW, BANKP2, JETAT, WIDTH, JETW, JETH);
        show_train();
    }
    if (++steam_now == STEAMS) {
        steam_now = 0;
    }
    p = &steam[steam_now];
    p->x = train + JETX + 4 - PUFFW / 2;
    p->on = on;
    /* From old to young, as with the smoke. */
    y = PUFFTOP - SHOOT * (STEAMS - 1);
    for (i = STEAMS; i; --i) {
        ++p;
        if (p == steam + STEAMS) {
            p = steam;
        }
        if (p->on) {
            k_sprdraw(PUFF + ((i - 1) >> 1), p->x, y, i > 4 ? A_SMOKE + 0x10 : A_SMOKE);
            cover(p->x);
        }
        y += SHOOT;
    }
}

/* Age the smoke a step. The oldest puff starts again at the chimney, unless
 * the chimney is off the page. */
static void move_smoke(void)
{
    unsigned char i, age, y, attr;
    struct puff* p;

    clear_smoke();
    p = &puffs[eldest];
    if (++eldest_age == AGES) {
        eldest_age = AGES - APART;
        p->x = train + CHIMNEY;
        p->on = !falling && p->x > -PUFFW && p->x < (int)WIDTH;
        if (eldest == 0) {
            eldest = PUFFS;
        }
        --eldest;
        p = &puffs[eldest];
    }
    /* From old to young, so the bright ones are in front. */
    age = eldest_age;
    y = PUFFTOP - RISE * age;
    attr = A_SMOKE + ((GRAYS - 1) << 4);
    for (i = PUFFS; i; --i) {
        if (p->on) {
            k_sprdraw(grown[age], p->x, y, attr);
            cover(p->x);
        }
        if (p == puffs) {
            p = puffs + PUFFS;
        }
        --p;
        age -= APART;
        y += RISE * APART;
        attr -= 0x10;
    }
    if (wait) {
        blow();
    }
}

/* The night sky turns. Each step moves the next few stars by 1/256 of a radian,
 * in places of 1/FINE of a pixel. A star shows only where page 2 has open sky,
 * so it goes behind everything else. On page 1 smoke or a shooting star may be
 * in front, and what erases those brings the change from page 2. */
#define FINE    128
#define MMFETCH 1       /* MMCMD: a bank to main memory */
#define NOWHERE 0xFFFF
#define SKYTOP  22      /* first row below the greeting and Santa */
struct star {
    int x, y;                           /* from the pole, in 1/FINE */
    unsigned at;                        /* where it shows, or NOWHERE */
    unsigned char column, row;          /* its pixel from the pole, as a byte */
};
static struct star stars[SPARKS];
static unsigned rowat[GROUND];          /* where each row of the sky starts */

/* The bytes of a star. The high byte of an int is the int over 256, and quicker
 * to read than eight shifts are to do. */
#define XLOW    0
#define XHIGH   1
#define YLOW    2
#define YHIGH   3
static unsigned char dot;

/* Change a pixel from one color to another on page 2, and on page 1 if it shows
 * there. Returns 0 when page 2 has another color there. */
static unsigned char recolor(unsigned at, unsigned char from, unsigned char to)
{
    MMMAIN = (unsigned)&dot;
    MMOFF = at;
    MMBANK = BANKP2;
    MMLEN = 1;
    MMCMD = MMFETCH;
    if (dot != from) {
        return 0;
    }
    dot = to;
    MMCMD = MMSTASH;
    MMBANK = BANKP1;
    MMCMD = MMFETCH;
    if (dot == from) {
        dot = to;
        MMCMD = MMSTASH;
    }
    return 1;
}

static void show_star(struct star* p)
{
    signed char* part = (signed char*)p;
    signed char x = part[XHIGH], y = part[YHIGH];       /* over 256 */
    unsigned char column, row;
    unsigned at;

    /* Over 128 it is a pixel. Most steps are shorter than one. */
    column = x;
    column += column;
    if (part[XLOW] < 0) {
        ++column;
    }
    row = y;
    row += row;
    if (part[YLOW] < 0) {
        ++row;
    }
    if (column == p->column && row == p->row) {
        return;
    }
    p->column = column;
    p->row = row;
    if (p->at != NOWHERE) {
        recolor(p->at, NIGHT, SKY);
        p->at = NOWHERE;
    }
    if (y >= (SKYTOP - POLEY) / 2 && y <= (GROUND - 1 - POLEY) / 2 && x >= -POLEX / 2 && x < POLEX / 2) {
        row += POLEY;
        at = rowat[row] + POLEX;
        at += x;
        at += x;
        if (part[XLOW] < 0) {
            ++at;
        }
        if (recolor(at, SKY, NIGHT)) {
            p->at = at;
        }
    }
}

static void turn_sky(unsigned char i)
{
    static struct star* next = stars;
    struct star* p;
    signed char* part;

    p = next;
    for (; i; --i) {
        part = (signed char*)p;
        p->x += part[YHIGH];
        p->y -= part[XHIGH];
        show_star(p);
        ++p;
        if (p == stars + SPARKS) {
            p = stars;
        }
    }
    next = p;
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

/* Its brightness: it flares up, and burns out at the end. */
static void burn(unsigned char fade)
{
    unsigned char i;

    for (i = 0; i < 4; ++i) {
        k_setpal(METEOR + i, meteor[fade][i]);
    }
}

static void move_meteor(void)
{
    const unsigned char* f;

    if (dark != 0) {
        if (finale) {
            return;
        }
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

/* Santa flies across the greeting, now and then and from either side, both by
 * chance. He stays above the star on the tree, in rows that nothing else moves
 * in. One copy from page 2 erases the whole team, and another draws it from one
 * of BEATS pictures. They are made in the last steps before a flight, in
 * three each, for the side it comes from: to fly to the left the sprites are mirrored
 * and lined up the other way. */
#define TEAM    6       /* sprites: the sleigh's two, and four reindeer */
#define TEAMW   (TEAM * 16)
#define TEAMH   22      /* rows, with the ups and downs of the flight */
#define BEATS   16
#define TEAMSIZE (TEAMW * TEAMH)
#define FLIGHT  2       /* columns a step, 30 steps a second */
#define SOON    90      /* steps to the first flight, at least */
#define REST    300     /* steps from one flight to the next, at least; the */
#define CHANCE  8       /* most is REST + 255 * CHANCE */
static int santa;
static unsigned char leftward;
static unsigned resting;

/* Choose the time and the side of the next flight. */
static void plan_santa(unsigned rest, unsigned char chance)
{
    resting = rest + (unsigned)k_rnd() * chance;
    leftward = k_rnd() & 0x10;
    santa = leftward ? (int)WIDTH : -TEAMW;
}

/* Where the picture for a beat is. */
static unsigned team_at(unsigned char beat)
{
    if (beat < BEATS / 2) {
        return TEAMAT + beat * TEAMSIZE;
    }
    return TEAMAT2 + (beat - BEATS / 2) * TEAMSIZE;
}

/* Make the picture for a beat in SHARE steps, as one would take two ticks: the
 * sleigh on page 2, where the team flies, then the reindeer, and then keep the
 * picture and put the scene back from page 1, where the team is not. */
#define SHARE   3
#define MAKING  (BEATS * SHARE)
static void picture_team(unsigned char beat, unsigned char share)
{
    static const unsigned char sway[BEATS] = { 1, 1, 2, 3, 4, 5, 5, 6, 6, 5, 5, 4, 3, 2, 1, 1 };
    static int x, ahead;
    static unsigned char flip;
    unsigned char i, y;

    if (share == 0) {
        mm_rect(BANKP2, 0, WIDTH, BANKTX, team_at(beat), TEAMW, TEAMW, TEAMH);
        mm_rect(BANKP1, 0, WIDTH, BANKP2, 0, WIDTH, WIDTH, TEAMH);
        return;
    }
    BANKSEL = BANKP2;
    if (share == SHARE - 1) {
        mm_fill(BANKP2, 0, TEAMH * WIDTH, 0);
        /* From the back of the sleigh to Rudolph. Each reindeer is a little ahead
         * of the one behind, also up and down. */
        x = leftward ? TEAMW - 16 : 0;
        ahead = leftward ? -16 : 16;
        flip = leftward ? SPRFLIPH : 0;
        y = sway[beat];
        k_sprdraw(SLEIGH, x, y, A_SANTA + flip);
        x += ahead;
        k_sprdraw(SLEIGH + 1, x, y, A_SANTA + flip);
    } else {
        for (i = TEAM - 2; i; --i) {
            ++beat;
            x += ahead;
            k_sprdraw(beat & 1 ? DEER : DEER + 1, x, sway[beat & (BEATS - 1)], (i == 1 ? A_LEAD : A_DEER) + flip);
        }
    }
    BANKSEL = BANKP1;
}

static void move_santa(void)
{
    static unsigned char step;
    static unsigned char beat = BEATS - 1, share = SHARE;       /* of the picture made last */
    static unsigned from, len;          /* the columns of the page he covers */
    unsigned skip;

    if (resting != 0) {
        /* Page 2 must not be left with half a picture. */
        if (until < LASTCALL && resting > MAKING) {
            return;             /* he takes the train */
        }
        --resting;
        if (resting < MAKING) {
            if (share == 0) {
                share = SHARE;
                beat = (beat - 1) & (BEATS - 1);
            }
            --share;
            picture_team(beat, share);
        }
        return;
    }
    if (len != 0) {
        mm_rect(BANKP2, from, WIDTH, BANKP1, from, WIDTH, len, TEAMH);
        len = 0;
    }
    santa += leftward ? -FLIGHT : FLIGHT;
    if (santa <= -TEAMW || santa >= (int)WIDTH) {
        plan_santa(REST, CHANCE);
        return;
    }
    ++step;
    skip = 0;
    len = TEAMW;
    if (santa < 0) {
        from = 0;
        skip = -santa;
        len -= skip;
    } else {
        from = santa;
        if (from > WIDTH - TEAMW) {
            len = WIDTH - from;
        }
    }
    mm_rectkey(BANKTX, team_at((step >> 2) & (BEATS - 1)) + skip, TEAMW, BANKP1, from, WIDTH, len, TEAMH, 0);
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

/* The rest of the opening. */
#pragma paged

/* The picture of a shooting star. */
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

/* Load the sprites and the colors of their palette rows. */
static void load_sprites(void)
{
    unsigned char i, j, rgba[4];

    for (i = 0; i < PICTURES; ++i) {
        k_sprput(i, art[i]);
    }
    for (i = 0; i < KINDS; ++i) {
        for (j = 0; j < 5; ++j) {
            k_setpal(A_BALL + (i << 4) + 1 + j, paint[i][j]);
        }
    }
    for (i = 0; i < 3; ++i) {
        for (j = 0; j < COATS; ++j) {
            k_setpal(A_DEER + (i << 4) + 1 + j, coat[i][j]);
        }
    }
    rgba[3] = 255;
    for (i = 0; i < GRAYS; ++i) {
        for (j = 0; j < 3; ++j) {
            rgba[0] = rgba[1] = rgba[2] = gray[i][j];
            k_setpal(A_SMOKE + (i << 4) + 1 + j, rgba);
        }
    }
}

static unsigned char scene_file;        /* its handle: a paged call changes the register */

/* Read the next len bytes of the scene to an offset of a bank. The room of the
 * songs is free as yet. Returns 0 when the file has no more. */
static unsigned char read_scene(unsigned char bank, unsigned at, unsigned len)
{
    unsigned n;

    FILEREG(2) = scene_file;
    FILEREG(6) = (unsigned)score;
    FILEREG(7) = (unsigned)score >> 8;
    MMMAIN = (unsigned)score;
    MMBANK = bank;
    n = 256;
    for (; len; len -= n) {
        if (len < 256) {
            n = len;
        }
        FILEREG(8) = n;
        FILEREG(9) = n >> 8;
        FILECMD = 2;            /* read */
        if (FILEERR || FILEREG(8) + (FILEREG(9) << 8) != n) {
            return 0;
        }
        MMOFF = at;
        MMLEN = n;
        MMCMD = MMSTASH;
        at += n;
    }
    return 1;
}

/* Show the curtain, and set the scene on page 2 behind it. Returns 0 when the
 * scene cannot be read. */
static unsigned char draw(void)
{
    unsigned char i;
    unsigned at;

    if (!file_open(SCENEFILE)) {
        return 0;
    }
    scene_file = FILEREG(2);
    if (!read_scene(BANKTX, HEMAT, HEMSIZE)) {
        return 0;
    }
    for (i = 0; i < CLOTHS; ++i) {
        k_setpal(A_CLOTH + 1 + i, colors[COLORS + MORE + i]);
    }
    mm_rect(BANKTX, HEMAT, 0, BANKP1, 0, WIDTH, WIDTH, ROWS);
    hang(SHUT);
    k_graph();
    k_frame();
    for (i = 0; i < COLORS; ++i) {
        k_setpal(SKY + i, colors[i]);
    }
    k_setpal(CORE, colors[WHITE - SKY]);
    for (i = 0; i < MORE; ++i) {
        k_setpal(STEEL + i, colors[COLORS + i]);
    }
    blink(0);
    pulse(0);
    sparkle(0);
    load_sprites();
    draw_tail();
    BANKSEL = BANKP1;
    if (!read_scene(BANKP2, 0, PAGESIZE) || !read_scene(BANKTX, RODSAT, RODSSIZE) ||
        !read_scene(BANKP1, TAILAT, CARSIZE) || !read_scene(BANKP2, TAILAT, CARSIZE) ||
        !read_scene(BANKTX, ROOMAT, CARSIZE)) {
        return 0;
    }
    FILEREG(2) = scene_file;
    FILECMD = 4;                /* close */
    at = 0;
    for (i = 0; i < GROUND; ++i) {
        rowat[i] = at;
        at += WIDTH;
    }
    for (i = 0; i < SPARKS; ++i) {
        stars[i].x = spark[i][0] * FINE;
        stars[i].y = spark[i][1] * FINE;
        stars[i].at = NOWHERE;
        stars[i].row = 128;             /* no star is there, so it is drawn */
        show_star(&stars[i]);
    }
    set_rods();
    return 1;
}

#pragma resident

/* Count until down, once a tick. First its song has to be added up, a note a
 * tick, so that no tick is late. */
static const unsigned char* sheet;      /* the next note to add, 0 for none */
static unsigned beats, spent;
static void count_down(void)
{
    if (sheet) {
        if (sheet[1]) {
            beats += sheet[1];
            sheet += 2;
            ++spent;
        } else {
            until = beats * song_tempo - spent;
            sheet = 0;
        }
    } else if (until != 0 && until != NOTYET) {
        --until;
    }
}

/* Start the song at a place in the order. */
static void start_song(unsigned char at)
{
    carol_start(order[at]);
    finale = at + 1 == songs;
    if (at + 2 == songs) {
        sheet = parts[0].at;
    } else if (songs == 1) {
        until = 0;              /* the next train is the last one */
    }
}

#pragma paged

/* Read the number of songs: nothing, or -n and 1 to 20. Returns 0 when it is
 * something else. */
static unsigned char read_songs(int argc, char* argv[])
{
    const char* s;
    unsigned n;

    if (argc < 2) {
        return 1;
    }
    s = argv[1];
    if (argc != 3 || s[0] != '-' || s[1] != 'n' || s[2]) {
        return 0;
    }
    n = 0;
    for (s = argv[2]; *s; ++s) {
        if (*s < '0' || *s > '9') {
            return 0;
        }
        n = n * 10 + (*s - '0');
        if (n > SONGS) {
            return 0;
        }
    }
    songs = n;
    return n != 0;
}

#pragma resident

#define OUTSIDE 0       /* SNDROOM: no room */
#define FULL    15      /* SNDVOL and SMPVOL: as loud as it was recorded */

static unsigned char tick, last;        /* the ticks of this pass and the last one with music */
static signed char owed;        /* ticks that the music is behind */

/* A pass with much to draw takes more than a tick. Play the ticks that it
 * missed, so that the music keeps its time. Returns 1 when the song is over. */
static unsigned char catch_up(void)
{
    owed += (signed char)(tick - last);
    last = tick;
    while (owed > 0) {
        --owed;
        if (carol_tick()) {
            return 1;
        }
    }
    return 0;
}

int main(int argc, char* argv[])
{
    unsigned char at = 0, pause = 0, ticks = 0, step = 0, turn = 0, puffs = 2, closed = CLOSED;

    if (!read_songs(argc, argv)) {
        k_print("usage: xmas [-n songs], 1 to 20\n");
        return 1;
    }
    if (!draw()) {
        k_text();
        k_print("xmas: cannot read the scene\n");
        return 1;
    }
    carol_open();
    plan_santa(SOON, 4);        /* the first flight comes earlier */
    k_frame();
    /* The recording plays by itself. Without it the music starts
     * when the curtain is up. */
    SNDROOM = OUTSIDE;
    SNDVOL = FULL;
    SMPVOL = FULL;
    k_wavplay("/bin/whistle.mp3");
    began = ticked();
    for (;;) {
        TMRHALT = 0;
        TMRSTAT = 0;
        count_down();
        if (wait) {
            if (wait > 1) {
                --wait;
            } else if (edge == 0 && !(SMPCTL & SMPBUSY)) {
                wait = 0;
                SNDROOM = VENUE;
                SNDVOL = LOUD;
                start_song(0);
                last = TMRCNT;
            }
        } else if (pause) {
            if (--pause == 0) {
                if (falling) {
                    break;              /* the curtain is down and the room silent */
                }
                start_song(at);
                last = TMRCNT;
            }
        } else if (over || carol_tick() || ((tick = TMRCNT) != ++last && catch_up())) {
            pause = FADED;
            if (!over && ++at == songs) {
                over = 1;
            }
            if (over) {
                pause = 0;
                if (songs > 1 || parked) {
                    falling = 1;
                    pause = RUNGOUT;
                }
            }
        }
        if (++ticks == STEP) {
            ticks = 0;
            blink(++step);
        } else if (ticks == 10) {
            sparkle(step);
        }
        /* The sky and the train take the odd ticks. Of every six, the smoke has
         * the second, the garland the fourth and the lights the last. Two stars
         * go with each of those two, and one with every other step of the train,
         * when the glow does not change, so that few delay a tick. */
        if (++turn & 1) {
            if (falling) {
                if (!parked) {
                    move_train();
                }
                hang(edge < SHUT ? edge + PULL : SHUT);     /* over the train */
            } else {
                move_train();
                if (edge == 0) {
                    move_meteor();
                    move_santa();
                } else if (closed != 0) {
                    closed -= 2;
                } else {
                    hang(edge - PULL);
                }
            }
            if ((turn & 7) == 1) {
                pulse(turn >> 3);
            } else if ((turn & 2) && edge == 0) {
                turn_sky(1);
            }
        } else if (++puffs == 3) {
            puffs = 0;
            if (edge == 0 || falling) {
                move_smoke();
            }
        } else {
            turn_sky(2);
        }
        k_frame();
        if (KEYLAT & 0x80) {
            break;
        }
    }
    k_wavstop();
    carol_close();
    KEYLAT = 0;
    k_text();
    return 0;
}

