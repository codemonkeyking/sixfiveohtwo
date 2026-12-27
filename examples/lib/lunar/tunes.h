/* tunes.h: the tunes of lunar.c. All are traditional, and the words are left out:
 * the melodies of the Essen folk song collection (HAN and Shanxi parts, as abc
 * by Seymour Shlien), and Mo Li Hua as John Chambers wrote it down. The plucked
 * part and the drums are the work of lunar.c.
 *
 * A tune is pairs of a note and its length, and ends with two zeros. Notes count
 * semitones up from FS3, which is 1, and RR is a rest. A length is in
 * sixteenths, but for Mo Li Hua in eighths and for Purple Bamboo in halves of
 * sixteenths. */

#define RR 0
#define G3 2
#define A3 4
#define B3 6
#define C4 7
#define D4 9
#define DS4 10
#define E4 11
#define F4 12
#define G4 14
#define A4 16
#define AS4 17
#define C5 19
#define D5 21
#define DS5 22
#define E5 23
#define F5 24
#define G5 26

/* Fengyang Flower Drum: Anhui, Ming dynasty. As Huang Bai sang it. */
static const unsigned char fengyang[] = {
    AS4, 2, G4, 2, F4, 2, G4, 2, AS4, 8, G4, 2, AS4, 2, C5, 2, DS5, 2, AS4, 8,
    AS4, 2, AS4, 4, DS5, 2, C5, 4, AS4, 2, G4, 2, F4, 2, AS4, 2, G4, 2, F4, 2,
    DS4, 8, DS4, 2, DS4, 4, C4, 2, AS4, 4, AS4, 2, G4, 2, F4, 2, F4, 2, F4, 2,
    G4, 2, AS4, 8, AS4, 2, AS4, 4, DS5, 2, C5, 4, AS4, 2, G4, 2, F4, 2,
    AS4, 2, G4, 2, F4, 2, DS4, 8, AS4, 4, AS4, 1, G4, 1, F4, 2, DS4, 2, F4, 2,
    G4, 2, AS4, 2, F4, 2, DS4, 2, C4, 2, F4, 2, DS4, 8, AS4, 4, G4, 2, F4, 2,
    DS4, 2, C4, 2, DS4, 4, AS4, 4, G4, 2, F4, 2, DS4, 2, C4, 2, DS4, 4,
    AS4, 4, G4, 2, RR, 2, AS4, 4, G4, 2, RR, 2, AS4, 2, DS4, 2, AS4, 2,
    DS4, 2, DS4, 2, C4, 2, DS4, 4, DS4, 2, DS4, 2, DS4, 2, C4, 2, DS4, 8,
    0, 0
};

/* Bai Xinnian, New Year greetings: Shanxi. */
static const unsigned char bai[] = {
    D5, 2, D5, 1, F5, 1, D5, 2, A4, 2, D5, 2, D5, 1, F5, 1, D5, 2, A4, 2,
    C5, 2, A4, 2, C5, 2, D5, 2, A4, 8, C5, 2, F4, 2, G4, 4, C5, 2, A4, 2,
    G4, 4, C5, 2, A4, 2, G4, 2, F4, 2, D4, 8, D5, 2, A4, 2, C5, 4, A4, 2,
    C5, 2, A4, 4, C5, 2, A4, 2, G4, 2, G4, 2, A4, 8, G4, 2, A4, 2, G4, 2,
    D4, 2, A4, 2, G4, 2, A4, 4, C5, 2, A4, 2, G4, 2, F4, 2, D4, 8,
    0, 0
};

/* Mo Li Hua, Jasmine Flower: Jiangsu, 18th century. */
static const unsigned char molihua[] = {
    A4, 2, A4, 1, C5, 1, D5, 1, F5, 1, D5, 1, F5, 1, C5, 2, C5, 1, D5, 1,
    C5, 4, A4, 2, A4, 1, C5, 1, D5, 1, F5, 1, D5, 1, F5, 1, C5, 2, C5, 1,
    D5, 1, C5, 4, C5, 2, C5, 2, C5, 2, A4, 1, C5, 1, D5, 2, D5, 2, C5, 4,
    A4, 2, G4, 1, A4, 1, C5, 2, A4, 1, G4, 1, F4, 2, F4, 1, G4, 1, F4, 4,
    A4, 1, G4, 1, F4, 1, A4, 1, G4, 3, A4, 1, C5, 2, D5, 1, F5, 1, C5, 4,
    G4, 2, A4, 1, C5, 1, G4, 1, A4, 1, F4, 1, D4, 1, C5, 4, D4, 2, D4, 1,
    F4, 1, G4, 3, A4, 1, F4, 1, G4, 1, F4, 1, D4, 1, C4, 4, D4, 2, D4, 1,
    F4, 1, G4, 3, A4, 1, F4, 1, G4, 1, F4, 1, D4, 1, F4, 4,
    0, 0
};

/* Da Qi Luozi Ying Xinnian, beat the gongs and welcome the New Year: Peixian,
 * Jiangsu. */
static const unsigned char ying[] = {
    G4, 2, E5, 2, D5, 2, D5, 1, E5, 1, C5, 2, C5, 1, D5, 1, A4, 2, G4, 2,
    A4, 2, D5, 2, C5, 1, D5, 1, C5, 1, A4, 1, G4, 3, E4, 1, G4, 4, D5, 2,
    C5, 1, D5, 1, E5, 2, G5, 1, E5, 1, D5, 2, D5, 2, D5, 2, C5, 1, A4, 1,
    D5, 1, C5, 1, A4, 2, G4, 3, E4, 1, G4, 4, A4, 2, D5, 2, C5, 4, A4, 2,
    D5, 2, C5, 4, E4, 1, G4, 1, E4, 1, G4, 1, A4, 1, G4, 1, A4, 1, C5, 1,
    G4, 2, G4, 1, E4, 1, G4, 4, E5, 3, C5, 1, D5, 2, C5, 2, C5, 2, E4, 4,
    D4, 1, E4, 1, G4, 1, E4, 1, E4, 1, D4, 1, C4, 4, G4, 3, E4, 1, E5, 3,
    D5, 1, C5, 2, A4, 2, G4, 4, E5, 3, C5, 1, D5, 2, C5, 2, C5, 2, E4, 4,
    D4, 1, E4, 1, G4, 1, E4, 1, E4, 1, D4, 1, C4, 4,
    0, 0
};

/* Zizhu Diao, Purple Bamboo: Suzhou, Jiangsu. */
static const unsigned char zizhu[] = {
    G4, 6, A4, 2, C5, 4, D5, 4, A4, 4, G4, 4, E4, 8, G4, 4, D4, 4, E4, 4,
    G4, 4, G4, 4, C4, 12, E4, 4, G4, 4, E4, 4, G4, 4, D4, 2, E4, 2, D4, 2,
    C4, 2, C4, 8, C4, 4, G3, 12, D5, 4, D5, 2, C5, 2, A4, 2, G4, 2, E4, 4,
    G4, 16, E4, 3, G4, 1, E4, 2, G4, 2, A4, 2, G4, 2, A4, 2, C5, 2, G4, 16,
    G4, 6, A4, 2, C5, 4, D5, 4, A4, 4, G4, 4, G4, 2, E4, 2, D4, 4, G4, 4,
    D4, 4, E4, 4, G4, 4, G4, 4, C4, 12, C4, 6, A3, 2, G4, 4, G4, 2, E4, 2,
    D4, 2, E4, 2, D4, 2, C4, 2, D4, 8, E4, 4, E4, 2, G4, 2, G4, 4, A3, 4,
    C4, 6, D4, 2, B3, 2, A3, 2, G3, 4, A3, 16, C4, 6, A3, 2, G4, 4, G4, 2,
    E4, 2, D4, 2, E4, 2, D4, 2, C4, 2, D4, 8, A4, 4, C5, 4, A4, 2, C5, 6,
    D5, 8, C5, 4, C5, 2, G4, 2, A4, 4, D5, 4, D5, 2, C5, 2, A4, 4, G4, 16,
    0, 0
};
