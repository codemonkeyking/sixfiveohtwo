/* carols.h: twenty Christmas songs for organ, which carols.c and xmas.c share
 * (ADR 0115, ADR 0121). The songs are in the file SONGFILE, which is made from
 * songs.asm beside it, and one at a time is read (ADR 0131). tune.h plays them
 * (ADR 0178).
 *
 * The timer ticks 60 times a second. Call carol_open() once and carol_start(n)
 * to read a song, whose name is then in carol_title. Then tune_tick() after each
 * tick, or tune_run(), plays it until one of them returns 1. order[] holds the
 * song numbers in a random order that depends on the time; carol_mix() makes the
 * next one. Voice 1 plays the melody, voice 2 the harmony, mostly a third or a
 * sixth below, and voice 3 the pedal bass. Steady pipes, a filter and a room that
 * rings for four seconds give the sound of an organ in a cathedral. Wait FADED
 * ticks after a song, or RUNGOUT before the program ends. */

#ifndef CAROLS_H
#define CAROLS_H

#include <six.h>
#include <tune.h>

#define PARTS   3
#define SONGS   20

/* The filter takes the edge off all pipes. */
#define CUTOFF  600     /* 1.7 kHz, as a period */
#define FADED   130     /* ticks after a song; its last pipes close in 90 */
#define RUNGOUT 250     /* ticks after a song until the room is silent */
#define VENUE   0xC9    /* SNDROOM: 4.2 s, at 9/15 of the pipes' level */
#define LOUD    10      /* SNDVOL: leaves the room space to build up */

/* The stops. A pipe takes 38 ms to speak, and falls back in 48. It closes for 2
 * ticks before it repeats a note, and fades in 1.5 s at the end of a phrase. */
static const struct tune_voice pipes[PARTS] = {
    /* A principal, whose pulse width sways a little. */
    { SNDPUL, 0x40, 0x42, 0xAA, 0, 2, 0xA5, 0, 0x60 },
    /* A flute: a square wave. */
    { SNDPUL, 0x80, 0x52, 0x7A, 0, 2, 0x75, 0, 0 },
    /* The pedal, an octave below its notes and near a square, for a strong root. */
    { SNDPUL, 0x68, 0x62, 0xFA, -12, 2, 0xF5, 0, 0 }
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

static const unsigned char* carol_notes;         /* the melody */
static unsigned char song_tempo;
static unsigned file_at;                        /* the next byte to read */
static unsigned char order[SONGS];              /* song numbers, shuffled */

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

/* Start the timer and shuffle the songs by the time of day. */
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
    for (i = 0; i < PARTS; ++i) {
        tune_voice(i + 1, &pipes[i]);
    }
    SNDCUT = CUTOFF;
    SNDFLT = SNDLOW | 7;
    SNDROOM = VENUE;
    SNDVOL = LOUD;
    tune_open();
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
    unsigned char i;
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
    for (i = 0; i < PARTS; ++i) {
        tune_part(i + 1, score + (at[0] + (at[1] << 8) - start));
        at += 2;
    }
    carol_notes = score + (score[2] + (score[3] << 8) - start);
    file_at = start + 2;
    return carol_read(len);
}

/* Read a song, which sounds from the next tick. Without its file it is silent and
 * over at once, and this returns 0. */
static unsigned char carol_start(unsigned char n)
{
    unsigned char good, i;

    good = file_open(SONGFILE);
    if (good) {
        good = carol_load(n);
        FILECMD = 4;            /* close */
    }
    if (!good) {
        score[0] = score[1] = 0;
        for (i = 1; i <= PARTS; ++i) {
            tune_part(i, score);
        }
    }
    tune_start(song_tempo, 1);
    return good;
}

#endif
