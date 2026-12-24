/* xmas.c: a Christmas tree with blinking lights, a train and music, from C
 * (ADR 0115).
 *
 * Run it from the OS shell as `xmas`. It draws the scene and
 * plays whistle.mp3, a minute of a steam train coming near, while its own
 * train slowly pulls in. Then it plays the songs of carols.h in a random order.
 * A curtain lifts at the start and falls after the last song, which ends the
 * show. Any key ends it early.
 *
 * The lights are in four color groups, each with its own palette slot, so they
 * blink by k_setpal and nothing is drawn again. The garlands, the tinsel, the
 * star on the tree and the Christmas star in the sky shine the same way.
 *
 * Hires page 2 is never shown. It holds a clean copy of the scene, and in the
 * rows of the track the whole train on plain snow. The train moves by copying
 * those rows to page 1 as one rectangle, a column further left. As it rolls, the
 * driver rods in that picture are changed for the next of 16 small ones, and
 * steam comes from its whistle when the recording has one.
 * Shooting stars are drawn over the sky with a see-through copy and erased from
 * page 2. The other stars go slowly round the pole, on both pages.
 *
 * Eleven sprites (ADR 0119) are the balls on the tree, its star, the smoke, and
 * Santa with his reindeer, who fly past the greeting. A palette row colors each
 * kind of ball and each gray of the smoke, so they share pictures. All the smoke is erased by one copy from page 2, and then
 * drawn again.
 *
 * What runs only at the start or at the end is paged: built by mcc, it stays in
 * the program's file until it is called (ADR 0131). The opening is what draws
 * the scene, and the curtain is for the start and the finale. What runs in
 * between stays in memory, so the show never waits for the file. cc65 knows no
 * paging and leaves all of it in memory. */

#pragma resident

#include <string.h>
#include <go65.h>
#include "carols.h"

/* Ordinary locals are the fast kind for mcc, and cc65 makes them static, its
 * fast kind (see carols.h). Those that keep a value from call to call say
 * static. */
#pragma static-locals (push, on)

#define MMSTASH 0       /* MMCMD: main memory to a bank */
#define MMFILLUP 2      /* MMCMD: fill in a bank */
#define MMCOPY  4       /* MMCMD: bank to bank */
#define BANKTX  1       /* the text bank, whose free part keeps pictures: */
#define RODSAT  0x7800u /* the driver rods (TURNS), */
#define BAREAT  0x9300u /* the drivers without them */
#define HEMAT   0x9500u /* the hem of the curtain, */
#define TEAMAT  0xA900u /* half the pictures of Santa's team, */
#define TEAMAT2 0x3000u /* and the rest, where turned sprites would be */
#define BANKP1  2       /* BANKSEL: hires page 1, shown */
#define BANKP2  3       /* hires page 2, the clean copy */
#define WIDTH   320u
#define ROWS    200u
#define CX      160
#define GROUND  154     /* first row of snow */
#define RAIL    196     /* top row of the rail */
#define STEP    18      /* ticks between changes of the lights, a multiple of 6 */
#define GROUPS  4

/* Palette slots from 16 up, so the text colors stay as they are. */
#define SKY     16
#define SNOW    17
#define GREEN   18
#define EDGE    19      /* shaded lower edge of a tier */
#define TRUNK   20
#define TIP     21      /* bough tips, in the light */
#define GIFTRED 22
#define GIFTBLU 23
#define GIFTPUR 24
#define GOLD    25
#define WHITE   26
#define BLACK   27
#define IRON    28      /* boiler, tender and rail */
#define RED     29      /* cab and caboose */
#define GLOOM   30      /* the shade between boughs */
#define WOOD    31      /* flatcar decks and ties */
#define LIGHTS  32      /* one slot a group */
#define METEOR  36      /* four shades, head to tail */
#define HALO    40      /* the Christmas star: outer glow, */
#define GLOW    41      /* inner glow, */
#define RAY     42
#define CORE    43      /* and white middle */

#define BEADS   44      /* the garland's two */
#define TINSEL  46      /* and the tinsel's two */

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

/* The bright and dim color of the garland and of the tinsel. Each has two
 * slots, which trade colors. */
static const unsigned char glitter[2][2][4] = {
    { { 255, 214, 90, 255 }, { 176, 120, 24, 255 } },
    { { 250, 252, 255, 255 }, { 132, 144, 166, 255 } }
};

/* Sprites, in the order of art[], and their palette rows, times 16. */
#define BALL    0       /* plain, then striped */
#define TOPSTAR 2
#define PUFF    3       /* four, growing */
#define SLEIGH  7       /* two, side by side, with Santa in it */
#define DEER    9       /* two, for the gallop */
#define PICTURES 11
#define A_BALL  0x30    /* three rows */
#define KINDS   3
#define A_STAR  0x60
#define STEEL   100     /* the driver rods: a free color of the star's row */
#define NIGHT   101     /* and the stars in the sky: another */
#define ROCK    102     /* the mountains, */
#define SNOWCAP 103     /* their snow in the light */
#define SHADED  104     /* and in the shade, */
#define FIR     105     /* and the trees below */
#define A_SMOKE 0x70    /* five rows */
#define GRAYS   5
#define A_DEER  0xC0
#define A_LEAD  0xD0    /* Rudolph */
#define A_SANTA 0xE0
static const unsigned char art[PICTURES][128] = {
    { /* BALL, plain */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x05, 0x55, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x22, 0x22, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x22, 0x22, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x23, 0x33, 0x22, 0x22, 0x10, 0x00,
        0x00, 0x00, 0x23, 0x33, 0x22, 0x22, 0x10, 0x00,
        0x00, 0x02, 0x22, 0x22, 0x22, 0x22, 0x11, 0x00,
        0x00, 0x02, 0x22, 0x22, 0x22, 0x22, 0x11, 0x00,
        0x00, 0x00, 0x22, 0x22, 0x22, 0x21, 0x10, 0x00,
        0x00, 0x00, 0x12, 0x22, 0x22, 0x11, 0x10, 0x00,
        0x00, 0x00, 0x01, 0x12, 0x11, 0x11, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x11, 0x11, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* BALL + 1, striped */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x05, 0x55, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x22, 0x22, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x22, 0x22, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x23, 0x33, 0x22, 0x22, 0x10, 0x00,
        0x00, 0x00, 0x53, 0x33, 0x52, 0x22, 0x50, 0x00,
        0x00, 0x02, 0x55, 0x55, 0x55, 0x55, 0x51, 0x00,
        0x00, 0x02, 0x55, 0x55, 0x55, 0x55, 0x51, 0x00,
        0x00, 0x00, 0x22, 0x52, 0x22, 0x51, 0x10, 0x00,
        0x00, 0x00, 0x12, 0x22, 0x22, 0x11, 0x10, 0x00,
        0x00, 0x00, 0x01, 0x12, 0x11, 0x11, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x11, 0x11, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* TOPSTAR */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x22, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x22, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x22, 0x00, 0x00, 0x00,
        0x01, 0x11, 0x11, 0x12, 0x32, 0x11, 0x11, 0x11,
        0x00, 0x11, 0x22, 0x23, 0x33, 0x22, 0x21, 0x10,
        0x00, 0x00, 0x12, 0x33, 0x33, 0x32, 0x10, 0x00,
        0x00, 0x00, 0x01, 0x23, 0x33, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x22, 0x32, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x22, 0x12, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x21, 0x01, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x11, 0x10, 0x00, 0x11, 0x10, 0x00,
        0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x10, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* PUFF, new */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x21, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x23, 0x32, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x33, 0x32, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x23, 0x22, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x22, 0x22, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x12, 0x22, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x11, 0x00, 0x00, 0x00,
    },
    { /* PUFF + 1 */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x22, 0x22, 0x10, 0x00,
        0x00, 0x00, 0x02, 0x22, 0x33, 0x32, 0x21, 0x00,
        0x00, 0x00, 0x23, 0x32, 0x33, 0x32, 0x21, 0x00,
        0x00, 0x02, 0x33, 0x32, 0x33, 0x22, 0x21, 0x00,
        0x00, 0x02, 0x23, 0x22, 0x22, 0x22, 0x21, 0x00,
        0x00, 0x01, 0x22, 0x22, 0x22, 0x22, 0x21, 0x00,
        0x00, 0x00, 0x12, 0x22, 0x11, 0x11, 0x10, 0x00,
        0x00, 0x00, 0x01, 0x11, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* PUFF + 2 */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x02, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x33, 0x22, 0x10, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x33, 0x32, 0x21, 0x00,
        0x00, 0x00, 0x00, 0x22, 0x33, 0x32, 0x22, 0x10,
        0x00, 0x02, 0x22, 0x22, 0x33, 0x22, 0x22, 0x10,
        0x00, 0x23, 0x33, 0x22, 0x22, 0x22, 0x22, 0x10,
        0x00, 0x23, 0x33, 0x22, 0x22, 0x33, 0x21, 0x00,
        0x00, 0x23, 0x32, 0x22, 0x23, 0x33, 0x22, 0x10,
        0x00, 0x22, 0x22, 0x22, 0x22, 0x32, 0x22, 0x10,
        0x00, 0x12, 0x22, 0x22, 0x12, 0x22, 0x22, 0x10,
        0x00, 0x01, 0x11, 0x11, 0x01, 0x22, 0x21, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x10, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* PUFF + 3, old */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x21, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x33, 0x22, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x03, 0x33, 0x32, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x23, 0x33, 0x32, 0x22, 0x10, 0x00,
        0x00, 0x00, 0x22, 0x33, 0x22, 0x22, 0x10, 0x00,
        0x00, 0x22, 0x22, 0x22, 0x22, 0x22, 0x21, 0x00,
        0x02, 0x33, 0x32, 0x22, 0x22, 0x33, 0x32, 0x10,
        0x02, 0x33, 0x32, 0x22, 0x22, 0x33, 0x32, 0x21,
        0x02, 0x33, 0x22, 0x33, 0x32, 0x23, 0x22, 0x21,
        0x02, 0x22, 0x22, 0x33, 0x32, 0x22, 0x22, 0x21,
        0x01, 0x22, 0x22, 0x33, 0x22, 0x22, 0x22, 0x10,
        0x00, 0x11, 0x12, 0x22, 0x22, 0x22, 0x11, 0x00,
        0x00, 0x00, 0x01, 0x22, 0x22, 0x21, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x11, 0x11, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* SLEIGH, back */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x22,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x22, 0x22,
        0x00, 0x00, 0x66, 0x60, 0x00, 0x30, 0x33, 0x33,
        0x00, 0x06, 0x66, 0x66, 0x00, 0x00, 0x44, 0x74,
        0x00, 0x66, 0x66, 0x66, 0x60, 0x00, 0x34, 0x44,
        0x00, 0x66, 0x66, 0x66, 0x66, 0x02, 0x33, 0x33,
        0x50, 0x66, 0x66, 0x66, 0x66, 0x02, 0x22, 0x33,
        0x55, 0x66, 0x66, 0x66, 0x62, 0x22, 0x22, 0x22,
        0x05, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22,
        0x05, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22,
        0x00, 0x25, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55,
        0x00, 0x02, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22,
        0x00, 0x00, 0x50, 0x00, 0x00, 0x05, 0x00, 0x00,
        0x50, 0x00, 0x50, 0x00, 0x00, 0x05, 0x00, 0x00,
        0x05, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55,
    },
    { /* and front */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x30, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x30, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x30, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x32, 0x22, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x22, 0x24, 0x41, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x22, 0x20, 0x00, 0x05, 0x55, 0x00, 0x00, 0x00,
        0x22, 0x00, 0x00, 0x25, 0x05, 0x00, 0x00, 0x00,
        0x52, 0x22, 0x22, 0x20, 0x00, 0x00, 0x00, 0x00,
        0x22, 0x22, 0x22, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x50, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x50, 0x00, 0x00, 0x05, 0x50, 0x00, 0x00,
        0x55, 0x55, 0x55, 0x55, 0x55, 0x00, 0x00, 0x00,
    },
    { /* DEER, stretched */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x03, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x33, 0x03,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x03, 0x30,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x30, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x22, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x22, 0x20,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x22, 0x25,
        0x30, 0x22, 0x22, 0x22, 0x22, 0x22, 0x20, 0x00,
        0x44, 0x22, 0x24, 0x22, 0x22, 0x24, 0x44, 0x44,
        0x00, 0x22, 0x24, 0x22, 0x22, 0x20, 0x00, 0x00,
        0x00, 0x22, 0x22, 0x22, 0x22, 0x22, 0x00, 0x00,
        0x02, 0x21, 0x00, 0x00, 0x00, 0x01, 0x22, 0x00,
        0x01, 0x10, 0x00, 0x00, 0x00, 0x00, 0x11, 0x00,
        0x11, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x10,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* DEER + 1, legs together */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x03, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x30, 0x33, 0x03,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x33, 0x03, 0x30,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x30, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x22, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x22, 0x20,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x22, 0x25,
        0x30, 0x22, 0x22, 0x22, 0x22, 0x22, 0x20, 0x00,
        0x44, 0x22, 0x24, 0x22, 0x22, 0x24, 0x44, 0x44,
        0x00, 0x22, 0x24, 0x22, 0x22, 0x20, 0x00, 0x00,
        0x00, 0x22, 0x22, 0x22, 0x22, 0x22, 0x00, 0x00,
        0x00, 0x02, 0x21, 0x00, 0x12, 0x20, 0x00, 0x00,
        0x00, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x11, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    }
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
#define TRAINY  4
#define TRAINW  292     /* columns, with one of snow behind to erase the tail */
#define BAND    158     /* first row the train covers, all snow behind it */
#define BANDROWS 38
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

/* Presents on the flatcars: left column, top row, width, height and paper.
 * Each stands on its deck. */
#define GIFTS   6
static const unsigned gift[GIFTS][5] = {
    { 111, 163, 21, 19, GIFTRED }, { 134, 169, 15, 13, GIFTBLU },
    { 157, 168, 15, 14, GIFTBLU }, { 174, 161, 21, 21, GIFTPUR },
    { 203, 164, 21, 18, GIFTBLU }, { 226, 169, 15, 13, GIFTRED }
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

/* Its glow swells and fades through these colors: halo, glow and rays. */
#define PULSES  5
static const unsigned char shine[PULSES][3][4] = {
    { { 18, 26,  62, 255 }, { 34, 46,  88, 255 }, { 176, 190, 226, 255 } },
    { { 21, 30,  70, 255 }, { 44, 57, 102, 255 }, { 196, 208, 236, 255 } },
    { { 25, 35,  79, 255 }, { 56, 70, 118, 255 }, { 216, 226, 244, 255 } },
    { { 29, 41,  88, 255 }, { 69, 84, 136, 255 }, { 236, 242, 250, 255 } },
    { { 33, 47,  98, 255 }, { 82, 99, 154, 255 }, { 252, 253, 255, 255 } }
};

#pragma paged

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

/* The driver rods. For each of TURNS places of the wheels there is a picture of
 * the drivers in bank 1. One goes into the train's picture on page 2 as
 * the train moves, so the train itself still moves as one rectangle. */
#define TURNS   16
#define ROLL    2       /* columns the train rolls from one to the next */
#define RODX    28      /* the part of the train that changes */
#define RODY    181
#define RODW    38
#define RODH    11
#define RODAT   ((RODY + TRAINY) * WIDTH + RODX)
#define AXLE    186     /* row of the drivers' axles */
#define RODSIZE (RODH * RODW)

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

/* The curtain, as in a theater, lifts to the top before the train starts and
 * comes down after the last song. Its folds are the same in every row, so only
 * its hem moves: a fringe of gold that hangs in swags. Its lower edge is at
 * row edge, or SHUT when it hides everything, or 0 when it is up. */
#define A_CLOTH 0xF0
#define FRINGES (A_CLOTH + 6)   /* the first of the golds */
#define FOLDW   20      /* columns in a fold */
#define SWAGW   40      /* and in a swag of the hem */
#define HEMH    16
#define SHUT    206
#define PULL    2       /* rows a step */
#define CLOSED  60      /* ticks before it lifts */
static unsigned char edge;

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

/* The night sky turns. Each step moves three of the stars by 1/256 of a radian,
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

static void turn_sky(void)
{
    static struct star* next = stars;
    struct star* p;
    signed char* part;
    unsigned char i;

    p = next;
    for (i = 3; i; --i) {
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
 * of BEATS pictures. They are made in the last steps before a flight, one a
 * step, for the side it comes from: to fly to the left the sprites are mirrored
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

/* Draw the team on page 2, where it flies, keep the picture, and put the scene
 * back from page 1, where the team is not. */
static void picture_team(unsigned char beat)
{
    static const unsigned char sway[BEATS] = { 1, 1, 2, 3, 4, 5, 5, 6, 6, 5, 5, 4, 3, 2, 1, 1 };
    unsigned char i, y, flip;
    unsigned to;
    int x, ahead;

    to = team_at(beat);
    mm_fill(BANKP2, 0, TEAMH * WIDTH, 0);
    BANKSEL = BANKP2;
    /* From the back of the sleigh to Rudolph. Each reindeer is a little ahead of
     * the one behind, also up and down. */
    x = leftward ? TEAMW - 16 : 0;
    ahead = leftward ? -16 : 16;
    flip = leftward ? SPRFLIPH : 0;
    y = sway[beat];
    k_sprdraw(SLEIGH, x, y, A_SANTA + flip);
    x += ahead;
    k_sprdraw(SLEIGH + 1, x, y, A_SANTA + flip);
    for (i = TEAM - 2; i; --i) {
        ++beat;
        x += ahead;
        k_sprdraw(beat & 1 ? DEER : DEER + 1, x, sway[beat & (BEATS - 1)], (i == 1 ? A_LEAD : A_DEER) + flip);
    }
    BANKSEL = BANKP1;
    mm_rect(BANKP2, 0, WIDTH, BANKTX, to, TEAMW, TEAMW, TEAMH);
    mm_rect(BANKP1, 0, WIDTH, BANKP2, 0, WIDTH, WIDTH, TEAMH);
}

static void move_santa(void)
{
    static unsigned char step;
    static unsigned from, len;          /* the columns of the page he covers */
    unsigned skip;

    if (resting != 0) {
        if (finale) {
            return;
        }
        --resting;
        if (resting < BEATS) {
            picture_team(resting);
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

/* Show the curtain, and set the scene on page 2 behind it. */
static void draw(void)
{
    unsigned char i;
    unsigned at;

    for (i = 0; i < CLOTHS; ++i) {
        k_setpal(A_CLOTH + 1 + i, colors[COLORS + MORE + i]);
    }
    make_curtain();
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
}

#pragma resident

#define OUTSIDE 0       /* SNDROOM: no room */
#define FULL    15      /* SNDVOL and SMPVOL: as loud as it was recorded */

int main(void)
{
    unsigned char at = 0, pause = 0, ticks = 0, step = 0, turn = 0, puffs = 2, closed = CLOSED;

    draw();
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
        if (wait) {
            if (wait > 1) {
                --wait;
            } else if (edge == 0 && !(SMPCTL & SMPBUSY)) {
                wait = 0;
                SNDROOM = VENUE;
                SNDVOL = LOUD;
                carol_start(order[0]);
            }
        } else if (pause) {
            if (--pause == 0) {
                if (falling) {
                    break;              /* the curtain is down and the room silent */
                }
                carol_start(order[at]);
                finale = at == SONGS - 1;
            }
        } else if (carol_tick()) {
            pause = FADED;
            if (++at == SONGS) {
                falling = 1;
                pause = RUNGOUT;
            }
        }
        if (++ticks == STEP) {
            ticks = 0;
            blink(++step);
        } else if (ticks == 10) {
            sparkle(step);
        }
        /* The sky and the train take the odd ticks. Of every six, the smoke has
         * the second, the garland the fourth and the lights the last, and
         * the stars go with those two, so that none delays a tick. */
        if (++turn & 1) {
            move_train();
            if (falling) {
                hang(edge < SHUT ? edge + PULL : SHUT);     /* over the train */
            } else if (edge == 0) {
                move_meteor();
                move_santa();
            } else if (closed != 0) {
                closed -= 2;
            } else {
                hang(edge - PULL);
            }
            if ((turn & 7) == 1) {
                pulse(turn >> 3);
            }
        } else if (++puffs == 3) {
            puffs = 0;
            if (edge == 0 || falling) {
                move_smoke();
            }
        } else {
            turn_sky();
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

#pragma static-locals (pop)
