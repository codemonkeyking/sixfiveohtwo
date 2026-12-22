/* carols.c: five Christmas songs in two-part harmony (ADR 0115).
 *
 * Run it from the OS shell as `carols`. It prints each title, plays the song
 * on the two sound voices, and returns after the last. Any key stops it. */

#include <stdio.h>
#include <go65.h>
#include "carols.h"

#define PAUSE   40      /* ticks of silence between songs */

/* Sleep to the next tick. */
static void sleep_tick(void)
{
    TMRHALT = 0;
    TMRSTAT = 0;
}

/* Show the page. Returns 1 when a key is waiting. */
static unsigned char key(void)
{
    k_frame();
    return KEYLAT & 0x80;
}

static void play(void)
{
    unsigned char n, i;

    for (n = 0; n < SONGS; ++n) {
        puts(songs[n].title);
        TMRSTAT = 0;    /* printing can outlast a tick: wait for a fresh one */
        carol_start(n);
        for (;;) {
            sleep_tick();
            if (carol_tick()) {
                break;
            }
            if (key()) {
                return;
            }
        }
        for (i = 0; n + 1 < SONGS && i < PAUSE; ++i) {
            sleep_tick();
            if (key()) {
                return;
            }
        }
    }
}

int main(void)
{
    carol_open();
    play();
    carol_close();
    KEYLAT = 0;
    return 0;
}
