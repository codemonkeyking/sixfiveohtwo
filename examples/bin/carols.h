/* carols.h: a dozen Christmas songs in two parts, and the player that carols.c
 * and xmas.c share (ADR 0115).
 *
 * The timer ticks 60 times a second. Call carol_open() once, carol_start(n)
 * for a song, and carol_tick() after each tick until it returns 1. order[]
 * holds the song numbers in a random order that depends on the time;
 * carol_mix() makes the next one. Voice 1 plays the melody and voice 2 the
 * harmony, mostly a third or a sixth below.
 *
 * The melodies are traditional or from the 19th century, and the harmony was
 * written for this demo. */

#ifndef CAROLS_H
#define CAROLS_H

#include <go65.h>

#define JIFFY   17050   /* cycles in a tick, 1/60 s */
#define GAP     2       /* silent ticks that end a note, so repeats are heard */
#define PARTS   2
#define SONGS   12

/* Notes count semitones up from C3; an S is a sharp. 0 is a rest. */
enum {
    RR,
    C3, CS3, D3, DS3, E3, F3, FS3, G3, GS3, A3, AS3, B3,
    C4, CS4, D4, DS4, E4, F4, FS4, G4, GS4, A4, AS4, B4,
    C5, CS5, D5, DS5, E5, F5, FS5, G5
};

/* Period of each note in cycles: 1,023,000 / Hz. */
static const unsigned periods[] = {
    0,
    7820, 7381, 6967, 6576, 6207, 5859, 5530, 5219, 4926, 4650, 4389, 4143,
    3910, 3691, 3484, 3288, 3103, 2929, 2765, 2610, 2463, 2325, 2195, 2071,
    1955, 1845, 1742, 1644, 1552, 1465, 1382, 1305
};

/* Lengths in sixteenths. */
#define S   1
#define E   2
#define ED  3
#define Q   4
#define QD  6
#define H   8
#define HD  12
#define W   16
#define END 0, 0

struct song {
    const char* title;
    unsigned char tempo;                /* ticks a sixteenth takes */
    const unsigned char* part[PARTS];   /* note, length, ..., END */
};

/* Jingle Bells, the chorus: James Lord Pierpont, 1857. G major. */
static const unsigned char jingle1[] = {
    B4,Q, B4,Q, B4,H,   B4,Q, B4,Q, B4,H,   B4,Q, D5,Q, G4,QD, A4,E,   B4,W,
    C5,Q, C5,Q, C5,QD, C5,E,   C5,Q, B4,Q, B4,Q, B4,E, B4,E,
    B4,Q, A4,Q, A4,Q, B4,Q,   A4,H, D5,H,
    B4,Q, B4,Q, B4,H,   B4,Q, B4,Q, B4,H,   B4,Q, D5,Q, G4,QD, A4,E,   B4,W,
    C5,Q, C5,Q, C5,QD, C5,E,   C5,Q, B4,Q, B4,Q, B4,E, B4,E,
    D5,Q, D5,Q, C5,Q, A4,Q,   G4,W,
    END
};
static const unsigned char jingle2[] = {
    G4,Q, G4,Q, G4,H,   G4,Q, G4,Q, G4,H,   G4,Q, B4,Q, D4,QD, FS4,E,   G4,W,
    E4,Q, E4,Q, E4,QD, E4,E,   E4,Q, D4,Q, D4,Q, D4,E, D4,E,
    G4,Q, E4,Q, E4,Q, G4,Q,   FS4,H, FS4,H,
    G4,Q, G4,Q, G4,H,   G4,Q, G4,Q, G4,H,   G4,Q, B4,Q, D4,QD, FS4,E,   G4,W,
    E4,Q, E4,Q, E4,QD, E4,E,   E4,Q, D4,Q, D4,Q, D4,E, D4,E,
    FS4,Q, FS4,Q, D4,Q, C4,Q,   B3,W,
    END
};

/* O Tannenbaum (O Christmas Tree): German traditional tune, in print by
 * 1799. F major. */
#define TREE1 \
    C4,E, F4,ED, F4,S, F4,QD, G4,E,   A4,ED, A4,S, A4,QD, A4,E, \
    G4,E, A4,E, AS4,Q, E4,Q,   G4,Q, F4,Q, RR,E
#define TREE2 \
    A3,E, A3,ED, A3,S, A3,QD, E4,E,   F4,ED, F4,S, F4,QD, F4,E, \
    E4,E, F4,E, G4,Q, C4,Q,   AS3,Q, A3,Q, RR,E
static const unsigned char tree1[] = {
    TREE1, TREE1,
    C5,E, C5,ED, A4,S, D5,QD, C5,E,   C5,ED, AS4,S, AS4,QD, AS4,E,
    AS4,ED, G4,S, C5,QD, AS4,E,   AS4,ED, A4,S, A4,Q, RR,E,
    TREE1,
    END
};
static const unsigned char tree2[] = {
    TREE2, TREE2,
    F4,E, F4,ED, F4,S, F4,QD, F4,E,   E4,ED, G4,S, G4,QD, G4,E,
    E4,ED, E4,S, E4,QD, G4,E,   G4,ED, F4,S, F4,Q, RR,E,
    TREE2,
    END
};

/* Deck the Halls (Nos Galan): Welsh traditional tune, 18th century.
 * F major. */
#define DECK1 \
    C5,QD, AS4,E, A4,Q, G4,Q,   F4,Q, G4,Q, A4,Q, F4,Q
#define DECK2 \
    A4,QD, G4,E, F4,Q, E4,Q,   A3,Q, C4,Q, C4,Q, A3,Q
#define FALA1 \
    G4,E, A4,E, AS4,E, G4,E, A4,QD, G4,E,   F4,Q, E4,Q, F4,H
#define FALA2 \
    E4,E, F4,E, G4,E, E4,E, F4,QD, E4,E,   C4,Q, C4,Q, A3,H
static const unsigned char deck1[] = {
    DECK1, FALA1, DECK1, FALA1,
    G4,QD, A4,E, AS4,Q, G4,Q,   A4,QD, AS4,E, C5,Q, G4,Q,
    A4,E, B4,E, C5,Q, D5,E, E5,E, F5,Q,   E5,Q, D5,Q, C5,H,
    DECK1,
    D5,E, D5,E, D5,E, D5,E, C5,QD, AS4,E,   A4,Q, G4,Q, F4,H,
    END
};
static const unsigned char deck2[] = {
    DECK2, FALA2, DECK2, FALA2,
    E4,QD, F4,E, G4,Q, E4,Q,   F4,QD, G4,E, A4,Q, E4,Q,
    F4,E, G4,E, E4,Q, F4,E, G4,E, A4,Q,   G4,Q, F4,Q, E4,H,
    DECK2,
    AS4,E, AS4,E, AS4,E, AS4,E, A4,QD, G4,E,   C4,Q, AS3,Q, A3,H,
    END
};

/* We Wish You a Merry Christmas: English West Country traditional.
 * G major. */
#define WISH1 \
    D4,Q, G4,Q, G4,E, A4,E, G4,E, FS4,E,   E4,Q, E4,Q, E4,Q, \
    A4,Q, A4,E, B4,E, A4,E, G4,E,   FS4,Q, D4,Q, D4,Q, \
    B4,Q, B4,E, C5,E, B4,E, A4,E,   G4,Q, E4,Q, D4,E, D4,E, \
    E4,Q, A4,Q, FS4,Q,   G4,H
#define WISH2 \
    B3,Q, B3,Q, B3,E, C4,E, B3,E, A3,E,   G3,Q, G3,Q, G3,Q, \
    CS4,Q, CS4,E, D4,E, CS4,E, B3,E,   A3,Q, FS3,Q, FS3,Q, \
    DS4,Q, DS4,E, E4,E, DS4,E, C4,E,   B3,Q, G3,Q, B3,E, B3,E, \
    C4,Q, C4,Q, A3,Q,   B3,H
static const unsigned char wish1[] = {
    WISH1,
    D4,Q, G4,Q, G4,Q, G4,Q,   FS4,H, FS4,Q,   G4,Q, FS4,Q, E4,Q,   D4,H, A4,Q,
    B4,Q, A4,Q, G4,Q,   D5,Q, D4,Q, D4,E, D4,E,   E4,Q, A4,Q, FS4,Q,   G4,H,
    WISH1,
    END
};
static const unsigned char wish2[] = {
    WISH2,
    B3,Q, B3,Q, B3,Q, B3,Q,   A3,H, A3,Q,   B3,Q, A3,Q, G3,Q,   FS3,H, FS4,Q,
    G4,Q, FS4,Q, E4,Q,   FS4,Q, FS3,Q, FS3,E, FS3,E,   C4,Q, C4,Q, A3,Q,   B3,H,
    WISH2,
    END
};

/* Silent Night (Stille Nacht): Franz Xaver Gruber, 1818. C major. */
#define NIGHT1 \
    G4,QD, A4,E, G4,Q,   E4,HD
#define NIGHT2 \
    E4,QD, F4,E, E4,Q,   C4,HD
#define VIRGIN1 \
    A4,H, A4,Q,   C5,QD, B4,E, A4,Q, NIGHT1
#define VIRGIN2 \
    F4,H, F4,Q,   A4,QD, G4,E, F4,Q, NIGHT2
static const unsigned char night1[] = {
    NIGHT1, NIGHT1,
    D5,H, D5,Q,   B4,HD,   C5,H, C5,Q,   G4,HD,
    VIRGIN1, VIRGIN1,
    D5,H, D5,Q,   F5,QD, D5,E, B4,Q,   C5,HD,   E5,HD,
    C5,Q, G4,Q, E4,Q,   G4,QD, F4,E, D4,Q,   C4,HD,
    END
};
static const unsigned char night2[] = {
    NIGHT2, NIGHT2,
    F4,H, F4,Q,   G4,HD,   E4,H, E4,Q,   E4,HD,
    VIRGIN2, VIRGIN2,
    F4,H, F4,Q,   B4,QD, G4,E, G4,Q,   E4,HD,   G4,HD,
    E4,Q, E4,Q, C4,Q,   B3,QD, B3,E, B3,Q,   E3,HD,
    END
};

/* O Come, All Ye Faithful (Adeste Fideles): John Francis Wade, 1751.
 * G major. */
static const unsigned char faith1[] = {
    G4,Q,   G4,H, D4,Q, G4,Q,   A4,H, D4,H,   B4,Q, A4,Q, B4,Q, C5,Q,
    B4,H, A4,Q, G4,Q,   G4,H, FS4,Q, E4,Q,   FS4,Q, G4,Q, A4,Q, B4,Q,
    FS4,H, E4,QD, D4,E,   D4,HD, RR,Q,
    D5,H, C5,Q, B4,Q,   C5,H, B4,H,   A4,Q, B4,Q, G4,Q, A4,Q,
    FS4,QD, E4,E, D4,Q, G4,Q,
    G4,Q, FS4,Q, G4,Q, A4,Q,   G4,H, D4,Q, B4,Q,
    B4,Q, A4,Q, B4,Q, C5,Q,   B4,H, A4,Q, B4,Q,
    C5,Q, B4,Q, A4,Q, G4,Q,   FS4,H, G4,Q, C5,Q,   B4,H, A4,QD, G4,E,   G4,HD,
    END
};
static const unsigned char faith2[] = {
    B3,Q,   B3,H, B3,Q, B3,Q,   FS4,H, A3,H,   G4,Q, FS4,Q, G4,Q, A4,Q,
    G4,H, FS4,Q, D4,Q,   E4,H, D4,Q, CS4,Q,   D4,Q, E4,Q, FS4,Q, G4,Q,
    D4,H, CS4,QD, A3,E,   FS3,HD, RR,Q,
    B4,H, A4,Q, G4,Q,   A4,H, G4,H,   FS4,Q, G4,Q, E4,Q, CS4,Q,
    D4,QD, CS4,E, A3,Q, B3,Q,
    B3,Q, A3,Q, B3,Q, C4,Q,   B3,H, B3,Q, G4,Q,
    G4,Q, FS4,Q, G4,Q, A4,Q,   G4,H, FS4,Q, G4,Q,
    A4,Q, G4,Q, FS4,Q, E4,Q,   D4,H, E4,Q, E4,Q,   D4,H, C4,QD, B3,E,   B3,HD,
    END
};

/* Joy to the World: Lowell Mason, 1839, after Handel. D major. */
static const unsigned char joy1[] = {
    D5,Q, CS5,ED, B4,S,   A4,QD, G4,E,   FS4,Q, E4,Q,   D4,QD, A4,E,
    B4,QD, B4,E,   CS5,QD, CS5,E,   D5,QD, D5,E,
    D5,E, CS5,E, B4,E, A4,E,   A4,ED, G4,S, FS4,E, D5,E,
    D5,E, CS5,E, B4,E, A4,E,   A4,ED, G4,S, FS4,E, FS4,E,
    FS4,E, FS4,E, FS4,E, FS4,S, G4,S,   A4,QD, G4,S, FS4,S,
    E4,E, E4,E, E4,E, E4,S, FS4,S,   G4,QD, FS4,S, E4,S,
    D4,E, D5,Q, B4,E,   A4,ED, G4,S, FS4,E, G4,E,   FS4,Q, E4,Q,   D4,H,
    END
};
static const unsigned char joy2[] = {
    FS4,Q, A4,ED, G4,S,   FS4,QD, E4,E,   D4,Q, CS4,Q,   A3,QD, FS4,E,
    G4,QD, G4,E,   A4,QD, A4,E,   FS4,QD, FS4,E,
    FS4,E, E4,E, D4,E, FS4,E,   FS4,ED, E4,S, D4,E, FS4,E,
    FS4,E, E4,E, D4,E, FS4,E,   FS4,ED, E4,S, D4,E, D4,E,
    D4,E, D4,E, D4,E, D4,S, E4,S,   FS4,QD, E4,S, D4,S,
    CS4,E, CS4,E, CS4,E, CS4,S, D4,S,   E4,QD, D4,S, CS4,S,
    A3,E, FS4,Q, G4,E,   FS4,ED, E4,S, D4,E, E4,E,   D4,Q, CS4,Q,   FS3,H,
    END
};

/* Hark! The Herald Angels Sing: Felix Mendelssohn, 1840. G major. */
static const unsigned char hark1[] = {
    D4,Q, G4,Q, G4,QD, FS4,E,   G4,Q, B4,Q, B4,Q, A4,Q,
    D5,Q, D5,Q, D5,QD, C5,E,   B4,Q, A4,Q, B4,H,
    D4,Q, G4,Q, G4,QD, FS4,E,   G4,Q, B4,Q, B4,Q, A4,Q,
    D5,Q, A4,Q, A4,QD, FS4,E,   FS4,Q, E4,Q, D4,H,
    D5,Q, D5,Q, D5,Q, G4,Q,   C5,Q, B4,Q, B4,Q, A4,Q,
    D5,Q, D5,Q, D5,Q, G4,Q,   C5,Q, B4,Q, B4,Q, A4,Q,
    E5,Q, E5,Q, E5,Q, D5,Q,   C5,Q, B4,Q, C5,H,
    A4,Q, B4,E, C5,E, D5,QD, G4,E,   G4,Q, A4,Q, B4,H,
    E5,QD, E5,E, E5,Q, D5,Q,   C5,Q, B4,Q, C5,H,
    A4,Q, B4,E, C5,E, D5,QD, G4,E,   G4,Q, A4,Q, G4,H,
    END
};
static const unsigned char hark2[] = {
    B3,Q, B3,Q, B3,QD, A3,E,   B3,Q, G4,Q, G4,Q, FS4,Q,
    B4,Q, B4,Q, B4,QD, A4,E,   G4,Q, FS4,Q, G4,H,
    B3,Q, B3,Q, B3,QD, A3,E,   B3,Q, G4,Q, G4,Q, FS4,Q,
    FS4,Q, FS4,Q, CS4,QD, D4,E,   D4,Q, CS4,Q, A3,H,
    B4,Q, B4,Q, B4,Q, D4,Q,   A4,Q, G4,Q, G4,Q, FS4,Q,
    B4,Q, B4,Q, B4,Q, D4,Q,   A4,Q, G4,Q, G4,Q, FS4,Q,
    G4,Q, G4,Q, G4,Q, B4,Q,   A4,Q, G4,Q, A4,H,
    FS4,Q, G4,E, A4,E, B4,QD, B3,E,   B3,Q, FS4,Q, G4,H,
    G4,QD, G4,E, G4,Q, B4,Q,   A4,Q, G4,Q, A4,H,
    FS4,Q, G4,E, A4,E, B4,QD, B3,E,   B3,Q, C4,Q, B3,H,
    END
};

/* The First Noel: English (Cornish) traditional, in print by 1833.
 * D major. */
#define NOEL1 \
    FS4,E, E4,E,   D4,QD, E4,E, FS4,E, G4,E,   A4,H, B4,E, CS5,E, \
    D5,Q, CS5,Q, B4,Q,   A4,H, B4,E, CS5,E,   D5,Q, CS5,Q, B4,Q, \
    A4,Q, B4,Q, CS5,Q,   D5,Q, A4,Q, G4,Q,   FS4,H
#define NOEL2 \
    D4,E, CS4,E,   A3,QD, CS4,E, D4,E, E4,E,   FS4,H, G4,E, A4,E, \
    FS4,Q, A4,Q, G4,Q,   FS4,H, G4,E, A4,E,   FS4,Q, A4,Q, G4,Q, \
    FS4,Q, G4,Q, A4,Q,   FS4,Q, FS4,Q, E4,Q,   D4,H
static const unsigned char noel1[] = {
    NOEL1, NOEL1,
    FS4,E, E4,E,   D4,QD, E4,E, FS4,E, G4,E,   A4,H, D5,E, CS5,E,
    B4,H, B4,Q,   A4,HD,   D5,Q, CS5,Q, B4,Q,   A4,Q, B4,Q, CS5,Q,
    D5,Q, A4,Q, G4,Q,   FS4,HD,
    END
};
static const unsigned char noel2[] = {
    NOEL2, NOEL2,
    D4,E, CS4,E,   A3,QD, CS4,E, D4,E, E4,E,   FS4,H, FS4,E, A4,E,
    G4,H, G4,Q,   FS4,HD,   FS4,Q, A4,Q, G4,Q,   FS4,Q, G4,Q, A4,Q,
    FS4,Q, FS4,Q, E4,Q,   D4,HD,
    END
};

/* God Rest Ye Merry, Gentlemen: English traditional, 18th century or
 * earlier. E minor. */
#define REST1 \
    E4,Q,   E4,Q, B4,Q, B4,Q, A4,Q,   G4,Q, FS4,Q, E4,Q, D4,Q, \
    E4,Q, FS4,Q, G4,Q, A4,Q,   B4,HD
#define REST2 \
    G3,Q,   G3,Q, G4,Q, G4,Q, FS4,Q,   E4,Q, D4,Q, C4,Q, B3,Q, \
    G3,Q, A3,Q, B3,Q, C4,Q,   DS4,HD
static const unsigned char rest1[] = {
    REST1, REST1,
    B4,Q,   C5,Q, A4,Q, B4,Q, C5,Q,   D5,Q, E5,Q, B4,Q, A4,Q,
    G4,Q, E4,Q, FS4,Q, G4,Q,   A4,H, G4,Q, A4,Q,
    B4,H, C5,Q, B4,Q,   B4,Q, A4,Q, G4,Q, FS4,Q,   E4,H, G4,E, FS4,E, E4,Q,
    A4,H, G4,Q, A4,Q,   B4,Q, C5,Q, D5,Q, E5,Q,   B4,Q, A4,Q, G4,Q, FS4,Q,
    E4,HD,
    END
};
static const unsigned char rest2[] = {
    REST2, REST2,
    G4,Q,   E4,Q, C4,Q, D4,Q, E4,Q,   FS4,Q, G4,Q, G4,Q, FS4,Q,
    E4,Q, C4,Q, D4,Q, E4,Q,   FS4,H, E4,Q, FS4,Q,
    G4,H, A4,Q, G4,Q,   G4,Q, FS4,Q, E4,Q, DS4,Q,   B3,H, E4,E, D4,E, C4,Q,
    FS4,H, E4,Q, FS4,Q,   G4,Q, A4,Q, B4,Q, C5,Q,   G4,Q, FS4,Q, E4,Q, DS4,Q,
    G3,HD,
    END
};

/* Good King Wenceslas (Tempus adest floridum): Piae Cantiones, 1582.
 * G major. */
#define KING1 \
    G4,Q, G4,Q, G4,Q, A4,Q,   G4,Q, G4,Q, D4,H, \
    E4,Q, D4,Q, E4,Q, FS4,Q,   G4,H, G4,H
#define KING2 \
    B3,Q, B3,Q, B3,Q, C4,Q,   B3,Q, B3,Q, FS3,H, \
    G3,Q, FS3,Q, G3,Q, A3,Q,   B3,H, B3,H
static const unsigned char king1[] = {
    KING1, KING1,
    D5,Q, C5,Q, B4,Q, A4,Q,   B4,Q, A4,Q, G4,H,
    E4,Q, D4,Q, E4,Q, FS4,Q,   G4,H, G4,H,
    D4,Q, D4,Q, E4,Q, FS4,Q,   G4,Q, G4,Q, A4,H,
    D5,Q, C5,Q, B4,Q, A4,Q,   G4,H, C5,H,   G4,W,
    END
};
static const unsigned char king2[] = {
    KING2, KING2,
    B4,Q, A4,Q, G4,Q, FS4,Q,   G4,Q, FS4,Q, B3,H,
    G3,Q, FS3,Q, G3,Q, A3,Q,   B3,H, B3,H,
    FS3,Q, FS3,Q, G3,Q, A3,Q,   B3,Q, B3,Q, C4,H,
    B4,Q, A4,Q, G4,Q, FS4,Q,   E4,H, E4,H,   B3,W,
    END
};

/* Angels We Have Heard on High (Gloria): French traditional, 18th century.
 * F major. */
#define ANGEL1 \
    A4,Q, A4,Q, A4,Q, C5,Q,   C5,QD, AS4,E, A4,H, \
    A4,Q, G4,Q, A4,Q, C5,Q,   A4,QD, G4,E, F4,H
#define ANGEL2 \
    F4,Q, F4,Q, F4,Q, A4,Q,   A4,QD, G4,E, F4,H, \
    F4,Q, E4,Q, F4,Q, A4,Q,   F4,QD, E4,E, A3,H
#define GLORIA1 \
    C5,H, D5,E, C5,E, AS4,E, A4,E,   AS4,H, C5,E, AS4,E, A4,E, G4,E, \
    A4,H, AS4,E, A4,E, G4,E, F4,E,   G4,QD, C4,E, C4,H, \
    F4,Q, G4,Q, A4,Q, AS4,Q,   A4,H, G4,H
#define GLORIA2 \
    A4,H, AS4,E, A4,E, G4,E, F4,E,   G4,H, A4,E, G4,E, F4,E, E4,E, \
    F4,H, G4,E, F4,E, E4,E, D4,E,   E4,QD, E3,E, E3,H, \
    A3,Q, AS3,Q, C4,Q, D4,Q,   C4,H, AS3,H
static const unsigned char angel1[] = {
    ANGEL1, ANGEL1, GLORIA1, GLORIA1, F4,W,
    END
};
static const unsigned char angel2[] = {
    ANGEL2, ANGEL2, GLORIA2, GLORIA2, A3,W,
    END
};

static const struct song songs[SONGS] = {
    { "Jingle Bells", 5, { jingle1, jingle2 } },
    { "O Tannenbaum", 8, { tree1, tree2 } },
    { "Deck the Halls", 5, { deck1, deck2 } },
    { "We Wish You a Merry Christmas", 5, { wish1, wish2 } },
    { "Silent Night", 7, { night1, night2 } },
    { "O Come, All Ye Faithful", 7, { faith1, faith2 } },
    { "Joy to the World", 9, { joy1, joy2 } },
    { "Hark! The Herald Angels Sing", 6, { hark1, hark2 } },
    { "The First Noel", 8, { noel1, noel2 } },
    { "God Rest Ye Merry, Gentlemen", 6, { rest1, rest2 } },
    { "Good King Wenceslas", 6, { king1, king2 } },
    { "Angels We Have Heard on High", 6, { angel1, angel2 } }
};

static const unsigned char* part_at[PARTS];     /* next note of each part */
static unsigned char part_left[PARTS];          /* ticks left in its note */
static unsigned char song_tempo;
static unsigned char order[SONGS];              /* song numbers, shuffled */

static void carol_quiet(void)
{
    SNDCTL = 0;
    SNDCTL2 = 0;
}

/* One step of putting the songs in a new random order. Call it with i from
 * SONGS - 1 down to 1; all the steps at once take longer than a tick. A round
 * never opens with the song that closed the one before. */
static void carol_mix(unsigned char i)
{
    static unsigned char j, song, last;

    if (i == SONGS - 1) {
        last = order[SONGS - 1];
    }
    j = k_rnd() % (i + 1);
    song = order[i];
    order[i] = order[j];
    order[j] = song;
    if (i == 1 && order[0] == last) {
        order[0] = order[SONGS - 1];
        order[SONGS - 1] = last;
    }
}

/* Start the 60 Hz timer and shuffle the songs by the time of day. */
static void carol_open(void)
{
    static unsigned char i;

    RTCSNAP = 0;
    RNDSEED = RTCHOUR * 3607u + RTCMIN * 60u + RTCSEC + 1;
    for (i = 0; i < SONGS; ++i) {
        order[i] = i;
    }
    for (i = 0; i < 8; ++i) {
        k_rnd();        /* close seeds start alike */
    }
    for (i = SONGS - 1; i != 0; --i) {
        carol_mix(i);
    }
    TMRPER = JIFFY;
    TMRCTL = TMRRUN;
}

static void carol_close(void)
{
    carol_quiet();
    TMRCTL = 0;
}

/* The song sounds from the next carol_tick(). */
static void carol_start(unsigned char n)
{
    part_at[0] = songs[n].part[0];
    part_at[1] = songs[n].part[1];
    part_left[0] = part_left[1] = 1;
    song_tempo = songs[n].tempo;
}

/* Play one tick. Returns 1, with both voices off, when the song is over. */
static unsigned char carol_tick(void)
{
    static unsigned char i, left, note, store[PARTS], on[PARTS];
    static const unsigned char* at;

    for (i = 0; i < PARTS; ++i) {
        store[i] = 0;
        left = --part_left[i];
        if (left == GAP) {
            on[i] = 0;
            store[i] = 1;
        } else if (left == 0) {
            at = part_at[i];
            note = at[0];
            if (at[1] == 0) {
                carol_quiet();
                return 1;
            }
            part_left[i] = at[1] * song_tempo;
            part_at[i] = at + 2;
            if (i == 0) {
                SNDPER = periods[note];
            } else {
                SNDPER2 = periods[note];
            }
            on[i] = note ? SNDON : 0;
            store[i] = 1;
        }
    }
    /* Both stores together, so notes on the same tick start together. */
    if (store[0]) {
        SNDCTL = on[0];
    }
    if (store[1]) {
        SNDCTL2 = on[1];
    }
    return 0;
}

#endif
