/* lunar.c: a card for the Lunar New Year, with fireworks, a dragon and music
 * (ADR 0167).
 *
 * Run it from the OS shell as `lunar`. Red doors with an upside-down "fortune",
 * which has arrived, slide open on a square at night: the animal of the year cut
 * from gold paper, couplets on both sides, lanterns that swing, fireworks, and a
 * dragon that dances to and fro on the poles of its dancers. Five traditional
 * tunes play, then the doors close. Any key ends it early.
 *
 * The card is for the new year that comes next by the clock, or for the last one
 * while its festival of 15 days goes on. `lunar 2030` shows that of another year,
 * from 2026 to 2060 (ADR 0198).
 *
 * Hires page 2 is never shown. It has the square without what moves. A pass
 * copies the part that the dragon was in over page 1 and draws the dragon again,
 * which takes some three ticks of 1/60 s. The memory manager copies at once, so
 * only the sprites take time.
 *
 * The fireworks are drawn once, in the color of the sky: each has eight rings
 * with a palette slot each. A burst is a strip of colors that slides over the
 * slots, 32 bytes a step.
 *
 * The music must not wait for the picture. So the drawing calls play() again and
 * again, which plays the ticks that have passed. Voice 1 has the tune, which
 * tune.h plays from the tables that abc made (ADR 0178). Voice 2 plucks its note
 * at every beat an octave lower, as players of one tune do, and voice 3 is the
 * drum and the cymbals. */

#include <six.h>
#include <stdio.h>
#include <string.h>
#include <tune.h>
#include <pics.h>
#include <shape.h>
#include "../lib/lunar/animals.h"
#include "../lib/lunar/art.h"
#include "../lib/lunar/tunes.h"

#define BANKTX  1       /* the text bank: palette, sprites, and the leaf of the doors */
#define BANKP1  2       /* BANKSEL: hires page 1, shown */
#define BANKP2  3       /* and page 2, the square */
#define WIDTH   320u
#define ROWS    200

/* Palette slots from 16 up, so the text colors stay as they are. */
#define NIGHT   16
#define GLOW    17      /* three bands over the roofs */
#define ROOF    20
#define TILE    21
#define GOLD    22
#define RED     23
#define SHADE   24      /* of the red */
#define WHITE   25
#define WINDOW  26
#define STONE   27
#define JOINT   28
#define BANNER  29
#define DARK    30
#define OLDGOLD 31
#define FIRE    32      /* eight for each burst */
#define PAINT   0x40    /* the row of the sprites */
#define SHINING 0x50    /* the same for the lanterns, whose light flickers */
static const unsigned char colors[16][4] = {
    { 14, 12, 40, 255 }, { 52, 20, 62, 255 }, { 104, 34, 66, 255 }, { 168, 62, 58, 255 },
    { 26, 16, 34, 255 }, { 30, 96, 74, 255 }, { 250, 200, 70, 255 }, { 196, 24, 32, 255 },
    { 122, 10, 24, 255 }, { 255, 250, 232, 255 }, { 255, 188, 84, 255 }, { 66, 50, 70, 255 },
    { 44, 32, 52, 255 }, { 176, 18, 30, 255 }, { 20, 8, 16, 255 }, { 176, 122, 34, 255 }
};
static const unsigned char paint[13][4] = {
    { 90, 8, 16, 255 }, { 214, 26, 34, 255 }, { 246, 190, 52, 255 }, { 255, 236, 150, 255 },
    { 255, 255, 255, 255 }, { 16, 10, 14, 255 }, { 255, 120, 30, 255 }, { 36, 150, 80, 255 },
    { 150, 14, 24, 255 }, { 120, 220, 140, 255 }, { 60, 40, 110, 255 }, { 250, 200, 160, 255 },
    { 40, 60, 150, 255 }
};

/* Sprites, in the order in which load_art puts them. */
#define HEAD    0       /* four */
#define BODY    4
#define TAIL    5
#define WALK    6       /* two */
#define POLE    8
#define LAMP    9
#define SHELL   10

/* ---- the year ---- */

/* The days from January 20 to the new year, which is from January 21 to February
 * 20. They are those of the Gregorian-Lunar Calendar Conversion Tables of the
 * Hong Kong Observatory, https://www.hko.gov.hk/en/gts/time/conversion.htm. */
#define FIRST   2026
#define LAST    2060
static const unsigned char new_year[LAST - FIRST + 1] = {
    28, 17, 6, 24, 14,                          /* 2026 to 2030 */
    3, 22, 11, 30, 19, 8, 26, 15, 4, 23,        /* to 2040 */
    12, 2, 21, 10, 28, 17, 6, 25, 13, 3,        /* to 2050 */
    22, 12, 30, 19, 8, 26, 15, 4, 23, 13        /* to 2060 */
};
#define FESTIVAL 15     /* days, to the Lantern Festival */

static const struct animal* animal;
static char first_line[25], second_line[31];    /* the greeting */

static unsigned char known(unsigned year)
{
    return year >= FIRST && year <= LAST;
}

static unsigned char february(unsigned year)
{
    return year & 3 ? 28 : 29;          /* right for all from 1901 to 2099 */
}

/* The year whose card is right on a day: this one until its festival is over, and
 * then the next. */
static unsigned card_year(unsigned year, unsigned char month, unsigned char day)
{
    int days;                           /* from January 20 on */

    if (month > 3) {
        return year + 1;
    }
    days = day - 20;
    if (month > 1) {
        days += 31;
    }
    if (month > 2) {
        days += february(year);
    }
    return known(year) && days >= new_year[year - FIRST] + FESTIVAL ? year + 1 : year;
}

/* The year that an argument names, or 0 when it is not four digits. */
static unsigned to_year(const char* s)
{
    unsigned year;
    unsigned char i;

    if (strlen(s) != 4) {
        return 0;
    }
    for (year = i = 0; i < 4; ++i) {
        if (s[i] < '0' || s[i] > '9') {
            return 0;
        }
        year = year * 10 + s[i] - '0';
    }
    return year;
}

/* Choose the animal and the greeting of a year that is known. The festival begins
 * in January or February, and ends in February or March. */
static void greet(unsigned year)
{
    unsigned char first, last;          /* after January 20, and of February */
    char* end;

    animal = &animals[(year - 2020) % 12];      /* a year of the rat */
    sprintf(first_line, "%u Year of the %s", year, animal->name);
    first = new_year[year - FIRST];
    last = first + FESTIVAL - 1 - 11;
    end = "";
    if (last > february(year)) {
        last -= february(year);
        end = "Mar ";
    } else if (first <= 11) {
        end = "Feb ";
    }
    sprintf(second_line, "Lunar New Year: %s %u - %s%u", first > 11 ? "Feb" : "Jan",
        first > 11 ? first - 11 : first + 20, end, last);
}

/* ---- music ---- */

struct tune {
    const unsigned char* notes;
    unsigned char tempo;                /* ticks of a unit of length */
    unsigned char beat;                 /* units of a beat */
    unsigned char times;
    unsigned char sound;                /* of the voice that has the tune */
    const char* drums;                  /* eight quarters of beats, twice */
};
static const char quick[] = "D.d.D.ddD.d.C.dd";
static const char calm[] = "D.......d...d...";
static const char loud[] = "C.ddD.d.C.ddDdDd";
#define BOW     0
#define FLUTE   1
/* A bowed string, or a flute. Their long notes sway. */
static const struct tune_voice sounds[2] = {
    { SNDSAW, 0x50, 0x34, 0xA6, 0, 0, 0, 14, 0 },
    { SNDPUL, 0x50, 0x34, 0xA6, 0, 0, 0, 14, 0 }
};
#define TUNES 5
static const struct tune tunes[TUNES] = {
    { fengyang, fengyang_tempo, 4, 2, BOW, quick },
    { bai_xinnian, bai_xinnian_tempo, 4, 2, FLUTE, loud },
    { mo_li_hua, mo_li_hua_tempo, 2, 1, BOW, calm },
    { ying_xinnian, ying_xinnian_tempo, 4, 2, FLUTE, loud },
    { zizhu_diao, zizhu_diao_tempo, 8, 1, FLUTE, calm }
};
#define PAUSE   100     /* ticks between tunes */

static const struct tune* tune;         /* the one that plays, or 0 */
static const char* drums;
static unsigned char tempo, beat, quarter;
static unsigned char ticks;             /* left of this unit */
static unsigned char count, stroke;     /* units and quarters of beats since the start */
static unsigned plucked;                /* the period of the plucked part */
static unsigned skin;                   /* the drum's period while it falls, or 0 */
static unsigned char clock;             /* the timer's count that has been played */
static unsigned char bars;              /* every four beats, for the fireworks */

static void drum(char c)
{
    if (c == '.') {
        return;
    }
    skin = 0;
    if (c == 'C') {                     /* the cymbals, with the drum's start */
        SNDCTL3 = SNDNOI;
        SNDPER3 = 90;
        SNDAD3 = 0x0A;
        SNDCTL3 = SNDNOI | SNDGATE;
        return;
    }
    skin = c == 'D' ? 7000 : 3600;
    SNDCTL3 = SNDTRI;
    SNDPER3 = skin;
    SNDAD3 = c == 'D' ? 0x08 : 0x05;
    SNDCTL3 = SNDTRI | SNDGATE;
}

/* The next unit of what goes with the tune. */
static void unit(void)
{
    unsigned char n;

    n = tune_note(1);
    if (n) {
        plucked = tune_period(n - 12);
    }
    if ((count & (beat - 1)) == 0 || (count & (beat - 1)) == beat >> 1 && (count & beat)) {
        SNDCTL2 = SNDPUL;
        SNDPER2 = count & (beat - 1) ? plucked >> 1 : plucked;
        SNDCTL2 = SNDPUL | SNDGATE;
    }
    if ((count & (quarter - 1)) == 0) {
        drum(drums[stroke & 15]);
        if ((++stroke & 15) == 1) {
            ++bars;
        }
    }
    ++count;
}

static void tick(void)
{
    if (skin) {
        skin += skin >> 4;
        SNDPER3 = skin;
    }
    if (!tune) {
        return;
    }
    if (tune_tick()) {
        tune = 0;
        return;
    }
    if (ticks == 0) {
        ticks = tempo;
        unit();
    }
    --ticks;
}

/* Play the ticks that have passed since the last call. */
static void play(void)
{
    while (clock != TMRCNT) {
        ++clock;
        tick();
    }
}

/* The same without a call when there is nothing to do, for between two pictures. */
#define PLAY()  if (clock != TMRCNT) play()

/* Play tune n, and leave 0 to be silent. */
static void start(unsigned char n)
{
    tune = &tunes[n];
    tempo = tune->tempo;
    beat = tune->beat;
    quarter = beat > 4 ? beat >> 2 : 1;
    drums = tune->drums;
    ticks = count = stroke = 0;
    tune_voice(1, &sounds[tune->sound]);
    tune_part(1, tune->notes);
    tune_start(tempo, tune->times);
}

static void open_sound(void)
{
    SNDDUTY2 = 0x28;                    /* a plucked one: it only fades */
    SNDAD2 = 0x09;
    SNDSR2 = 0x08;
    SNDSR3 = 0x07;
    SNDCUT = 260;
    SNDRES = 3;
    SNDFLT = SNDLOW | 3;
    SNDROOM = 0x43;
    SNDVOL = 10;
    tune_open();
    clock = TMRCNT;
}

/* ---- the picture that stands still ---- */

/* Characters, written with a brush: strokes from a place to another on a grid of
 * 24, with 255 at the end. */
static const unsigned char year[] = {
    8, 1, 4, 7,  7, 4, 20, 4,  7, 10, 19, 10,  7, 10, 7, 16,  2, 16, 22, 16,  13, 4, 13, 23, 255
};
static const unsigned char great[] = {
    3, 8, 21, 8,  12, 2, 12, 9,  12, 9, 4, 22,  12, 9, 20, 22, 255
};
static const unsigned char luck[] = {
    3, 5, 21, 5,  12, 1, 12, 11,  6, 11, 18, 11,  6, 15, 18, 15,  6, 15, 6, 22,  18, 15, 18, 22,
    6, 22, 18, 22, 255
};
static const unsigned char newly[] = {
    6, 1, 7, 2,  2, 4, 11, 4,  4, 6, 5, 8,  9, 6, 8, 8,  1, 10, 12, 10,  2, 14, 11, 14,  7, 10, 7, 23,
    5, 16, 2, 20,  9, 16, 11, 19,  21, 2, 15, 4,  15, 4, 15, 14,  15, 14, 13, 22,  15, 10, 23, 10,
    20, 10, 20, 23, 255
};
static const unsigned char quickly[] = {
    2, 7, 2, 12,  5, 1, 5, 23,  8, 6, 9, 9,  11, 6, 20, 6,  20, 6, 20, 13,  9, 13, 23, 13,
    15, 1, 15, 13,  15, 13, 9, 23,  15, 13, 22, 23, 255
};
static const unsigned char joy[] = {
    18, 1, 6, 4,  6, 4, 5, 11,  5, 11, 21, 11,  13, 6, 13, 21,  13, 21, 10, 19,  8, 14, 4, 19,
    17, 14, 21, 19, 255
};
static const unsigned char fortune[] = {
    5, 1, 7, 3,  2, 6, 9, 6,  9, 6, 2, 14,  6, 10, 6, 23,  8, 11, 10, 13,  12, 2, 22, 2,
    13, 6, 21, 6,  13, 6, 13, 10,  21, 6, 21, 10,  13, 10, 21, 10,  12, 14, 22, 14,  12, 14, 12, 22,
    22, 14, 22, 22,  12, 22, 22, 22,  17, 14, 17, 22,  12, 18, 22, 18, 255
};
/* "Good luck in the year of the sheep", which is the goat too, or of another
 * animal, whose character is not here, and "a happy new year". They are read from
 * the right. */
static const unsigned char* const couplet[2][4] = {
    { 0, year, great, luck }, { newly, year, quickly, joy }
};

/* Write a character with its corner at x, y. */
static void write(const unsigned char* c, int x, int y, unsigned char color)
{
    while (c = shape_stroke(c, x, y, color)) {
        play();
    }
}

static void say(const char* s, unsigned char y, unsigned char color)
{
    unsigned x;
    const char* p;

    for (p = s, x = WIDTH / 2; *p; ++p) {
        x -= 4;
    }
    HCHINK = color;
    HCHFLAG = 0;
    for (; *s; ++s) {
        k_hchar(x, y, *s);
        x += 8;
    }
}

/* The fireworks. Sixteen rays, and every other ring lies between them. */
#define BURSTS  4
#define RINGS   8
static const unsigned char center[BURSTS][2] = {
    { 76, 66 }, { 246, 98 }, { 74, 100 }, { 244, 64 }
};
static const signed char wheel[40] = {  /* sine of 32 steps to a turn, times 64 */
    0, 12, 24, 36, 45, 53, 59, 63, 64, 63, 59, 53, 45, 36, 24, 12,
    0, -12, -24, -36, -45, -53, -59, -63, -64, -63, -59, -53, -45, -36, -24, -12,
    0, 12, 24, 36, 45, 53, 59, 63
};

static void draw_burst(unsigned char b)
{
    unsigned char r, i, size;
    int x, y;

    for (r = 0; r < RINGS; ++r) {
        size = 2 + 4 * r;
        for (i = r & 1; i < 32; i += 2) {
            x = center[b][0] + wheel[i + 8] * size / 64;
            y = center[b][1] + wheel[i] * size / 64 + (r * r >> 4);     /* they fall */
            k_hplot(x, y, FIRE + b * RINGS + r);
            if (r > 1) {
                k_hplot(x + 1, y, FIRE + b * RINGS + r);
            }
        }
        play();
    }
}

/* A roof with its corners turned up, and a wall with lit windows below. */
static void house(int x, int y, int w, int h)
{
    int p[16];
    int i;

    k_frect(x - w + 6, y + 8, x + w - 6, y + h, ROOF);
    p[0] = x - w - 5; p[1] = y + 5;
    p[2] = x - w + 4; p[3] = y + 5;
    p[4] = x - w / 2; p[5] = y;
    p[6] = x + w / 2; p[7] = y;
    p[8] = x + w - 4; p[9] = y + 5;
    p[10] = x + w + 5; p[11] = y + 5;
    p[12] = x + w - 2; p[13] = y + 10;
    p[14] = x - w + 2; p[15] = y + 10;
    k_fpoly(p, 8, ROOF);
    k_frect(x - w + 4, y + 10, x + w - 4, y + 10, TILE);
    k_frect(x - w / 2, y, x + w / 2, y, TILE);
    for (i = x - w + 10; i < x + w - 10; i += 9) {
        k_frect(i, y + 14, i + 3, y + 18, WINDOW);
    }
}

/* The animal on its disc. It is cut from one sheet, so lines of red divide it. */
static void draw_animal(const signed char* s, int x, int y)
{
    unsigned char kind, color;
    int left, top;

    k_disc(x, y, 53, OLDGOLD);
    k_disc(x, y, 51, GOLD);
    k_disc(x, y, 49, RED);
    k_oval(x, y, 46, 46, GOLD);
    y += 2;
    while (kind = *s++) {
        color = kind & CUT ? RED : GOLD;
        kind &= CUT - 1;
        if (kind == FILL) {
            shape_fill(s + 1, *s, x, y, color);
            s += 2 * *s + 1;
        } else {
            left = x + s[0];
            top = y + s[1];
            if (kind == DISC) {
                k_disc(left, top, s[2], color);
                --s;                    /* it has one number less */
            } else if (kind == BLOB) {
                k_foval(left, top, s[2], s[3], color);
            } else if (kind == RING) {
                k_oval(left, top, s[2], s[3], color);
            } else {
                k_frect(left, top, x + s[2], y + s[3], color);
            }
            s += 4;
        }
        play();
    }
}

/* Where the lanterns hang from their string. */
#define LAMPS   6
static const unsigned char hook[LAMPS][2] = {
    { 50, 28 }, { 78, 34 }, { 106, 26 }, { 198, 26 }, { 226, 34 }, { 254, 28 }
};

static void draw_square(void)
{
    unsigned char i, k;
    int x, p[4];

    BANKSEL = BANKP2;
    mm_fill(BANKP2, 0, WIDTH * 126, NIGHT);
    for (i = 0; i < 3; ++i) {
        mm_fill(BANKP2, WIDTH * (118 + 8 * i), WIDTH * 8, GLOW + i);
    }
    mm_fill(BANKP2, WIDTH * 142, WIDTH * 58, STONE);
    for (i = 0; i < BURSTS; ++i) {
        draw_burst(i);
    }
    for (i = 0; i < 40; ++i) {          /* stars, away from the fireworks */
        k_hplot(46 + (k_rnd() * 7u >> 3), 20 + (k_rnd() & 31), GLOW + 1);
    }
    house(30, 124, 34, 20);
    house(290, 124, 34, 20);
    house(98, 128, 28, 16);
    house(222, 128, 28, 16);
    house(160, 118, 30, 26);
    play();
    /* the joints of the pavement, closer to each other farther away */
    for (i = 146, k = 4; i < ROWS; i += k, k += 2) {
        k_frect(0, i, 319, i, JOINT);
    }
    for (x = -640; x <= 960; x += 50) {
        p[0] = x;
        p[1] = 199;
        p[2] = 160 + (x - 160) / 5;
        p[3] = 142;
        k_poly(p, 2, JOINT);            /* it cuts lines off at the page */
    }
    draw_animal(animal->shapes, 160, 84);
    for (i = 0; i < 2; ++i) {
        x = i ? 284 : 6;
        k_frect(x, 26, x + 29, 137, OLDGOLD);
        k_frect(x + 1, 27, x + 28, 136, BANNER);
        k_frect(x - 2, 24, x + 31, 27, GOLD);
        k_frect(x - 2, 136, x + 31, 139, GOLD);
        for (k = 0; k < 4; ++k) {
            write(i || k ? couplet[i][k] : animal->sign, x + 3, 30 + 27 * k, GOLD);
        }
    }
    for (i = 0; i < LAMPS - 1; ++i) {
        k_line(hook[i][0] + 7, hook[i][1] - 4, hook[i + 1][0] + 7, hook[i + 1][1] - 4, OLDGOLD);
    }
    k_line(0, 12, hook[0][0] + 7, hook[0][1] - 4, OLDGOLD);
    k_line(319, 12, hook[LAMPS - 1][0] + 7, hook[LAMPS - 1][1] - 4, OLDGOLD);
    say(first_line, 2, GOLD);
    say(second_line, 12, WHITE);
    BANKSEL = BANKP1;
}

/* ---- the doors ---- */

/* A leaf of the doors waits in bank 1. It is 160 rows high, and the rows below
 * are those of its top again. */
#define LEAFAT  0x7800u
#define LEAFW   160u
#define LEAFH   160

/* A square on its corner in the middle of the leaf. */
static void diamond(unsigned char size, unsigned char color)
{
    unsigned char i, w;

    for (i = 0; i <= size; ++i) {
        w = size - i;
        k_frect(80 - w, 80 - i, 80 + w, 80 - i, color);
        k_frect(80 - w, 80 + i, 80 + w, 80 + i, color);
    }
}

static void draw_leaf(void)
{
    unsigned char x, y;

    BANKSEL = BANKP1;
    k_frect(0, 0, 319, 199, RED);
    for (y = 20; y < 200; y += 40) {
        for (x = 20; x < 160; x += 24) {
            k_disc(x - 4, y, 5, SHADE);
            k_disc(x - 5, y - 1, 5, OLDGOLD);
            k_disc(x - 6, y - 2, 3, GOLD);
        }
    }
    k_frect(0, 0, 1, 199, SHADE);
    k_frect(158, 0, 159, 199, SHADE);
    diamond(44, GOLD);
    diamond(41, SHADE);
    shape_size(-32);                    /* twice as large, and upside down */
    for (x = 104; x < 106; ++x) {
        write(fortune, x, x, GOLD);
    }
    shape_size(16);
    mm_rect(BANKP1, 0, WIDTH, BANKTX, LEAFAT, LEAFW, LEAFW, LEAFH);
}

/* Show the doors with each leaf open by so many columns. */
static void show_doors(unsigned char open)
{
    unsigned char w = LEAFW - open;

    if (open) {
        mm_rect(BANKP2, w, WIDTH, BANKP1, w, WIDTH, 2 * open, ROWS);
    }
    if (w) {
        mm_rect(BANKTX, LEAFAT + open, LEAFW, BANKP1, 0, WIDTH, w, LEAFH);
        mm_rect(BANKTX, LEAFAT, LEAFW, BANKP1, LEAFW + open, WIDTH, w, LEAFH);
        mm_rect(BANKTX, LEAFAT + open, LEAFW, BANKP1, LEAFH * WIDTH, WIDTH, w, ROWS - LEAFH);
        mm_rect(BANKTX, LEAFAT, LEAFW, BANKP1, LEAFH * WIDTH + LEAFW + open, WIDTH, w, ROWS - LEAFH);
    }
}

/* ---- what moves ---- */

/* Sleep and play until n ticks after the last call. Returns 1 when a key is
 * waiting. */
static unsigned char wait(unsigned char n)
{
    static unsigned char last;

    k_frame();
    while ((unsigned char)(clock - last) < n) {
        TMRHALT = 0;
        TMRSTAT = 0;
        play();
    }
    last = clock;
    return KEYLAT & 0x80;
}

/* A burst is a shell that goes up, then the strip of its color that slides over
 * the slots of its rings. The strip has the night before the flash and after the
 * last glow. */
#define TINTS   4
#define FADES   7
#define STRIP   (2 * RINGS + FADES)
#define RISE    14      /* steps on the way up */
static const unsigned char tint[TINTS][3] = {
    { 255, 80, 70 }, { 255, 200, 70 }, { 110, 230, 130 }, { 150, 150, 255 }
};
static unsigned char strip[TINTS][STRIP][4];
struct burst {
    unsigned char age;                  /* 0 when there is none */
    unsigned char tint;
};
static struct burst bursts[BURSTS];
static unsigned char next_burst, seen;

static void make_strips(void)
{
    unsigned char t, i, k, level;
    unsigned char* p;

    for (t = 0; t < TINTS; ++t) {
        p = strip[t][0];
        for (i = 0; i < STRIP; ++i) {
            level = i - RINGS;          /* 0 to FADES - 1 from the last glow on */
            for (k = 0; k < 3; ++k) {
                if (level >= FADES) {
                    p[k] = colors[0][k];
                } else if (level == FADES - 1) {
                    p[k] = 255;
                } else {
                    p[k] = colors[0][k] + ((tint[t][k] - colors[0][k]) * (level + 1) >> 3);
                }
            }
            p[3] = 255;
            p += 4;
        }
    }
}

static void move_bursts(void)
{
    unsigned char b, y;
    struct burst* p;

    if (seen != bars) {
        seen = bars;
        p = &bursts[next_burst];
        if (p->age == 0) {
            p->age = 1;
            p->tint = k_rnd() & (TINTS - 1);
        }
        next_burst = (next_burst + 1) & (BURSTS - 1);
    }
    for (b = 0; b < BURSTS; ++b) {
        p = &bursts[b];
        if (p->age == 0) {
            continue;
        }
        if (p->age <= RISE) {
            y = center[b][1] + 4 * (RISE - p->age);
            pic_put(SHELL, center[b][0] - 7, y - 4);
        } else {
            mm_stash(strip[p->tint][STRIP - RINGS - (p->age - RISE - 1)], BANKTX, TXPAL + 4 * (FIRE + b * RINGS), 4 * RINGS);
            if (p->age == RISE + 1 + STRIP - RINGS) {
                p->age = 0;
                continue;
            }
        }
        ++p->age;
        PLAY();
    }
}

/* The dragon. It goes to one side until all of it is off the page, and comes
 * back. Its pieces follow the head over the same wave. */
#define PIECES  9
#define APART   13      /* columns between them */
#define CREW    4       /* dancers, under every third piece */
#define LONG    (32 + PIECES * APART + 24)
#define BANDY   118     /* the rows it moves in */
static const unsigned char height[32] = {
    12, 14, 16, 18, 20, 21, 22, 23, 23, 23, 22, 21, 20, 18, 16, 14,
    12, 10, 8, 6, 4, 3, 2, 1, 1, 1, 2, 3, 4, 6, 8, 10
};
static int dragon = 330;                /* the front of its head */
static unsigned char right;             /* it goes there */
static unsigned char phase;

/* What put() draws: the picture, its left column and its row in the band. The
 * mirrored pictures follow the others. They are static because that is quicker
 * than arguments. */
#define PICTURES 11
static unsigned char pic, row;
static int column;
static unsigned char pages;             /* the first picture, or its mirror image */

static void put(void)
{
    pic_put(pic, column, row + BANDY);
    PLAY();
}

/* The column of a piece so many columns behind the front of the head. */
static int behind(int back)
{
    return right ? dragon - back - 15 : dragon + back;
}

static void move_dragon(void)
{
    unsigned char i, wave, step;

    ++phase;
    dragon += right ? 3 : -3;
    if (dragon < -LONG || dragon > 320 + LONG) {
        right ^= 1;
        dragon = right ? -10 : 330;
    }
    pages = right ? PICTURES : 0;
    step = (phase >> 2) & 1;
    wave = phase;
    column = behind(30);
    for (i = 0; i < CREW; ++i) {        /* dancers, behind it */
        row = 20 + height[wave & 31];
        pic_tall(pages + POLE, column, row + BANDY, 55 - row);
        PLAY();
        row = 169 - BANDY;
        pic = pages + WALK + step;
        put();
        step ^= 1;
        wave -= 3;
        column += right ? -3 * APART : 3 * APART;
    }
    wave = phase - PIECES;
    column = behind(28 + PIECES * APART);
    row = 8 + height[wave & 31];
    pic = pages + TAIL;
    put();
    pic = pages + BODY;
    column = behind(24 + PIECES * APART);
    for (i = PIECES; i; --i) {
        ++wave;
        row = 8 + height[wave & 31];
        column += right ? APART : -APART;
        put();
    }
    row = height[(phase + 1) & 31];
    pic = pages + HEAD;
    column = behind(0);
    put();
    pic = pages + HEAD + 1;
    column = behind(16);
    put();
    row += 16;
    pic = pages + HEAD + 3;
    put();
    pic = pages + HEAD + 2;
    column = behind(0);
    put();
}

/* The lanterns swing between seven pictures, each a little behind the one before.
 * A pass draws those on one side of the goat. The pictures have a byte for each
 * pixel, behind those of pics.h, as k_trndraw would hold the music up. */
#define SWINGS  7
#define TURNED  24                      /* columns and rows */
#define SWINGAT 0x5600u
static const unsigned char swing[16] = { 3, 4, 5, 5, 6, 5, 5, 4, 3, 2, 1, 1, 0, 1, 1, 2 };

static void move_lamps(void)
{
    static unsigned char step;
    unsigned char i, n, last, light[4];
    unsigned at;

    ++step;
    i = step & 1 ? LAMPS / 2 : 0;
    at = 24 * WIDTH + hook[i][0] - 8;
    mm_rect(BANKP2, at, WIDTH, BANKP1, at, WIDTH, 88, 34);
    PLAY();
    for (last = i + LAMPS / 2; i < last; ++i) {
        n = swing[(step >> 2) + 3 * i & 15];
        mm_rectkey(BANKTX, SWINGAT + n * (TURNED * TURNED), TURNED, BANKP1,
            (hook[i][1] - 4) * WIDTH + hook[i][0] - 1 - n, WIDTH, TURNED, TURNED, 0);
        PLAY();
    }
    light[0] = 255;
    light[1] = 200 + (k_rnd() & 31);
    light[2] = 90 + (k_rnd() & 31);
    light[3] = 255;
    k_setpal(SHINING + 4, light);
}

/* One pass. Returns 1 when a key ends the show. */
static unsigned char pass(void)
{
    /* the dragon's rows, and the way up of the shells */
    mm_rect(BANKP2, BANDY * WIDTH, WIDTH, BANKP1, BANDY * WIDTH, WIDTH, WIDTH, ROWS - BANDY);
    PLAY();
    mm_rect(BANKP2, 56 * WIDTH + 40, WIDTH, BANKP1, 56 * WIDTH + 40, WIDTH, 240, BANDY - 56);
    play();
    move_bursts();
    play();
    move_lamps();
    play();
    move_dragon();
    return wait(3);
}

/* ---- the show ---- */

static void load_sprite(unsigned char n, const char* s, unsigned char wide)
{
    static unsigned char packed[128];
    unsigned char y, x, c, d;
    unsigned char* p;

    p = packed;
    for (y = 0; y < 16; ++y) {
        for (x = 0; x < 8; ++x) {
            c = *s++;
            c = c == '.' ? 0 : c >= 'a' ? c - 'a' + 10 : c - '0';
            d = *s++;
            d = d == '.' ? 0 : d >= 'a' ? d - 'a' + 10 : d - '0';
            *p++ = c << 4 | d;
        }
        s += wide - 16;
    }
    k_sprput(n, packed);                /* the lamp, which is turned */
    pic_load(n, packed, PAINT);
    pic_load(n + PICTURES, packed, PAINT | 1);
    play();
}

static void load_art(void)
{
    unsigned char i;

    BANKSEL = BANKP2;                   /* it is empty yet */
    for (i = 0; i < 4; ++i) {
        load_sprite(HEAD + i, head_art + (i & 1) * 16 + (i >> 1) * 512, 32);
    }
    load_sprite(BODY, body_art, 16);
    load_sprite(TAIL, tail_art, 16);
    load_sprite(WALK, walk_art, 16);
    load_sprite(WALK + 1, walk_art + 256, 16);
    load_sprite(POLE, pole_art, 16);
    load_sprite(LAMP, lamp_art, 16);
    load_sprite(SHELL, shell_art, 16);
    for (i = 0; i < SWINGS; ++i) {
        k_sprturn(LAMP, i, 4 * i - 12);
        k_frect(0, 0, TURNED - 1, TURNED - 1, 0);
        k_trndraw(i, 4, 4, SHINING);
        mm_rect(BANKP2, 0, WIDTH, BANKTX, SWINGAT + i * (TURNED * TURNED), TURNED, TURNED, TURNED);
        play();
    }
}

static void load_colors(void)
{
    unsigned char i;

    for (i = 0; i < 16; ++i) {
        k_setpal(NIGHT + i, colors[i]);
    }
    for (i = 0; i < BURSTS * RINGS; ++i) {
        k_setpal(FIRE + i, colors[0]);
    }
    for (i = 0; i < 13; ++i) {
        k_setpal(PAINT + 1 + i, paint[i]);
        k_setpal(SHINING + 1 + i, paint[i]);
    }
}

/* Move the doors by a few columns a step. Returns 1 at a key. */
static unsigned char doors(unsigned char opening)
{
    unsigned char w;

    for (w = 0; w <= 160; w += 4) {
        show_doors(opening ? w : 160 - w);
        if (wait(2)) {
            return 1;
        }
    }
    return 0;
}

static void show(void)
{
    unsigned char n, i;

    if (doors(1)) {
        return;
    }
    for (n = 0; n < TUNES; ++n) {
        start(n);
        while (tune) {
            if (pass()) {
                return;
            }
        }
        for (i = 0; i < PAUSE; i += 3) {
            if (pass()) {
                return;
            }
        }
    }
    drum('C');
    doors(0);
    for (i = 0; i < 60; ++i) {
        if (wait(2)) {
            return;
        }
    }
}

int main(int argc, char* argv[])
{
    unsigned year;

    if (argc > 2) {
        printf("lunar: %s\nusage: lunar [year]\n", argv[2]);
        return 1;
    }
    if (argc > 1) {
        year = to_year(argv[1]);
    } else {
        RTCSNAP = 0;
        year = card_year(RTCYEARL | (unsigned)RTCYEARH << 8, RTCMONTH, RTCDAY);
    }
    if (!known(year)) {
        printf("lunar: ");
        if (argc > 1) {
            printf("%s", argv[1]);
        } else {
            printf("%u", year);
        }
        printf(" is not a year from %u to %u\n", FIRST, LAST);
        return 1;
    }
    greet(year);
    load_colors();
    draw_leaf();
    show_doors(0);
    k_graph();
    k_frame();
    open_sound();
    drum('D');
    make_strips();
    load_art();
    drum('D');
    draw_square();
    drum('C');
    show();
    tune_close();
    KEYLAT = 0;
    k_text();
    return 0;
}
