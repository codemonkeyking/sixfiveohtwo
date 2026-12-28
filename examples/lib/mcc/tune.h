/* tune.h (ADR 0178): plays tables of notes on the three sound voices, in
 * tune.asm. docs/tune-h.md describes it, and /bin/abc makes tables from abc
 * notation.
 *
 * A table is pairs of a note and its length in units, and ends with two zeros.
 * Notes count semitones up from C1, which is 1, so C4 is 37 and A4 is 46. 0 is a
 * rest. */

struct tune_voice {
    unsigned char wave;         /* SNDTRI, SNDSAW, SNDPUL or SNDNOI */
    unsigned char duty;         /* SNDDUTY, the pulse width */
    unsigned char attack;       /* SNDAD: attack and decay */
    unsigned char sustain;      /* SNDSR: the level, and the release at a rest */
    signed char shift;          /* semitones to play above the table */
    unsigned char breath;       /* ticks to let go before the same note again */
    unsigned char quick;        /* SNDSR for the breath */
    unsigned char sway;         /* ticks until a long note starts to sway, or 0 */
    unsigned char wide;         /* the pulse width sways from duty to this, or 0 */
};

/* Voices are 1 to 3. */
void tune_open(void);
void tune_close(void);
void tune_voice(unsigned char voice, const struct tune_voice* how);
void tune_part(unsigned char voice, const unsigned char* notes);
void tune_start(unsigned char tempo, unsigned char rounds);
unsigned char tune_tick(void);
unsigned char tune_run(void);
void tune_stop(void);
unsigned char tune_note(unsigned char voice);
unsigned tune_period(unsigned char note);
