/* clock.c: an analog clock with a digital date and time, from C (ADR 0071).
 *
 * Run it from the OS shell as `clock`. It reads the host's local time from
 * the real-time clock (ADR 0075) and draws a face with hour, minute, and
 * second hands on the 320x200 bitmap, with `YYYY-MM-DD HH:MM:SS` in the
 * hires font (ADR 0073) across the top. The face (rim and hour ticks) is
 * drawn once on hires page 2; each new second k_bcopy lays it over page 1
 * and the hands and text are drawn on top. The numbers 12, 3, 6, and 9 sit
 * outside the rim. Any key returns to the shell. */

#include <go65.h>

#define BANKP1  2       /* BANKSEL: hires page 1 (shown) */
#define BANKP2  3       /* BANKSEL: hires page 2 (the face) */
#define CX      160
#define CY      110
#define RADIUS  80
#define HCHPAINT 0x80   /* HCHFLAG bit 7: paint clear pixels with HCHBACK */
#define COLRIM  12
#define COLTEXT 12
#define COLHOUR 14
#define COLMIN  10
#define COLSEC  5
#define TEXTX   84      /* 19 glyphs of 8 pixels, centered on 320 */
#define TEXTY   8

/* sin(0..90 degrees) * 127, rounded. */
static const unsigned char sintab[91] = {
      0,  2,  4,  6,  8, 10, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31,
     33, 35, 37, 39, 41, 43, 45, 47, 49, 51, 53, 54, 56, 58, 60, 62,
     64, 65, 67, 69, 71, 72, 74, 76, 77, 79, 80, 82, 83, 85, 86, 88,
     89, 91, 92, 93, 95, 96, 97, 98, 99,101,102,103,104,105,106,107,
    108,109,110,110,111,112,113,113,114,115,115,116,116,117,117,118,
    118,119,119,119,119,120,120,120,120,120,120
};

/* The table is scaled to 120, so DIV is 120. */
#define DIV 120

static char text[20];

/* sin of a whole angle in degrees (0 to 359), scaled to +-DIV. */
static int sine(unsigned deg)
{
    int v;
    if (deg >= 180) {
        deg -= 180;
        v = -1;
    } else {
        v = 1;
    }
    if (deg > 90) {
        deg = 180 - deg;
    }
    return v * (int)sintab[deg];
}

static int cosine(unsigned deg)
{
    return sine((deg + 90) % 360);
}

/* A radial segment from r0 to r1 at deg degrees clockwise from 12, drawn
 * with the kernal LINE. */
static void spoke(unsigned deg, int r0, int r1, unsigned char color)
{
    int s = sine(deg);
    int c = cosine(deg);
    k_line(CX + (int)(((long)r0 * s) / DIV), CY - (int)(((long)r0 * c) / DIV),
           CX + (int)(((long)r1 * s) / DIV), CY - (int)(((long)r1 * c) / DIV),
           color);
}

static void two(char* p, unsigned char v)
{
    p[0] = (char)('0' + v / 10);
    p[1] = (char)('0' + v % 10);
}

/* Draw the face on page 2: a rim of short spokes, 12 longer ticks, and
 * the numbers 12, 3, 6, and 9. */
static void face(void)
{
    unsigned a;

    BANKSEL = BANKP2;
    k_bcls();
    for (a = 0; a < 360; a += 3) {
        spoke(a, RADIUS - 1, RADIUS, COLRIM);
    }
    for (a = 0; a < 360; a += 30) {
        spoke(a, RADIUS - 8, RADIUS, COLRIM);
    }
    /* 12, 3, 6, and 9 just outside the rim; clear pixels stay clear. */
    HCHINK = COLTEXT;
    HCHFLAG = 0;
    k_hchar(CX - 8, CY - RADIUS - 10, '1');
    k_hchar(CX, CY - RADIUS - 10, '2');
    k_hchar(CX + RADIUS + 3, CY - 4, '3');
    k_hchar(CX - 4, CY + RADIUS + 2, '6');
    k_hchar(CX - RADIUS - 11, CY - 4, '9');
}

static void digital(unsigned year)
{
    unsigned char i;

    two(text, (unsigned char)(year / 100));
    two(text + 2, (unsigned char)(year % 100));
    text[4] = '-';
    two(text + 5, RTCMONTH);
    text[7] = '-';
    two(text + 8, RTCDAY);
    text[10] = ' ';
    two(text + 11, RTCHOUR);
    text[13] = ':';
    two(text + 14, RTCMIN);
    text[16] = ':';
    two(text + 17, RTCSEC);
    text[19] = 0;

    HCHINK = COLTEXT;
    HCHBACK = 0;
    HCHFLAG = HCHPAINT;
    for (i = 0; i < 19; ++i) {
        k_hchar(TEXTX + 8u * i, TEXTY, text[i]);
    }
}

int main(void)
{
    unsigned year;
    unsigned char hour, min, sec, last = 0xFF;

    k_graph();
    face();
    while (!(KEYLAT & 0x80)) {
        RTCSNAP = 0;
        sec = RTCSEC;
        if (sec != last) {
            last = sec;
            hour = RTCHOUR % 12;
            min = RTCMIN;
            year = RTCYEARL | ((unsigned)RTCYEARH << 8);
            BANKSEL = BANKP2;
            k_bcopy();
            BANKSEL = BANKP1;
            spoke(hour * 30u + min / 2u, 0, 40, COLHOUR);
            spoke(min * 6u + sec / 10u, 0, 58, COLMIN);
            spoke(sec * 6u, 0, 70, COLSEC);
            digital(year);
        }
        k_frame();
    }
    KEYLAT = 0;
    k_text();
    return 0;
}
