/* carols.h: the player of twenty Christmas songs for organ that carols.c and
 * xmas.c share (ADR 0115, ADR 0121). The songs are in the file SONGFILE, which
 * is made from songs.asm beside it, and one at a time is read (ADR 0131).
 *
 * The timer ticks 60 times a second. Call carol_open() once, carol_start(n)
 * to read a song, whose name is then in carol_title, and carol_tick() after each
 * tick until it returns 1. order[] holds the song numbers in a random order that
 * depends on the time; carol_mix() makes the next one. Voice 1 plays the melody,
 * voice 2 the harmony, mostly a third or a sixth below, and voice 3 the pedal
 * bass. Steady pipes, a filter and a room that rings for four seconds give the
 * sound of an organ in a cathedral. Wait FADED ticks after a song, or RUNGOUT
 * before the program ends. */

#ifndef CAROLS_H
#define CAROLS_H

#include <six.h>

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

/* Period of each note in cycles, 1,023,000 / Hz: a rest, then the semitones up
 * from C3. */
static const unsigned periods[] = {
    0,
    7820, 7381, 6967, 6576, 6207, 5859, 5530, 5219, 4926, 4650, 4389, 4143,
    3910, 3691, 3484, 3288, 3103, 2929, 2765, 2610, 2463, 2325, 2195, 2071,
    1955, 1845, 1742, 1644, 1552, 1465, 1382, 1305
};

/* The file starts with two bytes of no use and a record for each song: where its
 * title, its three parts and its end are, two bytes each and counted from the
 * records on, and how many ticks a sixteenth takes. A part is pairs of a note
 * and a length in sixteenths, and a length of 0 ends it. */
#define SONGFILE "/lib/carols/songs"
#define RECORD   11
#define MAXSONG  560            /* bytes of the longest, and a few to spare */
static unsigned char score[MAXSONG];    /* the song that plays */
#define carol_title ((const char*)score)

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
static unsigned char quiet;                     /* ticks until a part has something to do */
static unsigned char waited;                    /* ticks since one had */
static unsigned file_at;                        /* the next byte to read */
static unsigned char order[SONGS];              /* song numbers, shuffled */

/* The locals here are ordinary ones, which are the fast kind for mcc. */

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

/* The file device (ADR 0099). */
#define FILEREG(n) (*(volatile unsigned char*)(0x08C0 + (n)))
#define FILECMD FILEREG(0)
#define FILEERR FILEREG(1)

/* Open a file to read. Returns 0 when it cannot. */
static unsigned char file_open(const char* path)
{
    FILEREG(4) = (unsigned)path;
    FILEREG(5) = (unsigned)path >> 8;
    FILEREG(3) = 0;             /* for reading */
    FILECMD = 1;                /* open */
    return !FILEERR;
}

/* Read len bytes from file_at to the score. Returns 0 when they are not there. */
static unsigned char carol_read(unsigned len)
{
    unsigned to;

    FILEREG(11) = file_at;
    FILEREG(12) = file_at >> 8;
    FILEREG(13) = 0;
    FILECMD = 13;               /* seek */
    for (to = (unsigned)score; len; to += 256) {
        FILEREG(6) = to;
        FILEREG(7) = to >> 8;
        FILEREG(8) = len;
        FILEREG(9) = len >> 8;
        if (len > 256) {
            FILEREG(8) = 0;
            FILEREG(9) = 1;
        }
        FILECMD = 2;            /* read */
        if (FILEERR || (FILEREG(8) | FILEREG(9)) == 0) {
            return 0;
        }
        len -= FILEREG(8) + (FILEREG(9) << 8);
    }
    return 1;
}

/* Read the song and set the parts to it. */
static unsigned char carol_load(unsigned char n)
{
    unsigned start, len;
    struct part* p;
    unsigned char* at;

    file_at = 2 + n * RECORD;
    if (!carol_read(RECORD)) {
        return 0;
    }
    song_tempo = score[10];
    start = score[0] + (score[1] << 8);
    len = score[8] + (score[9] << 8) - start;
    if (len > MAXSONG) {
        return 0;
    }
    at = score + 2;
    for (p = parts; p; p = p->next) {
        p->at = score + (at[0] + (at[1] << 8) - start);
        at += 2;
    }
    file_at = start + 2;
    return carol_read(len);
}

/* Read a song, which sounds from the next carol_tick(). Without its file it is
 * silent and over at once, and this returns 0. */
static unsigned char carol_start(unsigned char n)
{
    struct part* p;
    unsigned char good;

    good = file_open(SONGFILE);
    if (good) {
        good = carol_load(n);
        FILECMD = 4;            /* close */
    }
    if (!good) {
        score[0] = score[1] = 0;
    }
    for (p = parts; p; p = p->next) {
        if (!good) {
            p->at = score;
        }
        p->left = 1;
        p->note = 0;
    }
    waited = 0;
    quiet = 1;
    return good;
}

/* Play one tick. Returns 1 when the song is over, with its last chord fading. */
static unsigned char carol_tick(void)
{
    static unsigned char width = THIN, narrow, turn;
    unsigned char note, left, soon, passed, length, begun;
    unsigned period;
    const unsigned char* at;
    struct part* p;
    volatile struct pipe* pipe;

    if (++waited != quiet) {
        goto sway;      /* no part has anything to do, as on most ticks */
    }
    passed = waited;
    waited = 0;
    quiet = 255;
    begun = 0;
    for (p = parts; p; p = p->next) {
        left = p->left - passed;
        p->left = left;
        if (left) {
            soon = left > BREATH ? left - BREATH : left;
            if (soon < quiet) {
                quiet = soon;
            }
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
        left = length * song_tempo;
        p->left = left;
        soon = left > BREATH ? left - BREATH : left;
        if (soon < quiet) {
            quiet = soon;
        }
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
sway:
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

#endif
