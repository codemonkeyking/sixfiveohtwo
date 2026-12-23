/* carols.c: a dozen Christmas songs for organ (ADR 0115,
 * ADR 0121).
 *
 * Run it from the OS shell as `carols`. It plays every song once on the
 * three sound voices, in an order that changes from run to run, and prints each
 * title. Any key stops it. */

#include <stdio.h>
#include <go65.h>
#include "carols.h"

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
        puts(songs[order[n]].title);
        TMRSTAT = 0;    /* printing can outlast a tick: wait for a fresh one */
        carol_start(order[n]);
        for (;;) {
            sleep_tick();
            if (carol_tick()) {
                break;
            }
            if (key()) {
                return;
            }
        }
        for (i = 0; i < (n + 1 < SONGS ? FADED : RUNGOUT); ++i) {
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
