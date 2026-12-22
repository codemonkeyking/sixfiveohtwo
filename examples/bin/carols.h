/* carols.h: five Christmas songs in two parts, and the player that carols.c
 * and xmas.c share (ADR 0115).
 *
 * The timer ticks 60 times a second. Call carol_open() once, carol_start(n)
 * for a song, and carol_tick() after each tick until it returns 1. Voice 1
 * plays the melody and voice 2 the harmony, mostly a third or a sixth below.
 *
 * The melodies are traditional or from the 19th century, and the harmony was
 * written for this demo. */

#ifndef CAROLS_H
#define CAROLS_H

#include <go65.h>

#define JIFFY   17050   /* cycles in a tick, 1/60 s */
#define GAP     2       /* silent ticks that end a note, so repeats are heard */
#define PARTS   2
#define SONGS   5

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

/* O Christmas Tree (O Tannenbaum): German traditional tune, in print by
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

static const struct song songs[SONGS] = {
    { "Jingle Bells", 5, { jingle1, jingle2 } },
    { "O Christmas Tree", 8, { tree1, tree2 } },
    { "Deck the Halls", 5, { deck1, deck2 } },
    { "We Wish You a Merry Christmas", 5, { wish1, wish2 } },
    { "Silent Night", 7, { night1, night2 } }
};

static const unsigned char* part_at[PARTS];     /* next note of each part */
static unsigned char part_left[PARTS];          /* ticks left in its note */
static unsigned char song_tempo;

static void carol_quiet(void)
{
    SNDCTL = 0;
    SNDCTL2 = 0;
}

/* Start the 60 Hz timer. */
static void carol_open(void)
{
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
