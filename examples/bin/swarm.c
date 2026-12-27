/* swarm.c: shoot down a swarm of aliens, a sprite game in C (ADR 0119).
 *
 * Run it from the OS shell as `swarm`. In a window the arrows and the space bar
 * are the joystick (ADR 0157): the ship flies while left or right is held, and
 * space fires. In a terminal a key press is one event: left and right (or a and
 * d) set the ship going until the next one, and down (or s) stops it. Three
 * hits, or an alien that lands, end the game; Return plays again, and Esc or q
 * quits.
 *
 * Eight sprites in bank 1 draw everything. An alien has two pictures, for its
 * step. A palette row colors each rank of the swarm, so ranks share pictures,
 * and explosions are one picture, flipped as they burn.
 *
 * Hires page 2 is never shown. It holds the stars, the score and any message.
 * Each frame copies it over page 1, which wipes the old sprites, and draws
 * them all again. The timer gives a frame two ticks of 1/60 s.
 *
 * The aliens move as one, so they are drawn one by one only when a wave
 * begins: into two pictures of the whole swarm, one for each step, in the free
 * part of bank 1. A frame copies one of them, see-through, in a single call,
 * and an alien that is hit is wiped from both. That leaves time to spare in
 * each frame, also for the slower code of mcc (ADR 0123). */

#include <six.h>

#define BANKP1   2              /* BANKSEL: hires page 1, shown */
#define BANKP2   3              /* hires page 2, the background */
#define TICKS2   34100u         /* cycles in 2/60 s */
#define WHITE    15
#define STARS    60

#define COLS     7
#define RANKS    4
#define ALIENS   (COLS * RANKS)
#define GAPX     26             /* from one alien to the next */
#define GAPY     18
#define TOP      20             /* first row of a new swarm */
#define STEPX    3
#define SWARMW   ((COLS - 1) * GAPX + 16)       /* the swarm's picture */
#define SWARMH   ((RANKS - 1) * GAPY + 16)
#define SWARMS   0x7800u        /* the two of them, in bank 1 */
#define BANKTX   1
#define DROP     6
#define SHIPY    178
#define SHIPV    3
#define SHOTV    7
#define BOMBV    3
#define BOMBS    3
#define BOOMS    3
#define BURN     12             /* frames an explosion lasts */
#define LIVES    3

/* Sprite numbers, in the order of art[]. An alien's second picture follows
 * its first. */
#define ALIEN1   0
#define ALIEN2   2
#define SHIP     4
#define BOOM     5
#define SHOT     6
#define BOMB     7
#define PICTURES 8

/* Palette rows, times 16: k_sprdraw's attr. Ranks use 0x10 to 0x40. */
#define A_SHIP   0x50
#define A_BOOM   0x60
#define A_SHOT   0x70
#define A_BOMB   0x80

#define KEY_ESC  0x1B
#define KEY_RET  0x0D

/* What a key did. */
#define PLAY     0
#define QUIT     1
#define LOST     2

/* Colors 1 to 3 of palette rows 1 to 8. */
static const unsigned char shades[8][3][4] = {
    { { 255,  90, 120, 255 }, {  40,   0,  20, 255 }, { 255, 255, 255, 255 } },
    { { 255, 180,  60, 255 }, {  50,  20,   0, 255 }, { 255, 255, 255, 255 } },
    { { 110, 230, 110, 255 }, {   0,  40,   0, 255 }, { 255, 255, 255, 255 } },
    { {  90, 180, 255, 255 }, {   0,  10,  50, 255 }, { 255, 255, 255, 255 } },
    { { 190, 200, 220, 255 }, {  60, 130, 255, 255 }, { 255, 110,  60, 255 } },
    { { 255, 110,  30, 255 }, { 200,  40,  20, 255 }, { 255, 240, 140, 255 } },
    { { 255, 255, 255, 255 }, { 110, 220, 255, 255 }, { 255, 255, 255, 255 } },
    { { 255, 120, 255, 255 }, { 255, 230, 120, 255 }, { 255, 255, 255, 255 } }
};

/* 16x16 pixels, two a byte; 0 is see-through. */
static const unsigned char art[][128] = {
    { /* ALIEN1, frame 0 */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x10, 0x00, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x00, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x11, 0x11, 0x11, 0x11, 0x00, 0x00,
        0x00, 0x01, 0x13, 0x31, 0x13, 0x31, 0x10, 0x00,
        0x00, 0x11, 0x12, 0x31, 0x13, 0x21, 0x11, 0x00,
        0x00, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x00,
        0x00, 0x10, 0x11, 0x11, 0x11, 0x11, 0x01, 0x00,
        0x00, 0x10, 0x10, 0x00, 0x00, 0x01, 0x01, 0x00,
        0x00, 0x00, 0x01, 0x10, 0x01, 0x10, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* ALIEN1, frame 1 */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x10, 0x00, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x10, 0x01, 0x00, 0x00, 0x10, 0x01, 0x00,
        0x00, 0x10, 0x11, 0x11, 0x11, 0x11, 0x01, 0x00,
        0x00, 0x11, 0x13, 0x31, 0x13, 0x31, 0x11, 0x00,
        0x00, 0x11, 0x12, 0x31, 0x13, 0x21, 0x11, 0x00,
        0x00, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x00,
        0x00, 0x00, 0x11, 0x11, 0x11, 0x11, 0x00, 0x00,
        0x00, 0x00, 0x10, 0x00, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* ALIEN2, frame 0 */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x11, 0x11, 0x10, 0x00, 0x00,
        0x00, 0x01, 0x11, 0x11, 0x11, 0x11, 0x10, 0x00,
        0x00, 0x11, 0x33, 0x11, 0x11, 0x33, 0x11, 0x00,
        0x00, 0x11, 0x23, 0x11, 0x11, 0x32, 0x11, 0x00,
        0x00, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x00,
        0x00, 0x00, 0x11, 0x01, 0x10, 0x11, 0x00, 0x00,
        0x00, 0x01, 0x10, 0x00, 0x00, 0x01, 0x10, 0x00,
        0x00, 0x00, 0x11, 0x00, 0x00, 0x11, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* ALIEN2, frame 1 */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x11, 0x11, 0x10, 0x00, 0x00,
        0x00, 0x01, 0x11, 0x11, 0x11, 0x11, 0x10, 0x00,
        0x00, 0x11, 0x33, 0x11, 0x11, 0x33, 0x11, 0x00,
        0x00, 0x11, 0x32, 0x11, 0x11, 0x23, 0x11, 0x00,
        0x00, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x00,
        0x00, 0x00, 0x11, 0x01, 0x10, 0x11, 0x00, 0x00,
        0x00, 0x11, 0x00, 0x10, 0x01, 0x00, 0x11, 0x00,
        0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* SHIP */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x03, 0x30, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x03, 0x30, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x11, 0x11, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x12, 0x21, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x12, 0x21, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x12, 0x21, 0x10, 0x00, 0x00,
        0x00, 0x30, 0x01, 0x11, 0x11, 0x10, 0x03, 0x00,
        0x00, 0x10, 0x11, 0x11, 0x11, 0x11, 0x01, 0x00,
        0x00, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x00,
        0x00, 0x11, 0x13, 0x11, 0x11, 0x31, 0x11, 0x00,
        0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x30, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* BOOM */
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x03, 0x00, 0x02, 0x00, 0x00, 0x30, 0x00,
        0x00, 0x00, 0x00, 0x20, 0x00, 0x20, 0x00, 0x00,
        0x00, 0x20, 0x10, 0x00, 0x10, 0x00, 0x02, 0x00,
        0x00, 0x00, 0x01, 0x03, 0x01, 0x01, 0x00, 0x00,
        0x00, 0x01, 0x00, 0x33, 0x30, 0x01, 0x03, 0x00,
        0x02, 0x00, 0x03, 0x33, 0x33, 0x00, 0x00, 0x02,
        0x00, 0x00, 0x13, 0x33, 0x33, 0x10, 0x10, 0x00,
        0x00, 0x10, 0x03, 0x33, 0x33, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x33, 0x30, 0x10, 0x02, 0x00,
        0x00, 0x30, 0x10, 0x03, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x03, 0x00,
        0x00, 0x02, 0x00, 0x01, 0x00, 0x02, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x03, 0x00, 0x00, 0x02, 0x00, 0x30, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* SHOT */
        0x00, 0x00, 0x00, 0x01, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x20, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
    { /* BOMB */
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    },
};

static unsigned char alive[ALIENS];     /* rank by rank, from the top */
static unsigned char left;              /* aliens left */
static int swarmx;                      /* the swarm's top left corner */
static unsigned char swarmy;
static signed char heading;             /* 1 right, -1 left */
static unsigned char pose;              /* 0 or 1, the aliens' picture */
static unsigned char march;             /* frames until the next step */
static unsigned char first, last, low;  /* columns and rank its aliens reach */
static unsigned char incol[COLS], inrank[RANKS];        /* aliens left in each */
static const unsigned char blank[16];

static int shipx;
static signed char shipv;
static unsigned char hurt;              /* frames until the ship is back */
static unsigned char lives;
static char score[6];                   /* five digits: a hit adds to the tens */
static unsigned char wave;

static int shotx;
static unsigned char shoty;             /* 0 when there is no shot */
static int bombx[BOMBS];
static unsigned char bomby[BOMBS];      /* 0 when free */
static int boomx[BOOMS];
static unsigned char boomy[BOOMS];
static unsigned char burn[BOOMS];       /* frames left, 0 when free */
static unsigned char nextboom;
static unsigned char booms;             /* frames until the last one is gone */
static unsigned char bombs;             /* bombs falling */
static unsigned char noise;             /* frames of sound left */

/* Write s at (x, y) on page 2, over a black background. */
static void text(unsigned x, unsigned char y, const char* s)
{
    BANKSEL = BANKP2;
    while (*s) {
        k_hchar(x, y, *s++);
        x += 8;
    }
}

static void draw_score(void)
{
    text(56, 2, score);
}

/* Add tens to the score, digit by digit, which needs no division, and draw only
 * the digits that change. */
static void add_score(unsigned char tens)
{
    char* p = score + 3;
    unsigned x = 56 + 3 * 8;
    unsigned char carry;

    BANKSEL = BANKP2;
    do {
        *p += tens;
        carry = 0;
        if (*p > '9') {
            *p -= 10;
            carry = 1;
        }
        k_hchar(x, 2, *p);
        x -= 8;
        tens = 1;
    } while (carry && p-- != score);
}

static void draw_lives(void)
{
    static char digit[2];

    digit[0] = (char)('0' + lives);
    text(304, 2, digit);
}

/* A fresh page 2: stars and the top line. */
static void background(void)
{
    unsigned char i;

    BANKSEL = BANKP2;
    k_bcls();
    for (i = 0; i < STARS; ++i) {
        unsigned x = k_rnd() + (k_rnd() & 63);
        unsigned char y = 12 + k_rnd() % 186;
        k_hplot(x, y, (i & 3) ? 8 : 7);
    }
    text(8, 2, "SCORE");
    text(248, 2, "SHIPS");
    draw_score();
    draw_lives();
}

/* Draw the whole swarm in both poses on page 1, which the next frame covers,
 * and keep the pictures in bank 1. */
static void picture_swarm(void)
{
    unsigned char step, rank, i, attr, y;
    unsigned at = SWARMS;
    int x;

    BANKSEL = BANKP1;
    for (step = 0; step < 2; ++step) {
        k_bcls();
        y = 0;
        attr = 0x10;
        for (rank = 0; rank < RANKS; ++rank) {
            x = 0;
            for (i = COLS; i; --i) {
                k_sprdraw(((rank & 1) ? ALIEN2 : ALIEN1) + step, x, y, attr);
                x += GAPX;
            }
            y += GAPY;
            attr += 0x10;
        }
        mm_rect(BANKP1, 0, 320, BANKTX, at, SWARMW, SWARMW, SWARMH);
        at += SWARMW * SWARMH;
    }
}

/* Wipe the alien in column c of rank r from both pictures. */
static void wipe(unsigned char c, unsigned char r)
{
    unsigned at = SWARMS + r * (unsigned)(GAPY * SWARMW) + c * GAPX;

    mm_rect(0, (unsigned)blank, 0, BANKTX, at, SWARMW, 16, 16);
    mm_rect(0, (unsigned)blank, 0, BANKTX, at + SWARMW * SWARMH, SWARMW, 16, 16);
}

static void new_wave(void)
{
    unsigned char i;

    picture_swarm();
    first = 0;
    last = COLS - 1;
    low = RANKS - 1;
    for (i = 0; i < COLS; ++i) {
        incol[i] = RANKS;
    }
    for (i = 0; i < RANKS; ++i) {
        inrank[i] = COLS;
    }
    bombs = 0;
    for (i = 0; i < ALIENS; ++i) {
        alive[i] = 1;
    }
    left = ALIENS;
    swarmx = 60;
    swarmy = TOP + (wave < 5 ? wave * 6 : 30);
    heading = 1;
    march = 1;
    shoty = 0;
    for (i = 0; i < BOMBS; ++i) {
        bomby[i] = 0;
    }
}

static void new_game(void)
{
    unsigned char i;

    for (i = 0; i < 5; ++i) {
        score[i] = '0';
    }
    lives = LIVES;
    wave = 0;
    hurt = 0;
    shipx = 152;
    shipv = 0;
    booms = 0;
    for (i = 0; i < BOOMS; ++i) {
        burn[i] = 0;
    }
    background();
    new_wave();
}

/* Sound voice 1 at a period for some frames. */
static void sound(unsigned period, unsigned char frames)
{
    SNDPER = period;
    SNDCTL = SNDON;
    noise = frames;
}

static void explode(int x, unsigned char y)
{
    boomx[nextboom] = x;
    boomy[nextboom] = y;
    burn[nextboom] = BURN;
    booms = BURN;
    if (++nextboom == BOOMS) {
        nextboom = 0;
    }
    sound(9000, 5);
}

/* Copy the background to page 1 and draw every sprite on it. */
static void draw(void)
{
    unsigned char i;
    unsigned skip = first * GAPX;

    BANKSEL = BANKP2;
    k_bcopy();
    BANKSEL = BANKP1;
    if (left) {
        mm_rectkey(BANKTX, (pose ? SWARMS + SWARMW * SWARMH : SWARMS) + skip, SWARMW,
                   BANKP1, swarmy * 320u + swarmx + skip, 320,
                   (last - first) * GAPX + 16, low * GAPY + 16, 0);
    }
    if (shoty) {
        k_sprdraw(SHOT, shotx, shoty, A_SHOT);
    }
    for (i = bombs ? 0 : BOMBS; i < BOMBS; ++i) {
        if (bomby[i]) {
            /* Mirrored every few rows, so the bolt wriggles. */
            k_sprdraw(BOMB, bombx[i], bomby[i], A_BOMB | ((bomby[i] >> 3) & 1));
        }
    }
    if (!hurt && lives) {
        k_sprdraw(SHIP, shipx, SHIPY, A_SHIP);
    }
    for (i = booms ? 0 : BOOMS; i < BOOMS; ++i) {
        if (burn[i]) {
            k_sprdraw(BOOM, boomx[i], boomy[i], A_BOOM | ((burn[i] >> 1) & 3));
        }
    }
}

/* Step the swarm: sideways, or down and about at an edge. Returns LOST when
 * an alien lands. */
static unsigned char move_swarm(void)
{
    int edge;

    if (--march) {
        return PLAY;
    }
    march = left / 5 + 1;       /* fewer are faster */
    pose ^= 1;
    while (!incol[first]) {
        ++first;
    }
    while (!incol[last]) {
        --last;
    }
    while (!inrank[low]) {
        --low;
    }
    if (heading > 0) {
        edge = swarmx + last * GAPX;
        if (edge < 304 - STEPX) {
            swarmx += STEPX;
            return PLAY;
        }
    } else {
        edge = swarmx + first * GAPX;
        if (edge >= STEPX) {
            swarmx -= STEPX;
            return PLAY;
        }
    }
    heading = -heading;
    swarmy += DROP;
    return swarmy + low * GAPY + 10 >= SHIPY ? LOST : PLAY;
}

/* Move the shot and take out the alien it meets. */
static void move_shot(void)
{
    unsigned char c, r, y, col;
    int dx;

    if (!shoty) {
        return;
    }
    if (shoty < 12 + SHOTV) {
        shoty = 0;
        return;
    }
    shoty -= SHOTV;
    if (shoty + 6 < swarmy) {
        return;
    }
    /* The bolt is in the middle two columns of its sprite. */
    dx = shotx + 7 - swarmx;
    if (dx < 0) {
        return;
    }
    c = (unsigned)dx / GAPX;
    if (c >= COLS || dx - c * GAPX > 15) {
        return;
    }
    y = shoty < swarmy ? 0 : shoty - swarmy;
    r = y / GAPY;
    if (r >= RANKS || y - r * GAPY > 10) {
        return;
    }
    col = c;
    c += r * COLS;
    if (!alive[c]) {
        return;
    }
    alive[c] = 0;
    wipe(col, r);
    --left;
    shoty = 0;
    --incol[col];
    --inrank[r];
    add_score(RANKS - r);
    explode(swarmx + col * GAPX, swarmy + r * GAPY);
}

/* Move the bombs, and drop one from the lowest alien of a random column.
 * Returns LOST when the last ship is hit. */
static unsigned char move_bombs(void)
{
    unsigned char i, c;

    for (i = bombs ? 0 : BOMBS; i < BOMBS; ++i) {
        if (!bomby[i]) {
            continue;
        }
        bomby[i] += BOMBV;
        if (bomby[i] > 196) {
            bomby[i] = 0;
            --bombs;
        } else if (!hurt && bomby[i] >= SHIPY - 2 && bombx[i] > shipx - 7 && bombx[i] < shipx + 7) {
            bomby[i] = 0;
            --bombs;
            hurt = 40;
            shipv = 0;
            explode(shipx, SHIPY);
            --lives;
            draw_lives();
            if (!lives) {
                return LOST;
            }
        }
    }
    if (hurt) {
        --hurt;
        return PLAY;
    }
    /* About one a second in the first wave, and more in each later one. */
    if ((k_rnd() & 0x3F) > 1 + wave) {
        return PLAY;
    }
    c = k_rnd() % COLS + (RANKS - 1) * COLS;
    while (!alive[c]) {
        if (c < COLS) {
            return PLAY;
        }
        c -= COLS;
    }
    for (i = 0; i < BOMBS; ++i) {
        if (!bomby[i]) {
            ++bombs;
            bombx[i] = swarmx + (c % COLS) * GAPX;
            bomby[i] = swarmy + (c / COLS) * GAPY + 10;
            break;
        }
    }
    return PLAY;
}

/* Fade explosions and sounds. */
static void fade(void)
{
    unsigned char i;

    if (booms) {
        --booms;
        for (i = 0; i < BOOMS; ++i) {
            if (burn[i]) {
                --burn[i];
            }
        }
    }
    if (noise && !--noise) {
        SNDCTL = SNDPUL;        /* let it go */
    }
}

/* Sleep out the frame's time, then draw and show the next one. Returns the
 * key pressed, or 0. */
static unsigned char show(void)
{
    unsigned char key;

    TMRHALT = 0;
    TMRSTAT = 0;    /* acknowledge, or the next sleep returns at once */
    draw();
    k_frame();
    key = (KEYLAT & 0x80) ? KEYLAT & 0x7F : 0;
    KEYLAT = 0;
    return key;
}

static unsigned char quits(unsigned char key)
{
    return key == KEY_ESC || key == 'q';
}

static void fire(void)
{
    if (!shoty && !hurt) {
        shotx = shipx;
        shoty = SHIPY - 4;
        sound(1200, 2);
    }
}

/* Play until the game is lost or left. The arrows and the space bar are not
 * typed meanwhile, or they would wait for the shell. */
static unsigned char play(void)
{
    unsigned char stick, held = 0;

    JOYCTL = JOYONLY;
    JOYHIT = 0;
    for (;;) {
        unsigned char key = show();

        if (quits(key)) {
            return QUIT;
        }
        switch (key) {
        case 0x08:
        case 'a':
            shipv = -SHIPV;
            break;
        case 0x15:
        case 'd':
            shipv = SHIPV;
            break;
        case 0x0E:
        case 's':
            shipv = 0;
            break;
        case ' ':
            fire();
            break;
        }
        /* A tap may be over before this frame. */
        stick = JOYSTK | JOYHIT;
        JOYHIT = 0;
        if (stick & (JOYLEFT | JOYRIGHT)) {
            shipv = (stick & JOYLEFT) ? -SHIPV : SHIPV;
            held = 1;
        } else if (held) {
            shipv = 0;
            held = 0;
        }
        if (stick & JOYFIRE) {
            fire();
        }
        if (!hurt) {
            shipx += shipv;
            if (shipx < 2) {
                shipx = 2;
            } else if (shipx > 302) {
                shipx = 302;
            }
        }
        fade();
        move_shot();
        if (!left) {
            ++wave;
            new_wave();
        }
        if (move_bombs() == LOST || move_swarm() == LOST) {
            lives = 0;
            draw_lives();
            return LOST;
        }
    }
}

static void setup(void)
{
    unsigned char i, c;

    for (i = 0; i < PICTURES; ++i) {
        k_sprput(i, art[i]);
    }
    for (i = 0; i < 8; ++i) {
        for (c = 0; c < 3; ++c) {
            k_setpal((unsigned char)((i << 4) + 17 + c), shades[i][c]);
        }
    }
    HCHINK = WHITE;
    HCHBACK = 0;
    HCHFLAG = 0x80;
    k_graph();
    TMRPER = TICKS2;
    TMRCTL = TMRRUN;
}

int main(void)
{
    unsigned char key;
    unsigned frames = 1;

    setup();
    new_game();
    text(140, 110, "SWARM");
    text(60, 130, "ARROWS STEER, SPACE FIRES");
    text(92, 150, "ANY KEY STARTS IT");
    /* The frames waited seed the stars and the bombs. */
    while (!(key = show())) {
        ++frames;
    }
    RNDSEED = frames;
    while (!quits(key)) {
        new_game();
        key = play();
        JOYCTL = 0;
        if (key == QUIT) {
            break;
        }
        /* The ship's rows are free now; the swarm may be anywhere above. */
        text(124, 172, "GAME OVER");
        text(88, 186, "RETURN PLAYS AGAIN");
        do {
            key = show();
            fade();
        } while (key != KEY_RET && !quits(key));
    }
    SNDCTL = 0;
    TMRCTL = 0;
    k_text();
    k_cls();
    return 0;
}
