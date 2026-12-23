/* carols.h: twenty Christmas songs for organ, and the player that carols.c
 * and xmas.c share (ADR 0115, ADR 0121).
 *
 * The timer ticks 60 times a second. Call carol_open() once, carol_start(n)
 * for a song, and carol_tick() after each tick until it returns 1. order[]
 * holds the song numbers in a random order that depends on the time;
 * carol_mix() makes the next one. Voice 1 plays the melody, voice 2 the
 * harmony, mostly a third or a sixth below, and voice 3 the pedal bass. Steady
 * pipes, a filter and a room that rings for four seconds give the sound of an
 * organ in a cathedral. Wait FADED ticks after a song, or RUNGOUT
 * before the program ends.
 *
 * The melodies are traditional or from the 19th century, and the harmony and
 * bass were written for this demo. */

#ifndef CAROLS_H
#define CAROLS_H

#include <go65.h>

#define JIFFY   17050   /* cycles in a tick, 1/60 s */
#define PARTS   3
#define SONGS   20

/* The stops. The filter takes the edge off all of them. */
#define MELODY  SNDPUL  /* a principal, whose pulse width sways a little */
#define HARMONY SNDPUL  /* a flute: a square wave */
#define BASS    SNDPUL  /* the pedal, an octave below its notes */
#define DEEP    0x68    /* its pulse width: near a square, for a strong root */
#define THIN    0x40    /* the melody's pulse width goes from here */
#define WIDE    0x60    /* to here and back, a step every other tick */
#define CUTOFF  600     /* 1.7 kHz, as a period */
#define BREATH  2       /* ticks a pipe closes before it repeats a note */
#define QUICK   5       /* release for that: 168 ms */
#define SLOW    10      /* release at the end of a phrase: 1.5 s */
#define FADED   130     /* ticks after a song; its last pipes close in 90 */
#define RUNGOUT 250     /* ticks after a song until the room is silent */
#define VENUE   0xC9    /* SNDROOM: 4.2 s, at 9/15 of the pipes' level */
#define LOUD    10      /* SNDVOL: leaves the room space to build up */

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
static const unsigned char jingle3[] = {
    G3,W, G3,W, G3,W, G3,W, C3,W, C3,Q, G3,HD, G3,Q, A3,H, G3,Q, D3,W, G3,W,
    G3,W, G3,W, G3,W, C3,W, C3,Q, G3,HD, D3,W, G3,W,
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
static const unsigned char tree3[] = {
    F3,E, F3,HD, F3,HD, C3,HD, C3,Q, F3,H, F3,HD, F3,HD, C3,HD, C3,Q, F3,H,
    F3,Q, AS3,H, C4,HD, C4,HD, C4,Q, F3,H, F3,HD, F3,HD, C3,HD, C3,Q, F3,Q,
    RR,E,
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
static const unsigned char deck3[] = {
    F3,HD, C3,Q, F3,Q, C3,Q, F3,H, C3,H, F3,H, F3,Q, C3,Q, F3,H, F3,HD,
    C3,Q, F3,Q, C3,Q, F3,H, C3,H, F3,H, F3,Q, C3,Q, F3,H, C3,W, F3,HD, C3,Q,
    F3,Q, C3,Q, D3,H, C3,Q, AS3,Q, C4,H, F3,HD, C3,Q, F3,Q, C3,Q, F3,H,
    AS3,H, F3,H, F3,Q, C3,Q, F3,H,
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
static const unsigned char wish3[] = {
    G3,Q, G3,HD, C3,HD, A3,HD, D3,HD, G3,HD, G3,HD, C3,Q, D3,H, G3,HD,
    G3,HD, D3,HD, G3,Q, D3,Q, C3,Q, D3,HD, G3,Q, D3,Q, C3,Q, D3,HD, C3,Q,
    D3,H, G3,HD, G3,HD, C3,HD, A3,HD, D3,HD, G3,HD, G3,HD, C3,Q, D3,H, G3,H,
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
static const unsigned char night3[] = {
    C3,HD, C3,HD, C3,HD, C3,HD, G3,HD, G3,HD, C3,HD, C3,HD, F3,HD, F3,HD,
    C3,HD, C3,HD, F3,HD, F3,HD, C3,HD, C3,HD, G3,HD, G3,HD, C3,HD, C3,HD,
    C3,HD, G3,HD, C3,HD,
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
static const unsigned char faith3[] = {
    G3,Q, G3,W, D3,W, G3,Q, D3,Q, G3,Q, D3,Q, G3,H, D3,Q, G3,Q, C3,H, D3,Q,
    A3,Q, D3,Q, C3,Q, D3,Q, G3,Q, D3,H, A3,H, D3,HD, RR,Q, G3,H, D3,Q, G3,Q,
    D3,H, G3,H, D3,Q, G3,Q, C3,Q, A3,Q, D3,HD, G3,Q, G3,Q, D3,Q, G3,Q, D3,Q,
    G3,W, G3,Q, D3,Q, G3,Q, D3,Q, G3,H, D3,Q, G3,Q, D3,Q, G3,Q, D3,Q, C3,Q,
    D3,H, C3,H, G3,H, D3,H, G3,HD,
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
static const unsigned char joy3[] = {
    D3,Q, A3,Q, D3,H, D3,Q, A3,Q, D3,H, G3,H, A3,H, D3,H, D3,H, D3,H, D3,H,
    D3,H, D3,H, D3,H, A3,H, A3,H, D3,H, D3,H, D3,Q, A3,Q, D3,H,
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
static const unsigned char hark3[] = {
    G3,W, G3,HD, D3,Q, G3,W, G3,Q, D3,Q, G3,H, G3,W, G3,HD, D3,Q, D3,H,
    A3,H, D3,Q, A3,Q, D3,H, G3,W, D3,Q, G3,H, D3,Q, G3,W, D3,Q, G3,H, D3,Q,
    C3,HD, G3,Q, D3,Q, G3,Q, D3,H, D3,Q, G3,HD, G3,Q, D3,Q, G3,H, C3,HD,
    G3,Q, D3,Q, G3,Q, D3,H, D3,Q, G3,HD, G3,Q, D3,Q, G3,H,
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
static const unsigned char noel3[] = {
    D3,Q, D3,HD, D3,H, A3,Q, D3,Q, A3,Q, G3,Q, D3,H, A3,Q, D3,Q, A3,Q, G3,Q,
    D3,Q, G3,Q, A3,Q, D3,H, A3,Q, D3,HD, D3,HD, D3,H, A3,Q, D3,Q, A3,Q,
    G3,Q, D3,H, A3,Q, D3,Q, A3,Q, G3,Q, D3,Q, G3,Q, A3,Q, D3,H, A3,Q, D3,HD,
    D3,HD, D3,HD, G3,HD, D3,HD, D3,Q, A3,Q, G3,Q, D3,Q, G3,Q, A3,Q, D3,H,
    A3,Q, D3,HD,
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
static const unsigned char rest3[] = {
    E3,Q, E3,HD, B3,Q, E3,Q, D3,Q, A3,Q, G3,Q, E3,Q, B3,Q, E3,Q, A3,Q,
    B3,HD, E3,Q, E3,HD, B3,Q, E3,Q, D3,Q, A3,Q, G3,Q, E3,Q, B3,Q, E3,Q,
    A3,Q, B3,HD, E3,Q, A3,H, G3,Q, A3,Q, B3,Q, E3,H, B3,Q, C4,H, B3,Q, E3,Q,
    B3,H, E3,Q, B3,Q, E3,H, A3,Q, E3,Q, E3,Q, B3,Q, E3,Q, B3,Q, E3,HD, A3,Q,
    B3,H, E3,Q, B3,Q, E3,Q, A3,Q, G3,Q, A3,Q, E3,Q, B3,Q, E3,Q, B3,Q, E3,HD,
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
static const unsigned char king3[] = {
    G3,HD, D3,Q, G3,H, D3,H, C3,Q, D3,Q, C3,Q, D3,Q, G3,W, G3,HD, D3,Q,
    G3,H, D3,H, C3,Q, D3,Q, C3,Q, D3,Q, G3,W, G3,Q, D3,Q, G3,Q, D3,Q, G3,Q,
    D3,Q, G3,H, C3,Q, D3,Q, C3,Q, D3,Q, G3,W, D3,H, C3,Q, D3,Q, G3,H, D3,H,
    G3,Q, D3,Q, G3,Q, D3,Q, C3,W, G3,W,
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
static const unsigned char angel3[] = {
    F3,W, F3,W, F3,Q, C3,Q, F3,H, F3,W, F3,W, F3,W, F3,Q, C3,Q, F3,H, F3,W,
    F3,H, C3,H, C3,W, F3,H, C3,H, C3,W, F3,Q, C3,Q, F3,Q, AS3,Q, F3,H, C3,H,
    F3,H, C3,H, C3,W, F3,H, C3,H, C3,W, F3,Q, C3,Q, F3,Q, AS3,Q, F3,H, C3,H,
    F3,W,
    END
};

/* Away in a Manger: James R. Murray, 1887. F major. */
static const unsigned char manger1[] = {
    C5,Q, C5,QD, AS4,E, A4,Q, A4,Q, G4,Q, F4,Q, F4,Q, E4,Q, D4,Q, C4,H, C4,Q,
    C4,QD, D4,E, C4,Q, C4,Q, G4,Q, E4,Q, D4,Q, C4,Q, F4,Q, A4,H, C5,Q, C5,QD,
    AS4,E, A4,Q, A4,Q, G4,Q, F4,Q, F4,Q, E4,Q, D4,Q, C4,H, C4,Q, AS4,QD,
    A4,E, G4,Q, A4,Q, G4,Q, F4,Q, G4,Q, D4,Q, E4,Q, F4,H,
    END
};
static const unsigned char manger2[] = {
    A4,Q, A4,QD, F4,E, F4,Q, F4,Q, C4,Q, C4,Q, AS3,Q, AS3,Q, AS3,Q, A3,H,
    A3,Q, G3,QD, G3,E, G3,Q, G3,Q, C4,Q, C4,Q, A3,Q, A3,Q, C4,Q, F4,H, F4,Q,
    F4,QD, F4,E, F4,Q, F4,Q, C4,Q, C4,Q, AS3,Q, AS3,Q, AS3,Q, A3,H, A3,Q,
    E4,QD, E4,E, E4,Q, F4,Q, C4,Q, C4,Q, C4,Q, G3,Q, C4,Q, C4,H,
    END
};
static const unsigned char manger3[] = {
    F3,W, F3,HD, AS3,HD, F3,HD, C3,HD, C3,HD, F3,HD, F3,HD, F3,HD, F3,HD,
    AS3,HD, F3,HD, C3,HD, F3,HD, C3,HD, F3,H,
    END
};

/* What Child Is This:
 * Greensleeves: English traditional tune, 1580. E minor. */
static const unsigned char child1[] = {
    E4,Q, G4,H, A4,Q, B4,QD, C5,E, B4,Q, A4,H, FS4,Q, D4,QD, E4,E, FS4,Q,
    G4,H, E4,Q, E4,QD, DS4,E, E4,Q, FS4,H, DS4,Q, B3,H, E4,Q, G4,H, A4,Q,
    B4,QD, C5,E, B4,Q, A4,H, FS4,Q, D4,QD, E4,E, FS4,Q, G4,QD, FS4,E, E4,Q,
    DS4,QD, CS4,E, DS4,Q, E4,HD, E4,HD, D5,HD, D5,QD, CS5,E, B4,Q, A4,H,
    FS4,Q, D4,QD, E4,E, FS4,Q, G4,H, E4,Q, E4,QD, DS4,E, E4,Q, FS4,H, DS4,Q,
    B3,HD, D5,HD, D5,QD, CS5,E, B4,Q, A4,H, FS4,Q, D4,QD, E4,E, FS4,Q, G4,QD,
    FS4,E, E4,Q, DS4,QD, CS4,E, DS4,Q, E4,H,
    END
};
static const unsigned char child2[] = {
    B3,Q, E4,H, E4,Q, G4,QD, G4,E, G4,Q, FS4,H, D4,Q, A3,QD, A3,E, D4,Q,
    E4,H, B3,Q, C4,QD, C4,E, C4,Q, B3,H, B3,Q, FS3,H, B3,Q, E4,H, E4,Q,
    G4,QD, G4,E, G4,Q, FS4,H, D4,Q, A3,QD, A3,E, D4,Q, E4,QD, B3,E, B3,Q,
    B3,QD, FS3,E, B3,Q, B3,HD, B3,HD, G4,HD, G4,QD, G4,E, G4,Q, FS4,H, D4,Q,
    A3,QD, A3,E, D4,Q, E4,H, B3,Q, C4,QD, C4,E, C4,Q, B3,H, B3,Q, FS3,HD,
    G4,HD, G4,QD, G4,E, G4,Q, FS4,H, D4,Q, A3,QD, A3,E, D4,Q, E4,QD, B3,E,
    B3,Q, B3,QD, FS3,E, B3,Q, B3,H,
    END
};
static const unsigned char child3[] = {
    E3,W, E3,HD, D3,HD, D3,HD, E3,HD, C3,HD, B3,HD, B3,H, E3,W, E3,HD, D3,HD,
    D3,HD, E3,HD, B3,HD, E3,HD, E3,HD, G3,HD, G3,HD, D3,HD, D3,HD, E3,HD,
    C3,HD, B3,HD, B3,HD, G3,HD, G3,HD, D3,HD, D3,HD, E3,HD, B3,HD, E3,H,
    END
};

/* We Three Kings: John Henry Hopkins Jr., 1857. E minor and G major. */
static const unsigned char kings1[] = {
    B4,Q, A4,E, G4,Q, E4,E, FS4,E, G4,E, FS4,E, E4,QD, B4,Q, A4,E, G4,Q,
    E4,E, FS4,E, G4,E, FS4,E, E4,QD, G4,Q, G4,E, A4,Q, A4,E, B4,Q, B4,E,
    D5,E, C5,E, B4,E, A4,E, B4,E, A4,E, G4,Q, FS4,E, E4,HD, FS4,HD, G4,Q,
    G4,E, G4,Q, D4,E, G4,Q, E4,E, G4,QD, G4,Q, G4,E, G4,Q, D4,E, G4,Q, E4,E,
    G4,QD, G4,Q, G4,E, A4,Q, B4,E, C5,Q, B4,E, A4,Q, B4,E, G4,Q, G4,E, G4,Q,
    D4,E, G4,Q, E4,E, G4,QD,
    END
};
static const unsigned char kings2[] = {
    G4,Q, E4,E, E4,Q, B3,E, DS4,E, DS4,E, DS4,E, B3,QD, E4,Q, E4,E, E4,Q,
    B3,E, DS4,E, DS4,E, DS4,E, B3,QD, D4,Q, D4,E, FS4,Q, FS4,E, G4,Q, G4,E,
    G4,E, G4,E, G4,E, E4,E, E4,E, E4,E, DS4,Q, DS4,E, B3,HD, D4,HD, D4,Q,
    D4,E, D4,Q, B3,E, C4,Q, C4,E, D4,QD, D4,Q, D4,E, D4,Q, B3,E, C4,Q, C4,E,
    D4,QD, D4,Q, D4,E, FS4,Q, FS4,E, G4,Q, G4,E, FS4,Q, FS4,E, D4,Q, D4,E,
    D4,Q, B3,E, C4,Q, C4,E, D4,QD,
    END
};
static const unsigned char kings3[] = {
    E3,HD, B3,QD, E3,QD, E3,HD, B3,QD, E3,QD, G3,QD, D3,QD, G3,HD, A3,QD,
    B3,QD, E3,HD, D3,HD, G3,HD, C3,QD, G3,QD, G3,HD, C3,QD, G3,HD, D3,QD,
    C3,QD, D3,QD, G3,HD, C3,QD, G3,QD,
    END
};

/* The Holly and the Ivy:
 * English traditional, as Cecil Sharp collected it. G major. */
static const unsigned char holly1[] = {
    G4,E, G4,E, G4,E, G4,Q, E5,Q, D5,Q, B4,QD, G4,E, G4,E, G4,E, G4,Q, E5,Q,
    D5,H, D5,E, C5,E, B4,E, A4,E, G4,Q, B4,E, B4,E, E4,Q, D4,Q, G4,E, A4,E,
    B4,E, C5,E, B4,Q, A4,Q, G4,10, G4,E, G4,E, G4,E, G4,Q, E5,Q, D5,Q, B4,QD,
    G4,E, G4,E, G4,E, G4,Q, E5,Q, D5,H, D5,E, C5,E, B4,E, A4,E, G4,Q, B4,E,
    B4,E, E4,Q, D4,Q, G4,E, A4,E, B4,E, C5,E, B4,Q, A4,Q, G4,10,
    END
};
static const unsigned char holly2[] = {
    D4,E, D4,E, D4,E, D4,Q, C5,Q, B4,Q, G4,QD, D4,E, D4,E, D4,E, D4,Q, C5,Q,
    B4,H, B4,E, G4,E, G4,E, D4,E, D4,Q, G4,E, G4,E, C4,Q, B3,Q, D4,E, D4,E,
    G4,E, G4,E, G4,Q, FS4,Q, D4,10, D4,E, D4,E, D4,E, D4,Q, C5,Q, B4,Q,
    G4,QD, D4,E, D4,E, D4,E, D4,Q, C5,Q, B4,H, B4,E, G4,E, G4,E, D4,E, D4,Q,
    G4,E, G4,E, C4,Q, B3,Q, D4,E, D4,E, G4,E, G4,E, G4,Q, FS4,Q, D4,10,
    END
};
static const unsigned char holly3[] = {
    G3,10, C3,Q, G3,HD, G3,H, C3,Q, G3,HD, G3,HD, C3,Q, G3,H, G3,H, D3,Q,
    G3,HD, G3,H, C3,Q, G3,HD, G3,H, C3,Q, G3,HD, G3,HD, C3,Q, G3,H, G3,H,
    D3,Q, G3,10,
    END
};

/* Ding Dong Merrily on High:
 * the Branle de l'Official, in print by 1589. G major. */
static const unsigned char ding1[] = {
    G4,Q, G4,Q, A4,E, G4,E, FS4,E, E4,E, D4,HD, D4,Q, E4,Q, G4,Q, G4,Q,
    FS4,Q, G4,H, G4,H, G4,Q, G4,Q, A4,E, G4,E, FS4,E, E4,E, D4,HD, D4,Q,
    E4,Q, G4,Q, G4,Q, FS4,Q, G4,H, G4,H, D5,QD, C5,E, B4,E, C5,E, D5,E, B4,E,
    C5,QD, B4,E, A4,E, B4,E, C5,E, A4,E, B4,QD, A4,E, G4,E, A4,E, B4,E, G4,E,
    A4,QD, G4,E, FS4,E, G4,E, A4,E, FS4,E, G4,QD, FS4,E, E4,E, FS4,E, G4,E,
    E4,E, FS4,QD, E4,E, D4,Q, D4,Q, E4,Q, G4,Q, G4,Q, FS4,Q, G4,H, G4,H,
    D5,QD, C5,E, B4,E, C5,E, D5,E, B4,E, C5,QD, B4,E, A4,E, B4,E, C5,E, A4,E,
    B4,QD, A4,E, G4,E, A4,E, B4,E, G4,E, A4,QD, G4,E, FS4,E, G4,E, A4,E,
    FS4,E, G4,QD, FS4,E, E4,E, FS4,E, G4,E, E4,E, FS4,QD, E4,E, D4,Q, D4,Q,
    E4,Q, G4,Q, G4,Q, FS4,Q, G4,H, G4,H,
    END
};
static const unsigned char ding2[] = {
    D4,Q, D4,Q, D4,E, D4,E, D4,E, B3,E, A3,HD, A3,Q, C4,Q, C4,Q, D4,Q, D4,Q,
    D4,H, D4,H, D4,Q, D4,Q, D4,E, D4,E, D4,E, B3,E, A3,HD, A3,Q, C4,Q, C4,Q,
    D4,Q, D4,Q, D4,H, D4,H, G4,QD, G4,E, G4,E, G4,E, G4,E, G4,E, A4,QD, E4,E,
    E4,E, E4,E, E4,E, E4,E, G4,QD, D4,E, D4,E, D4,E, D4,E, D4,E, D4,QD, D4,E,
    D4,E, D4,E, D4,E, D4,E, E4,QD, B3,E, B3,E, B3,E, B3,E, B3,E, D4,QD, A3,E,
    A3,Q, A3,Q, C4,Q, C4,Q, D4,Q, D4,Q, D4,H, D4,H, G4,QD, G4,E, G4,E, G4,E,
    G4,E, G4,E, A4,QD, E4,E, E4,E, E4,E, E4,E, E4,E, G4,QD, D4,E, D4,E, D4,E,
    D4,E, D4,E, D4,QD, D4,E, D4,E, D4,E, D4,E, D4,E, E4,QD, B3,E, B3,E, B3,E,
    B3,E, B3,E, D4,QD, A3,E, A3,Q, A3,Q, C4,Q, C4,Q, D4,Q, D4,Q, D4,H, D4,H,
    END
};
static const unsigned char ding3[] = {
    G3,W, D3,W, C3,H, D3,H, G3,W, G3,W, D3,W, C3,H, D3,H, G3,W, G3,W, A3,W,
    G3,W, D3,W, E3,W, D3,W, C3,H, D3,H, G3,W, G3,W, A3,W, G3,W, D3,W, E3,W,
    D3,W, C3,H, D3,H, G3,W,
    END
};

/* Good Christian Men, Rejoice:
 * In dulci jubilo: German, 14th century. F major. */
static const unsigned char dulci1[] = {
    F4,E, F4,Q, F4,E, A4,Q, AS4,E, C5,Q, D5,E, C5,Q, C5,E, F4,Q, F4,E, A4,Q,
    AS4,E, C5,Q, D5,E, C5,QD, C5,Q, D5,E, C5,Q, AS4,E, A4,QD, F4,Q, F4,E,
    G4,Q, G4,E, A4,Q, G4,E, F4,Q, G4,E, A4,Q, A4,E, C5,Q, D5,E, C5,Q, AS4,E,
    A4,QD, F4,Q, F4,E, G4,Q, G4,E, A4,Q, G4,E, F4,Q, G4,E, A4,QD, D4,Q, D4,E,
    E4,Q, E4,E, F4,QD, C5,QD, A4,Q, A4,E, G4,Q, G4,E, F4,10,
    END
};
static const unsigned char dulci2[] = {
    C4,E, C4,Q, C4,E, F4,Q, F4,E, A4,Q, A4,E, A4,Q, A4,E, C4,Q, C4,E, F4,Q,
    F4,E, A4,Q, A4,E, A4,QD, A4,Q, A4,E, A4,Q, F4,E, F4,QD, C4,Q, C4,E, E4,Q,
    E4,E, E4,Q, E4,E, C4,Q, C4,E, F4,Q, F4,E, A4,Q, A4,E, A4,Q, F4,E, F4,QD,
    C4,Q, C4,E, E4,Q, E4,E, E4,Q, E4,E, C4,Q, C4,E, C4,QD, AS3,Q, AS3,E,
    C4,Q, C4,E, C4,QD, F4,QD, F4,Q, F4,E, E4,Q, E4,E, C4,10,
    END
};
static const unsigned char dulci3[] = {
    F3,14, F3,HD, F3,HD, F3,HD, F3,HD, F3,HD, C3,HD, F3,HD, F3,HD, F3,HD,
    C3,HD, F3,HD, AS3,QD, C3,QD, F3,HD, F3,QD, C3,QD, F3,10,
    END
};

/* Jolly Old Saint Nicholas: American, 19th century. G major. */
static const unsigned char jolly1[] = {
    B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H,
    E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, A4,H,
    B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H,
    E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, G4,H,
    B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H,
    E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, A4,H,
    B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H,
    E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, G4,H,
    END
};
static const unsigned char jolly2[] = {
    G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E, E4,E, E4,E, E4,E,
    G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E, D4,E, FS4,E, FS4,E,
    FS4,H, G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E, E4,E, E4,E,
    E4,E, G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E, D4,E, FS4,E,
    FS4,E, D4,H, G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E, E4,E,
    E4,E, E4,E, G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E, D4,E,
    FS4,E, FS4,E, FS4,H, G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E,
    E4,E, E4,E, E4,E, G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E,
    D4,E, FS4,E, FS4,E, D4,H,
    END
};
static const unsigned char jolly3[] = {
    G3,H, D3,H, E3,H, G3,H, C3,H, G3,H, D3,W, G3,H, D3,H, E3,H, G3,H, C3,H,
    G3,H, D3,H, G3,H, G3,H, D3,H, E3,H, G3,H, C3,H, G3,H, D3,W, G3,H, D3,H,
    E3,H, G3,H, C3,H, G3,H, D3,H, G3,H,
    END
};

/* O Come, O Come, Emmanuel: Veni Emmanuel: French, 15th century. E minor. */
static const unsigned char eman1[] = {
    E4,Q, G4,Q, B4,Q, B4,Q, B4,Q, A4,E, C5,E, B4,E, A4,E, G4,H, A4,Q, B4,Q,
    G4,Q, E4,Q, G4,Q, A4,E, FS4,E, E4,E, D4,E, E4,HD, A4,Q, A4,Q, E4,Q, E4,Q,
    FS4,Q, G4,E, FS4,E, E4,Q, D4,HD, G4,Q, A4,Q, B4,Q, B4,Q, B4,Q, A4,E,
    C5,E, B4,E, A4,E, G4,H, D5,Q, D5,HD, B4,Q, B4,HD, B4,Q, A4,E, C5,E, B4,E,
    A4,E, G4,H, A4,Q, B4,Q, G4,Q, E4,Q, G4,Q, A4,E, FS4,E, E4,E, D4,E, E4,HD,
    END
};
static const unsigned char eman2[] = {
    B3,Q, E4,Q, G4,Q, G4,Q, G4,Q, E4,E, A4,E, G4,E, D4,E, D4,H, E4,Q, G4,Q,
    D4,Q, B3,Q, E4,Q, D4,E, D4,E, A3,E, A3,E, B3,HD, E4,Q, E4,Q, C4,Q, C4,Q,
    D4,Q, D4,E, D4,E, A3,Q, A3,HD, D4,Q, D4,Q, G4,Q, G4,Q, G4,Q, E4,E, A4,E,
    G4,E, D4,E, D4,H, G4,Q, G4,HD, G4,Q, G4,HD, G4,Q, E4,E, A4,E, G4,E, D4,E,
    D4,H, E4,Q, G4,Q, D4,Q, B3,Q, E4,Q, D4,E, D4,E, A3,E, A3,E, B3,HD,
    END
};
static const unsigned char eman3[] = {
    E3,20, A3,Q, G3,HD, A3,Q, G3,H, E3,H, D3,H, E3,HD, A3,W, D3,24, G3,20,
    A3,Q, G3,HD, G3,W, E3,20, A3,Q, G3,HD, A3,Q, G3,H, E3,H, D3,H, E3,HD,
    END
};

static const struct song songs[SONGS] = {
    { "Jingle Bells", 5, { jingle1, jingle2, jingle3 } },
    { "O Tannenbaum", 8, { tree1, tree2, tree3 } },
    { "Deck the Halls", 5, { deck1, deck2, deck3 } },
    { "We Wish You a Merry Christmas", 5, { wish1, wish2, wish3 } },
    { "Silent Night", 7, { night1, night2, night3 } },
    { "O Come, All Ye Faithful", 7, { faith1, faith2, faith3 } },
    { "Joy to the World", 9, { joy1, joy2, joy3 } },
    { "Hark! The Herald Angels Sing", 6, { hark1, hark2, hark3 } },
    { "The First Noel", 8, { noel1, noel2, noel3 } },
    { "God Rest Ye Merry, Gentlemen", 6, { rest1, rest2, rest3 } },
    { "Good King Wenceslas", 6, { king1, king2, king3 } },
    { "Angels We Have Heard on High", 6, { angel1, angel2, angel3 } },
    { "Away in a Manger", 8, { manger1, manger2, manger3 } },
    { "What Child Is This?", 7, { child1, child2, child3 } },
    { "We Three Kings", 7, { kings1, kings2, kings3 } },
    { "The Holly and the Ivy", 7, { holly1, holly2, holly3 } },
    { "Ding Dong Merrily on High", 6, { ding1, ding2, ding3 } },
    { "Good Christian Men, Rejoice", 6, { dulci1, dulci2, dulci3 } },
    { "Jolly Old Saint Nicholas", 6, { jolly1, jolly2, jolly3 } },
    { "O Come, O Come, Emmanuel", 7, { eman1, eman2, eman3 } }
};

/* A voice's registers. */
struct pipe {
    unsigned char control, duty, period, periodh, attack, sustain;
};

/* What each part plays, and on which pipes. A pointer walks these, because mcc
 * reaches a member through one three times faster than an array's element. */
struct part {
    const unsigned char* at;            /* the next note */
    unsigned char left;                 /* ticks left in this one */
    unsigned char note;
    unsigned char bit;                  /* 1, 2 or 4 */
    unsigned char stop;                 /* the waveform */
    unsigned char held;                 /* sustain level, in the high four bits */
    volatile struct pipe* pipe;
    struct part* next;                  /* 0 after the last; see carol_open */
};
static struct part parts[PARTS] = {
    { 0, 0, 0, 1, MELODY,  0xA0, (volatile struct pipe*)&SNDCTL, 0 },
    { 0, 0, 0, 2, HARMONY, 0x70, (volatile struct pipe*)&SNDCTL2, 0 },
    { 0, 0, 0, 4, BASS,    0xF0, (volatile struct pipe*)&SNDCTL3, 0 }
};
static unsigned char song_tempo;
static unsigned char order[SONGS];              /* song numbers, shuffled */

/* The locals here are ordinary ones, which are the fast kind for mcc, and cc65
 * makes them static, its fast kind. cpp drops the pragma. */
#pragma static-locals (push, on)

/* Let every part fade slowly. */
static void carol_release(void)
{
    struct part* p;

    for (p = parts; p; p = p->next) {
        p->pipe->sustain = p->held | SLOW;
        p->pipe->control = p->stop;
    }
}

/* One step of putting the songs in a random order, for i from SONGS - 1 down to
 * 1. */
static void carol_mix(unsigned char i)
{
    unsigned char j, song;

    j = k_rnd() % (i + 1);
    song = order[i];
    order[i] = order[j];
    order[j] = song;
}

/* Start the 60 Hz timer and shuffle the songs by the time of day. */
static void carol_open(void)
{
    unsigned char i;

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
    for (i = 1; i < PARTS; ++i) {
        parts[i - 1].next = &parts[i];
    }
    SNDDUTY = THIN;
    SNDAD = 0x42;       /* 38 ms up, 48 ms down: the pipe speaks */
    SNDAD2 = 0x52;
    SNDAD3 = 0x62;
    SNDCUT = CUTOFF;
    SNDDUTY3 = DEEP;
    SNDFLT = SNDLOW | 7;
    SNDROOM = VENUE;
    SNDVOL = LOUD;
    TMRPER = JIFFY;
    TMRCTL = TMRRUN;
}

static void carol_close(void)
{
    SNDCTL = 0;
    SNDCTL2 = 0;
    SNDCTL3 = 0;
    TMRCTL = 0;
}

/* The song sounds from the next carol_tick(). */
static void carol_start(unsigned char n)
{
    const struct song* song;
    struct part* p;
    unsigned char i;

    song = &songs[n];
    i = 0;
    for (p = parts; p; p = p->next) {
        p->at = song->part[i];
        p->left = 1;
        p->note = RR;
        ++i;
    }
    song_tempo = song->tempo;
}

/* Play one tick. Returns 1 when the song is over, with its last chord fading. */
static unsigned char carol_tick(void)
{
    static unsigned char width = THIN, narrow, turn;
    unsigned char note, left, length, begun;
    unsigned period;
    const unsigned char* at;
    struct part* p;
    volatile struct pipe* pipe;

    begun = 0;
    for (p = parts; p; p = p->next) {
        left = --p->left;
        if (left) {
            if (left == BREATH) {
                /* A pipe has one level, so a repeated note needs a breath. */
                at = p->at;
                note = *at;
                if (note && note == p->note && at[1]) {
                    pipe = p->pipe;
                    pipe->sustain = p->held | QUICK;
                    pipe->control = p->stop;
                }
            }
            continue;
        }
        at = p->at;
        note = *at;
        length = at[1];
        if (!length) {
            carol_release();
            return 1;
        }
        p->at = at + 2;
        p->left = length * song_tempo;
        p->note = note;
        pipe = p->pipe;
        if (note) {
            period = periods[note];
            if (!p->next) {
                period += period;       /* the pedal is last */
            }
            pipe->period = period;
            pipe->periodh = period >> 8;
            begun |= p->bit;
        } else {
            /* The pitch stays that of the note that fades. */
            pipe->sustain = p->held | SLOW;
            pipe->control = p->stop;
        }
    }
    /* Close each pipe, so that opening it starts an attack. These stores are
     * together, so notes on the same tick start together. */
    if (begun) {
        if (begun & 1) {
            SNDCTL = MELODY;
            SNDCTL = MELODY | SNDGATE;
        }
        if (begun & 2) {
            SNDCTL2 = HARMONY;
            SNDCTL2 = HARMONY | SNDGATE;
        }
        if (begun & 4) {
            SNDCTL3 = BASS;
            SNDCTL3 = BASS | SNDGATE;
        }
    }
    if (++turn & 1) {
        if (narrow) {
            narrow = --width != THIN;
        } else {
            narrow = ++width == WIDE;
        }
        SNDDUTY = width;
    }
    return 0;
}

#pragma static-locals (pop)

#endif
